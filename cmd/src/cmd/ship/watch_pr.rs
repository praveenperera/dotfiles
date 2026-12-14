//! `cmd ship watch-pr`: wait for a PR's CI on its head commit, and optionally for
//! Greptile's review of that commit

use std::collections::{BTreeSet, HashMap, HashSet};
use std::time::Duration;

use clap::Args;
use eyre::Result;

use super::{one_line, pr_target, short, Repo, Report, Retry};
use crate::github::ci::{Check, CheckState, GreptileReview, WorkflowRun};
use crate::github::Github;

const GREPTILE_MINUTES: u64 = 10;

#[derive(Debug, Clone, Args)]
pub struct WatchPrArgs {
    /// Pull request number or URL
    pr: String,

    /// Wait up to 10 minutes after CI settles for a Greptile score of 5/5 on the head
    #[arg(long)]
    greptile: bool,

    /// Repository as owner/name [default: the current directory's]
    #[arg(long)]
    repo: Option<String>,
}

pub(super) async fn run(args: WatchPrArgs) -> Result<Report> {
    let (repo, number) = pr_target(&args.pr, args.repo.as_deref())?;
    let github = Github::new(None)?;
    let timing = Timing::GITHUB;

    // an outage when the task starts should not end a wait meant to last hours
    let mut errors = Retry::new();
    let (head, expects_actions) = loop {
        let start = tokio::try_join!(
            github.fetch_pr_head(&repo.owner, &repo.name, number),
            github.fetch_has_workflow_files(&repo.owner, &repo.name),
        );
        match start {
            Ok(start) => break start,
            Err(error) => errors.absorb(error)?,
        }

        tokio::time::sleep(timing.poll).await;
    };
    let source = GithubPr {
        github,
        repo,
        number,
    };
    let watch = PrWatch {
        source,
        number,
        url: head.url,
        sha: head.sha,
        expects_actions,
        timing,
    };

    Ok(watch.run(args.greptile).await)
}

/// Poll cadence and patience, in polls so tests can run them without waiting
#[derive(Debug, Clone, Copy)]
struct Timing {
    poll: Duration,
    /// Polls in a row that must agree CI has ended before it counts. While a job
    /// is rerun, its old attempt can leave the rollup before the new one appears,
    /// so a single quiet poll can be a false pass
    settle_polls: u32,
    /// Polls without any check or run before the PR counts as having no CI, or
    /// without an Actions run before a repo with workflows counts as running none
    /// on this commit, since runs can take minutes to register after a push
    empty_polls: u32,
}

impl Timing {
    /// 30-second polls: about a minute to settle, 10 minutes to decide there is
    /// no CI
    const GITHUB: Self = Self {
        poll: Duration::from_secs(30),
        settle_polls: 3,
        empty_polls: 20,
    };
}

/// One poll of a PR: the head the PR points at now, and the CI on the commit
/// being watched
#[derive(Debug, Clone)]
pub(super) struct Observation {
    head_sha: String,
    checks: Vec<Check>,
    runs: Vec<WorkflowRun>,
}

trait PrSource {
    async fn observe(&self, sha: &str) -> Result<Observation>;
    async fn greptile(&self, sha: &str) -> Result<GreptileReview>;
}

struct GithubPr {
    github: Github,
    repo: Repo,
    number: u64,
}

impl PrSource for GithubPr {
    async fn observe(&self, sha: &str) -> Result<Observation> {
        Observation::fetch(&self.github, &self.repo, self.number, sha).await
    }

    async fn greptile(&self, sha: &str) -> Result<GreptileReview> {
        let Repo { owner, name } = &self.repo;
        self.github
            .fetch_greptile_review(owner, name, self.number, sha)
            .await
    }
}

/// What one poll says about CI
#[derive(Debug, Clone, PartialEq, Eq)]
enum CiState {
    /// No check or run exists yet
    Empty,
    /// The repo has workflow files, everything listed ended, and Actions has not
    /// registered a pull request run yet
    AwaitingActions {
        /// Names of what did not pass
        failed: Vec<String>,
        /// Whether another Actions run, such as a push run, is on the commit
        other_runs: bool,
    },
    /// Something is still going
    Pending {
        /// Names of the checks and runs still going
        names: BTreeSet<String>,
        /// Whether the repo has workflow files and no pull request run is on the
        /// commit yet, so the grace period for one keeps running
        awaiting_actions: bool,
    },
    /// Everything ended; names of what did not pass
    Finished(Vec<String>),
}

/// The checks and runs that decide CI on a commit, once runs a newer run of the
/// same workflow replaced are set aside
pub(super) struct CurrentCi<'a> {
    pub(super) checks: Vec<&'a Check>,
    /// The newest run of each workflow and event, by id
    pub(super) runs: Vec<&'a WorkflowRun>,
}

impl CurrentCi<'_> {
    /// Names of the checks and runs still going
    pub(super) fn pending(&self) -> BTreeSet<String> {
        // a rerun job is queued on its run before its check reappears in the rollup
        self.checks
            .iter()
            .filter(|check| check.state == CheckState::Pending)
            .map(|check| check.name.clone())
            .chain(
                self.runs
                    .iter()
                    .filter(|run| !run.is_completed())
                    .map(|run| run.display_name().to_string()),
            )
            .collect()
    }

    pub(super) fn failed_checks(&self) -> Vec<&Check> {
        self.checks
            .iter()
            .copied()
            .filter(|check| check.state == CheckState::Failed)
            .collect()
    }

    /// Runs that failed without a failed check to name, such as one that failed
    /// before any job started on an invalid workflow file
    pub(super) fn failed_runs_without_checks(&self) -> Vec<&WorkflowRun> {
        let failed_checks = self.failed_checks();

        self.runs
            .iter()
            .copied()
            .filter(|run| run.passed() == Some(false))
            .filter(|run| {
                !failed_checks
                    .iter()
                    .any(|check| check.run_id == Some(run.id))
            })
            .collect()
    }
}

impl Observation {
    /// Read the check rollup and Actions runs of `sha`, and PR `number`'s head
    pub(super) async fn fetch(
        github: &Github,
        repo: &Repo,
        number: u64,
        sha: &str,
    ) -> Result<Self> {
        let Repo { owner, name } = repo;
        let (commit, runs) = tokio::try_join!(
            github.fetch_commit_checks(owner, name, number, sha),
            github.fetch_workflow_runs(owner, name, sha),
        )?;

        Ok(Self {
            head_sha: commit.head_sha,
            checks: commit.checks,
            runs,
        })
    }

    /// Drop the runs, and their checks, that belong to another PR with the same
    /// head commit, such as one opened from the same branch against another base.
    /// A fork's PR runs list no PRs, so they stay, and so do push runs, which can
    /// list PRs of other repositories and are this commit's CI whatever they list
    pub(super) fn for_pr(mut self, number: u64) -> Self {
        let foreign = self
            .runs
            .iter()
            .filter(|run| {
                run.is_pr_event()
                    && !run.pull_requests.is_empty()
                    && !run.pull_requests.iter().any(|pr| pr.number == number)
            })
            .map(|run| run.id)
            .collect::<HashSet<_>>();

        self.runs.retain(|run| !foreign.contains(&run.id));
        self.checks
            .retain(|check| !check.run_id.is_some_and(|id| foreign.contains(&id)));
        self
    }

    pub(super) fn current(&self) -> CurrentCi<'_> {
        let (runs, superseded) = split_runs(&self.runs);

        // checks of a run that a newer run of the same workflow replaced, such as
        // one cancelled by a concurrency group, no longer decide anything
        let checks = self
            .checks
            .iter()
            .filter(|check| !check.run_id.is_some_and(|id| superseded.contains(&id)))
            .collect();

        CurrentCi { checks, runs }
    }

    /// Classify this poll; `expects_actions` says the repo has workflow files, so
    /// the commit has not started CI until an Actions run appears
    fn assess(&self, expects_actions: bool) -> CiState {
        let current = self.current();
        let pending = current.pending();
        let pr_runs = current.runs.iter().any(|run| run.is_pr_event());
        if !pending.is_empty() {
            return CiState::Pending {
                names: pending,
                awaiting_actions: expects_actions && !pr_runs,
            };
        }

        if current.checks.is_empty() && current.runs.is_empty() {
            return CiState::Empty;
        }

        let failed_runs = current.failed_runs_without_checks().into_iter().map(|run| {
            let conclusion = run.conclusion.map_or("unknown", |c| c.as_str());
            format!("{} ({conclusion})", run.display_name())
        });

        let failed = current
            .failed_checks()
            .into_iter()
            .map(|check| check.name.clone())
            .chain(failed_runs)
            .collect();

        // another app's status, such as CodeRabbit's, can land within seconds of
        // a push while Actions can take over a minute to register the push's
        // runs, longer than the settle window. A push or dispatch run on the same
        // commit, such as one from before the PR opened, does not show the PR's
        // workflows have registered
        if expects_actions && !pr_runs {
            return CiState::AwaitingActions {
                failed,
                other_runs: !current.runs.is_empty(),
            };
        }

        CiState::Finished(failed)
    }
}

/// The newest run of each workflow and event, and the ids of the older runs
/// they replace
fn split_runs(runs: &[WorkflowRun]) -> (Vec<&WorkflowRun>, HashSet<u64>) {
    let mut newest: HashMap<(&str, &str), &WorkflowRun> = HashMap::new();
    for run in runs {
        let key = (run.path.as_str(), run.event.as_str());
        let entry = newest.entry(key).or_insert(run);
        if run.id > entry.id {
            *entry = run;
        }
    }

    // by id, so failure names come out in the same order on every poll
    let mut current = newest.into_values().collect::<Vec<_>>();
    current.sort_by_key(|run| run.id);

    let superseded = runs
        .iter()
        .map(|run| run.id)
        .filter(|id| !current.iter().any(|run| run.id == *id))
        .collect();

    (current, superseded)
}

/// How a wait for CI ended. `Passed` comes only from CI that ran: on a repo
/// with workflow files, from a poll that saw an Actions run on the commit
#[derive(Debug, Clone, PartialEq, Eq)]
enum CiResult {
    /// The repo has no workflow files and nothing reported on the commit
    NoChecks,
    /// The repo has workflow files but no Actions run for this PR started on the
    /// commit within the grace period; names of other apps' checks that did not
    /// pass
    NoActionsRun(Vec<String>),
    Passed,
    Failed(Vec<String>),
}

impl CiResult {
    /// The result of CI that ended, from the names of what did not pass
    fn finished(failed: Vec<String>) -> Self {
        match failed.is_empty() {
            true => Self::Passed,
            false => Self::Failed(failed),
        }
    }

    fn passed(&self) -> bool {
        match self {
            Self::NoChecks | Self::Passed => true,
            // a missing run proves nothing about the commit, such as a workflow
            // that failed to trigger, so it must not read as a pass
            Self::NoActionsRun(_) | Self::Failed(_) => false,
        }
    }

    fn describe(&self) -> String {
        match self {
            Self::NoChecks => "no CI checks".to_string(),
            Self::NoActionsRun(failed) if failed.is_empty() => {
                "no CI run (the repo has workflows but none ran on this commit)".to_string()
            }
            Self::NoActionsRun(failed) => format!(
                "no CI run (the repo has workflows but none ran on this commit); failed ({})",
                failed.join(", ")
            ),
            Self::Passed => "CI passed".to_string(),
            Self::Failed(names) => format!("CI failed ({})", names.join(", ")),
        }
    }
}

/// Whether a wait for CI still owes the head its grace period for runs to register
#[derive(Debug, Clone, Copy)]
enum Grace {
    Fresh,
    /// An earlier wait on the same head ended, so its runs had their time
    Spent,
}

struct GreptileWait {
    score: u8,
    /// Whether the wait slept, so CI may have changed since it was read
    waited: bool,
}

/// Why a wait ended before it had a result
enum Stop {
    /// A push moved the head, which makes the checks and review being waited on stale
    HeadMoved(String),
    /// GitHub refused the request in a way retrying cannot fix
    Refused(eyre::Report),
    GreptileTimeout,
}

struct PrWatch<S> {
    source: S,
    number: u64,
    url: String,
    sha: String,
    /// Whether the repo has workflow files, so the commit should get Actions runs
    expects_actions: bool,
    timing: Timing,
}

impl<S: PrSource> PrWatch<S> {
    async fn run(&self, greptile: bool) -> Report {
        let ci = match self.wait_for_ci(Grace::Fresh).await {
            Ok(ci) => ci,
            Err(stop) => return self.stopped(stop),
        };

        if !greptile {
            return self.report(&ci, None);
        }

        let limit = Duration::from_secs(GREPTILE_MINUTES * 60);
        let review = match tokio::time::timeout(limit, self.wait_for_greptile()).await {
            Ok(Ok(review)) => review,
            Ok(Err(stop)) => return self.stopped(stop),
            Err(_) => return self.stopped(Stop::GreptileTimeout),
        };

        // a job rerun while Greptile was reviewing changes the CI result, so a
        // wait that slept reads CI again rather than reusing the old verdict
        let ci = match review.waited {
            false => ci,
            // the first read already waited out the grace period for this head
            true => match self.wait_for_ci(Grace::Spent).await {
                Ok(ci) => ci,
                Err(stop) => return self.stopped(stop),
            },
        };

        self.report(&ci, Some(review.score))
    }

    fn report(&self, ci: &CiResult, greptile: Option<u8>) -> Report {
        let prefix = format!("PR #{} ({})", self.number, short(&self.sha));
        let url = &self.url;
        let ci_line = ci.describe();

        match greptile {
            None => Report::new(format!("{prefix}: {ci_line} {url}"), ci.passed()),
            Some(score) => Report::new(
                format!("{prefix}: {ci_line}; Greptile {score}/5 {url}"),
                ci.passed() && score == 5,
            ),
        }
    }

    async fn wait_for_ci(&self, grace: Grace) -> Result<CiResult, Stop> {
        let mut errors = Retry::new();
        // consecutive finished polls with PR runs, and without them; kept apart so
        // a PR run first seen completed still gets its own settle window
        let mut settled = 0;
        let mut settled_awaiting = 0;
        let mut empty = match grace {
            Grace::Fresh => 0,
            Grace::Spent => self.timing.empty_polls,
        };
        let mut last_pending = BTreeSet::new();

        loop {
            let observation = match self.source.observe(&self.sha).await {
                Ok(observation) => observation,
                Err(error) => {
                    errors.absorb(error).map_err(Stop::Refused)?;
                    self.sleep().await;
                    continue;
                }
            };

            errors.succeeded();
            if observation.head_sha != self.sha {
                return Err(Stop::HeadMoved(observation.head_sha));
            }

            match observation.for_pr(self.number).assess(self.expects_actions) {
                // a push run still going, as on a repo whose CI runs on branch
                // pushes, shows no pull request run has registered, so the grace
                // period runs on rather than starting again once it ends
                CiState::Pending {
                    names: pending,
                    awaiting_actions,
                } => {
                    settled = 0;
                    settled_awaiting = 0;
                    empty = match awaiting_actions {
                        true => empty + 1,
                        false => 0,
                    };
                    if pending != last_pending {
                        eprintln!("waiting on {}", join(&pending));
                        last_pending = pending;
                    }
                }

                CiState::Empty => {
                    settled = 0;
                    settled_awaiting = 0;
                    empty += 1;
                    if empty >= self.timing.empty_polls {
                        return Ok(match self.expects_actions {
                            true => CiResult::NoActionsRun(Vec::new()),
                            false => CiResult::NoChecks,
                        });
                    }
                }

                // after the grace period, a repo whose CI runs on branch pushes
                // rather than pull requests has its push runs decide, and a commit no
                // workflow ran on has no CI result, even when other apps' checks such
                // as CodeRabbit's passed, once what is listed has also stayed finished
                // for the settle window
                CiState::AwaitingActions { failed, other_runs } => {
                    settled = 0;
                    settled_awaiting += 1;
                    empty += 1;
                    if empty >= self.timing.empty_polls
                        && settled_awaiting >= self.timing.settle_polls
                    {
                        return Ok(match other_runs {
                            true => CiResult::finished(failed),
                            false => CiResult::NoActionsRun(failed),
                        });
                    }
                }

                CiState::Finished(failed) => {
                    settled_awaiting = 0;
                    empty = 0;
                    settled += 1;
                    if settled >= self.timing.settle_polls {
                        return Ok(CiResult::finished(failed));
                    }
                }
            }

            self.sleep().await;
        }
    }

    /// The caller bounds the whole wait, including slow requests and retries
    async fn wait_for_greptile(&self) -> Result<GreptileWait, Stop> {
        let mut errors = Retry::new();
        let mut waited = false;

        loop {
            match self.source.greptile(&self.sha).await {
                Ok(review) if review.head_sha != self.sha => {
                    return Err(Stop::HeadMoved(review.head_sha));
                }
                Ok(GreptileReview {
                    score: Some(score), ..
                }) => return Ok(GreptileWait { score, waited }),
                Ok(_) => {
                    errors.succeeded();
                    if !waited {
                        eprintln!("waiting up to {GREPTILE_MINUTES} minutes for Greptile");
                    }
                }
                Err(error) => errors.absorb(error).map_err(Stop::Refused)?,
            }

            self.sleep().await;
            waited = true;
        }
    }

    fn stopped(&self, stop: Stop) -> Report {
        let url = &self.url;
        let number = self.number;
        let line = match stop {
            Stop::HeadMoved(now) => format!(
                "PR #{number}: head moved from {} to {} while waiting; resubmit for the new head {url}",
                short(&self.sha),
                short(&now)
            ),
            Stop::GreptileTimeout => format!(
                "PR #{number} ({}): timed out waiting for Greptile after {GREPTILE_MINUTES} minutes {url}",
                short(&self.sha)
            ),
            Stop::Refused(error) => format!(
                "PR #{number} ({}): gave up, {} {url}",
                short(&self.sha),
                one_line(&error)
            ),
        };

        Report::new(line, false)
    }

    async fn sleep(&self) {
        tokio::time::sleep(self.timing.poll).await;
    }
}

fn join(names: &BTreeSet<String>) -> String {
    names.iter().cloned().collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::time::Duration;

    use eyre::{eyre, Result};
    use reqwest::StatusCode;

    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::{GithubPr, Observation, PrSource, PrWatch, Timing};
    use crate::cmd::ship::{Repo, Report};
    use crate::github::ci::{
        Check, CheckState, GreptileReview, RunConclusion, RunPullRequest, RunStatus, WorkflowRun,
    };
    use crate::github::{ApiStatusError, Github};

    const SHA: &str = "1f975f05498f59a5cd76ab1a706e5a526702a0a2";
    const URL: &str = "https://github.com/o/r/pull/978";

    const FAST: Timing = Timing {
        poll: Duration::ZERO,
        settle_polls: 3,
        empty_polls: 4,
    };

    /// Replays scripted polls in order and repeats the last one once they run out
    struct Script {
        /// How many polls were answered
        observed: std::cell::Cell<usize>,
        polls: RefCell<VecDeque<Result<Observation>>>,
        last: RefCell<Option<Observation>>,
        greptile: RefCell<VecDeque<GreptileReview>>,
        review_delay: Duration,
    }

    impl Script {
        fn new(polls: Vec<Result<Observation>>) -> Self {
            Self {
                observed: std::cell::Cell::new(0),
                polls: RefCell::new(polls.into()),
                last: RefCell::new(None),
                greptile: RefCell::new(VecDeque::new()),
                review_delay: Duration::ZERO,
            }
        }

        fn with_greptile(self, reviews: Vec<GreptileReview>) -> Self {
            *self.greptile.borrow_mut() = reviews.into();
            self
        }
    }

    impl PrSource for Script {
        async fn observe(&self, _sha: &str) -> Result<Observation> {
            self.observed.set(self.observed.get() + 1);
            let Some(poll) = self.polls.borrow_mut().pop_front() else {
                return self
                    .last
                    .borrow()
                    .clone()
                    .ok_or_else(|| eyre!("script is empty"));
            };

            if let Ok(observation) = &poll {
                *self.last.borrow_mut() = Some(observation.clone());
            }

            poll
        }

        async fn greptile(&self, _sha: &str) -> Result<GreptileReview> {
            if !self.review_delay.is_zero() {
                tokio::time::sleep(self.review_delay).await;
            }
            Ok(self
                .greptile
                .borrow_mut()
                .pop_front()
                .unwrap_or(GreptileReview {
                    head_sha: SHA.into(),
                    score: None,
                }))
        }
    }

    fn check(name: &str, state: CheckState, run_id: u64) -> Check {
        Check {
            name: name.into(),
            state,
            run_id: Some(run_id),
            job_id: None,
            url: None,
        }
    }

    fn run(
        id: u64,
        name: &str,
        status: RunStatus,
        conclusion: Option<RunConclusion>,
    ) -> WorkflowRun {
        WorkflowRun {
            id,
            name: Some(name.into()),
            path: format!(
                ".github/workflows/{}.yml",
                name.to_lowercase().replace(' ', "-")
            ),
            event: "pull_request".into(),
            status,
            conclusion,
            run_attempt: 1,
            html_url: format!("https://github.com/o/r/actions/runs/{id}"),
            pull_requests: vec![RunPullRequest { number: 978 }],
            head_branch: None,
            head_sha: SHA.into(),
        }
    }

    fn poll(checks: Vec<Check>, runs: Vec<WorkflowRun>) -> Result<Observation> {
        Ok(Observation {
            head_sha: SHA.into(),
            checks,
            runs,
        })
    }

    async fn watch(script: Script, greptile: bool) -> Report {
        PrWatch {
            source: script,
            number: 978,
            url: URL.into(),
            sha: SHA.into(),
            expects_actions: true,
            timing: FAST,
        }
        .run(greptile)
        .await
    }

    /// A commit status another app posts, such as CodeRabbit's
    fn status(name: &str, state: CheckState) -> Check {
        Check {
            name: name.into(),
            state,
            run_id: None,
            job_id: None,
            url: None,
        }
    }

    fn done(id: u64, name: &str) -> WorkflowRun {
        run(id, name, RunStatus::Completed, Some(RunConclusion::Success))
    }

    #[tokio::test]
    async fn rerun_gap_does_not_pass_ci() {
        // polls 1-2: the rerun ios-ui check has left the rollup and its run still
        // reads completed, so everything listed passed; poll 3: the run is queued
        // again; then the new attempt fails
        let passed_only = || {
            poll(
                vec![check("clippy", CheckState::Passed, 1)],
                vec![done(1, "CI"), done(2, "UI tests")],
            )
        };
        let script = Script::new(vec![
            passed_only(),
            passed_only(),
            poll(
                vec![check("clippy", CheckState::Passed, 1)],
                vec![done(1, "CI"), run(2, "UI tests", RunStatus::Queued, None)],
            ),
            poll(
                vec![
                    check("clippy", CheckState::Passed, 1),
                    check("ios-ui", CheckState::Failed, 2),
                ],
                vec![
                    done(1, "CI"),
                    run(
                        2,
                        "UI tests",
                        RunStatus::Completed,
                        Some(RunConclusion::Failure),
                    ),
                ],
            ),
        ]);

        let report = watch(script, false).await;

        assert_eq!(
            report,
            Report::new(
                format!("PR #978 (1f975f0): CI failed (ios-ui) {URL}"),
                false
            )
        );
    }

    #[tokio::test]
    async fn early_status_does_not_pass_ci_before_actions_registers() {
        // CodeRabbit passed seconds after the push and Actions registered the
        // push's runs only after more polls than the settle window; then a UI job
        // failed
        let status_only = || poll(vec![status("CodeRabbit", CheckState::Passed)], vec![]);
        let script = Script::new(vec![
            status_only(),
            status_only(),
            status_only(),
            poll(
                vec![status("CodeRabbit", CheckState::Passed)],
                vec![run(2, "UI tests", RunStatus::Queued, None)],
            ),
            poll(
                vec![
                    status("CodeRabbit", CheckState::Passed),
                    check("android-ui", CheckState::Failed, 2),
                ],
                vec![run(
                    2,
                    "UI tests",
                    RunStatus::Completed,
                    Some(RunConclusion::Failure),
                )],
            ),
        ]);

        let report = watch(script, false).await;

        assert_eq!(
            report,
            Report::new(
                format!("PR #978 (1f975f0): CI failed (android-ui) {URL}"),
                false
            )
        );
    }

    #[tokio::test]
    async fn push_run_does_not_stand_in_for_pr_runs() {
        // a push run on the commit finished before the PR opened, and Actions
        // registered the PR's runs only after the settle window
        let mut push = done(1, "CI");
        push.event = "push".into();
        push.pull_requests = vec![];
        let push_only = || {
            poll(
                vec![check("clippy", CheckState::Passed, 1)],
                vec![push.clone()],
            )
        };
        let script = Script::new(vec![
            push_only(),
            push_only(),
            push_only(),
            poll(
                vec![check("clippy", CheckState::Passed, 1)],
                vec![push.clone(), run(2, "UI tests", RunStatus::Queued, None)],
            ),
            poll(
                vec![
                    check("clippy", CheckState::Passed, 1),
                    check("android-ui", CheckState::Failed, 2),
                ],
                vec![
                    push.clone(),
                    run(
                        2,
                        "UI tests",
                        RunStatus::Completed,
                        Some(RunConclusion::Failure),
                    ),
                ],
            ),
        ]);

        let report = watch(script, false).await;

        assert_eq!(
            report,
            Report::new(
                format!("PR #978 (1f975f0): CI failed (android-ui) {URL}"),
                false
            )
        );
    }

    #[tokio::test]
    async fn check_seen_at_the_end_of_the_grace_period_still_settles() {
        // nothing for most of the grace period, a status on its last poll, then
        // the PR's runs register and fail
        let script = Script::new(vec![
            poll(vec![], vec![]),
            poll(vec![], vec![]),
            poll(vec![], vec![]),
            poll(vec![status("CodeRabbit", CheckState::Passed)], vec![]),
            poll(
                vec![status("CodeRabbit", CheckState::Passed)],
                vec![run(2, "UI tests", RunStatus::Queued, None)],
            ),
            poll(
                vec![
                    status("CodeRabbit", CheckState::Passed),
                    check("android-ui", CheckState::Failed, 2),
                ],
                vec![run(
                    2,
                    "UI tests",
                    RunStatus::Completed,
                    Some(RunConclusion::Failure),
                )],
            ),
        ]);

        let report = watch(script, false).await;

        assert_eq!(
            report,
            Report::new(
                format!("PR #978 (1f975f0): CI failed (android-ui) {URL}"),
                false
            )
        );
    }

    #[tokio::test]
    async fn pr_run_first_seen_completed_gets_its_own_settle_window() {
        // the PR's run shows up already completed with its previous result, then
        // reads queued again for a rerun that fails
        let status_only = || poll(vec![status("CodeRabbit", CheckState::Passed)], vec![]);
        let stale_pass = || {
            poll(
                vec![
                    status("CodeRabbit", CheckState::Passed),
                    check("android-ui", CheckState::Passed, 2),
                ],
                vec![done(2, "UI tests")],
            )
        };
        let script = Script::new(vec![
            status_only(),
            status_only(),
            status_only(),
            stale_pass(),
            poll(
                vec![status("CodeRabbit", CheckState::Passed)],
                vec![run(2, "UI tests", RunStatus::Queued, None)],
            ),
            poll(
                vec![
                    status("CodeRabbit", CheckState::Passed),
                    check("android-ui", CheckState::Failed, 2),
                ],
                vec![run(
                    2,
                    "UI tests",
                    RunStatus::Completed,
                    Some(RunConclusion::Failure),
                )],
            ),
        ]);

        let report = watch(script, false).await;

        assert_eq!(
            report,
            Report::new(
                format!("PR #978 (1f975f0): CI failed (android-ui) {URL}"),
                false
            )
        );
    }

    #[tokio::test]
    async fn other_apps_checks_do_not_pass_ci_when_no_run_starts() {
        // no workflow ran on this commit, so only CodeRabbit ever reports
        let passed = Script::new(vec![poll(
            vec![status("CodeRabbit", CheckState::Passed)],
            vec![],
        )]);
        let failed = Script::new(vec![poll(
            vec![status("CodeRabbit", CheckState::Failed)],
            vec![],
        )]);

        assert_eq!(
            watch(passed, false).await,
            Report::new(
                format!("PR #978 (1f975f0): no CI run (the repo has workflows but none ran on this commit) {URL}"),
                false
            )
        );
        assert_eq!(
            watch(failed, false).await,
            Report::new(
                format!("PR #978 (1f975f0): no CI run (the repo has workflows but none ran on this commit); failed (CodeRabbit) {URL}"),
                false
            )
        );
    }

    #[tokio::test]
    async fn push_runs_decide_ci_where_no_pull_request_run_starts() {
        // the repo's CI runs on branch pushes, so no pull request run ever appears
        let push = |conclusion| {
            let mut run = run(1, "CI", RunStatus::Completed, Some(conclusion));
            run.event = "push".into();
            run.pull_requests = vec![];
            run
        };
        let passed = Script::new(vec![poll(
            vec![
                status("CodeRabbit", CheckState::Passed),
                check("clippy", CheckState::Passed, 1),
            ],
            vec![push(RunConclusion::Success)],
        )]);
        let failed = Script::new(vec![poll(
            vec![
                status("CodeRabbit", CheckState::Passed),
                check("clippy", CheckState::Failed, 1),
            ],
            vec![push(RunConclusion::Failure)],
        )]);

        assert_eq!(
            watch(passed, false).await,
            Report::new(format!("PR #978 (1f975f0): CI passed {URL}"), true)
        );
        assert_eq!(
            watch(failed, false).await,
            Report::new(
                format!("PR #978 (1f975f0): CI failed (clippy) {URL}"),
                false
            )
        );
    }

    #[tokio::test]
    async fn a_long_push_run_uses_up_the_grace_period() {
        // a push run longer than the grace period, then the settle window once it ends
        let mut going = run(1, "CI", RunStatus::InProgress, None);
        going.event = "push".into();
        going.pull_requests = vec![];
        let mut finished = going.clone();
        finished.status = RunStatus::Completed;
        finished.conclusion = Some(RunConclusion::Success);
        let mut polls = (0..6)
            .map(|_| poll(vec![], vec![going.clone()]))
            .collect::<Vec<_>>();
        polls.push(poll(vec![], vec![finished]));
        let script = Script::new(polls);
        let watch = PrWatch {
            source: script,
            number: 978,
            url: URL.into(),
            sha: SHA.into(),
            expects_actions: true,
            timing: FAST,
        };

        let report = watch.run(false).await;

        assert_eq!(
            report,
            Report::new(format!("PR #978 (1f975f0): CI passed {URL}"), true)
        );
        assert_eq!(watch.source.observed.get(), 6 + FAST.settle_polls as usize);
    }

    #[tokio::test]
    async fn a_push_run_listing_other_prs_still_decides_ci() {
        // GitHub can list PRs of other repositories on a push run
        let mut push = done(1, "CI");
        push.event = "push".into();
        push.pull_requests = vec![RunPullRequest { number: 12 }];
        let script = Script::new(vec![poll(
            vec![check("clippy", CheckState::Passed, 1)],
            vec![push],
        )]);

        assert_eq!(
            watch(script, false).await,
            Report::new(format!("PR #978 (1f975f0): CI passed {URL}"), true)
        );
    }

    #[tokio::test]
    async fn reading_ci_again_after_greptile_does_not_wait_out_the_grace_again() {
        // push-only CI ends after the grace period and settle window, Greptile
        // scores on its second poll, and CI is read again once settled
        let mut push = done(1, "CI");
        push.event = "push".into();
        push.pull_requests = vec![];
        let script = Script::new(vec![poll(
            vec![check("clippy", CheckState::Passed, 1)],
            vec![push],
        )])
        .with_greptile(vec![
            GreptileReview {
                head_sha: SHA.into(),
                score: None,
            },
            GreptileReview {
                head_sha: SHA.into(),
                score: Some(5),
            },
        ]);
        let watch = PrWatch {
            source: script,
            number: 978,
            url: URL.into(),
            sha: SHA.into(),
            expects_actions: true,
            timing: FAST,
        };

        let report = watch.run(true).await;

        assert_eq!(
            report,
            Report::new(
                format!("PR #978 (1f975f0): CI passed; Greptile 5/5 {URL}"),
                true
            )
        );
        let first = FAST.empty_polls.max(FAST.settle_polls) as usize;
        assert_eq!(
            watch.source.observed.get(),
            first + FAST.settle_polls as usize
        );
    }

    #[tokio::test]
    async fn neutral_coderabbit_alone_is_not_a_pass_on_recorded_github_state() {
        // avencera/cloudlease PR #1 at e5f434f as GitHub reported it on
        // 2026-12-01: the CI workflow exists but never ran, and CodeRabbit's
        // neutral check run is the only context in the rollup
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(
                ResponseTemplate::new(200).set_body_string(include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/fixtures/ship/cloudlease-pr1-checks.json"
                ))),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/repos/avencera/cloudlease/actions/runs"))
            .respond_with(
                ResponseTemplate::new(200).set_body_string(include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/fixtures/ship/cloudlease-pr1-runs.json"
                ))),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/repos/avencera/cloudlease/actions/workflows"))
            .respond_with(
                ResponseTemplate::new(200).set_body_string(include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/fixtures/ship/cloudlease-workflows.json"
                ))),
            )
            .mount(&server)
            .await;
        let github = Github::with_base_url(server.uri(), Some("token".into())).unwrap();
        let expects_actions = github
            .fetch_has_workflow_files("avencera", "cloudlease")
            .await
            .unwrap();
        let sha = "e5f434ffd62c0da0e63ba4907b0b91ddd3963e3b";
        let url = "https://github.com/avencera/cloudlease/pull/1";

        let report = PrWatch {
            source: GithubPr {
                github,
                repo: Repo {
                    owner: "avencera".into(),
                    name: "cloudlease".into(),
                },
                number: 1,
            },
            number: 1,
            url: url.into(),
            sha: sha.into(),
            expects_actions,
            timing: FAST,
        }
        .run(false)
        .await;

        assert_eq!(
            report,
            Report::new(
                format!("PR #1 (e5f434f): no CI run (the repo has workflows but none ran on this commit) {url}"),
                false
            )
        );
    }

    #[tokio::test]
    async fn queued_run_without_checks_keeps_ci_pending() {
        let script = Script::new(vec![
            poll(
                vec![check("clippy", CheckState::Passed, 1)],
                vec![done(1, "CI"), run(2, "UI tests", RunStatus::Queued, None)],
            ),
            poll(
                vec![check("clippy", CheckState::Passed, 1)],
                vec![done(1, "CI"), run(2, "UI tests", RunStatus::Queued, None)],
            ),
            poll(
                vec![
                    check("clippy", CheckState::Passed, 1),
                    check("ios-ui", CheckState::Passed, 2),
                ],
                vec![done(1, "CI"), done(2, "UI tests")],
            ),
        ]);

        let report = watch(script, false).await;

        assert_eq!(
            report,
            Report::new(format!("PR #978 (1f975f0): CI passed {URL}"), true)
        );
    }

    #[tokio::test]
    async fn run_that_fails_before_any_job_is_reported() {
        let script = Script::new(vec![poll(
            vec![check("clippy", CheckState::Passed, 1)],
            vec![
                done(1, "CI"),
                run(
                    3,
                    "Lint",
                    RunStatus::Completed,
                    Some(RunConclusion::StartupFailure),
                ),
            ],
        )]);

        let report = watch(script, false).await;

        assert_eq!(
            report,
            Report::new(
                format!("PR #978 (1f975f0): CI failed (Lint (startup_failure)) {URL}"),
                false
            )
        );
    }

    #[tokio::test]
    async fn superseded_run_does_not_fail_ci() {
        // run 4 replaced cancelled run 2 of the same workflow on the same commit
        let script = Script::new(vec![poll(
            vec![
                check("ios-ui", CheckState::Failed, 2),
                check("ios-ui", CheckState::Passed, 4),
            ],
            vec![
                run(
                    2,
                    "UI tests",
                    RunStatus::Completed,
                    Some(RunConclusion::Cancelled),
                ),
                done(4, "UI tests"),
            ],
        )]);

        let report = watch(script, false).await;

        assert_eq!(
            report,
            Report::new(format!("PR #978 (1f975f0): CI passed {URL}"), true)
        );
    }

    #[tokio::test]
    async fn head_move_ends_the_wait() {
        let script = Script::new(vec![Ok(Observation {
            head_sha: "abcdef0123456789".into(),
            checks: vec![],
            runs: vec![],
        })]);

        let report = watch(script, false).await;

        assert_eq!(
            report,
            Report::new(
                format!("PR #978: head moved from 1f975f0 to abcdef0 while waiting; resubmit for the new head {URL}"),
                false
            )
        );
    }

    #[tokio::test]
    async fn no_checks_after_the_grace_period() {
        // a repo without workflow files has nothing to wait for
        let report = PrWatch {
            source: Script::new(vec![poll(vec![], vec![])]),
            number: 978,
            url: URL.into(),
            sha: SHA.into(),
            expects_actions: false,
            timing: FAST,
        }
        .run(false)
        .await;

        assert_eq!(
            report,
            Report::new(format!("PR #978 (1f975f0): no CI checks {URL}"), true)
        );
    }

    #[tokio::test]
    async fn nothing_at_all_on_a_repo_with_workflows_is_no_ci_run() {
        let report = watch(Script::new(vec![poll(vec![], vec![])]), false).await;

        assert_eq!(
            report,
            Report::new(
                format!("PR #978 (1f975f0): no CI run (the repo has workflows but none ran on this commit) {URL}"),
                false
            )
        );
    }

    #[tokio::test]
    async fn outages_are_waited_out_and_bad_credentials_end_the_wait() {
        let passed = || {
            poll(
                vec![check("clippy", CheckState::Passed, 1)],
                vec![done(1, "CI")],
            )
        };
        let api_error = |status, rate_limited, message: &str| {
            Err(eyre::Report::new(ApiStatusError {
                status,
                rate_limited,
                message: message.into(),
            }))
        };

        // an outage and a rate limit longer than any fixed budget, then GitHub
        // answers again
        let mut outage = (0..50)
            .map(|_| api_error(StatusCode::BAD_GATEWAY, false, "502"))
            .collect::<Vec<_>>();
        outage.push(api_error(
            StatusCode::FORBIDDEN,
            true,
            "403: API rate limit exceeded",
        ));
        outage.push(Err(eyre!("connection reset")));
        outage.push(passed());
        let revoked = Script::new(vec![api_error(
            StatusCode::UNAUTHORIZED,
            false,
            "status 401: Bad credentials\nIf this is a private repository, authenticate",
        )]);
        let no_access = Script::new(vec![api_error(
            StatusCode::FORBIDDEN,
            false,
            "status 403: Resource not accessible by integration",
        )]);

        assert!(watch(Script::new(outage), false).await.ok);
        assert_eq!(
            watch(revoked, false).await,
            Report::new(
                format!("PR #978 (1f975f0): gave up, status 401: Bad credentials {URL}"),
                false
            )
        );
        assert!(!watch(no_access, false).await.ok);
    }

    #[tokio::test]
    async fn greptile_needs_five_of_five() {
        let passed = || {
            poll(
                vec![check("clippy", CheckState::Passed, 1)],
                vec![done(1, "CI")],
            )
        };
        let review = |score| GreptileReview {
            head_sha: SHA.into(),
            score,
        };
        let four = Script::new(vec![passed()]).with_greptile(vec![review(Some(4))]);

        assert_eq!(
            watch(four, true).await,
            Report::new(
                format!("PR #978 (1f975f0): CI passed; Greptile 4/5 {URL}"),
                false
            )
        );
    }

    #[tokio::test(start_paused = true)]
    async fn missing_and_stalled_reviews_have_the_same_deadline_after_ci_settles() {
        for delay in [Duration::ZERO, Duration::from_secs(3600)] {
            let mut source = Script::new(vec![poll(
                vec![check("clippy", CheckState::Passed, 1)],
                vec![done(1, "CI")],
            )]);
            source.review_delay = delay;
            let watch = PrWatch {
                source,
                number: 978,
                url: URL.into(),
                sha: SHA.into(),
                expects_actions: true,
                timing: Timing::GITHUB,
            };
            let start = tokio::time::Instant::now();
            assert_eq!(
                watch.run(true).await,
                Report::new(
                    format!(
                        "PR #978 (1f975f0): timed out waiting for Greptile after 10 minutes {URL}"
                    ),
                    false
                )
            );
            // one minute to settle CI plus ten minutes for the review
            assert_eq!(start.elapsed(), Duration::from_secs(660));
            assert_eq!(watch.source.observed.get(), 3);
        }
    }

    #[tokio::test]
    async fn ci_is_read_again_after_waiting_for_greptile() {
        // CI passed and settled, then a job was rerun and failed while Greptile
        // was still reviewing
        let passed = || {
            poll(
                vec![check("ios-ui", CheckState::Passed, 2)],
                vec![done(2, "UI tests")],
            )
        };
        let failed = poll(
            vec![check("ios-ui", CheckState::Failed, 2)],
            vec![run(
                2,
                "UI tests",
                RunStatus::Completed,
                Some(RunConclusion::Failure),
            )],
        );
        let review = |score| GreptileReview {
            head_sha: SHA.into(),
            score,
        };
        let script = Script::new(vec![passed(), passed(), passed(), failed])
            .with_greptile(vec![review(None), review(Some(5))]);

        assert_eq!(
            watch(script, true).await,
            Report::new(
                format!("PR #978 (1f975f0): CI failed (ios-ui); Greptile 5/5 {URL}"),
                false
            )
        );
    }

    #[tokio::test]
    async fn result_stays_on_one_line() {
        let script = Script::new(vec![poll(
            vec![check("test\nmacOS", CheckState::Failed, 1)],
            vec![run(
                1,
                "CI",
                RunStatus::Completed,
                Some(RunConclusion::Failure),
            )],
        )]);

        let report = watch(script, false).await;

        assert_eq!(
            report.line,
            format!("PR #978 (1f975f0): CI failed (test macOS) {URL}")
        );
    }

    #[tokio::test]
    async fn runs_of_another_pr_on_the_same_commit_do_not_count() {
        // PR 979 shares the head commit; its newer run passed while ours failed
        let mut other = done(5, "CI");
        other.pull_requests = vec![RunPullRequest { number: 979 }];
        let script = Script::new(vec![poll(
            vec![
                check("clippy", CheckState::Failed, 1),
                check("clippy", CheckState::Passed, 5),
            ],
            vec![
                run(1, "CI", RunStatus::Completed, Some(RunConclusion::Failure)),
                other,
            ],
        )]);

        let report = watch(script, false).await;

        assert_eq!(
            report,
            Report::new(
                format!("PR #978 (1f975f0): CI failed (clippy) {URL}"),
                false
            )
        );
    }
}
