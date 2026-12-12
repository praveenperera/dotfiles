//! `cmd ship watch-run`: wait for the GitHub Actions run of one workflow on one
//! commit, such as a release
//!
//! `gh run list --limit 1` right after a push or tag can return the previous run,
//! which makes a deploy install the old version, so the run is matched to the commit,
//! and for a tag to the tag, since a branch push of the same commit runs the same
//! workflow

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use clap::Args;
use eyre::{bail, Context, Result};

use super::{one_line, Repo, Report, Retry};
use crate::github::ci::{RunConclusion, RunStatus, WorkflowRun};
use crate::github::{ApiStatusError, Github};

#[derive(Debug, Clone, Args)]
pub struct WatchRunArgs {
    /// Workflow name, such as `Release`, or file, such as `release.yml`
    workflow: String,

    /// Commit, branch, or tag the run is for. Without --repo it is resolved in the
    /// current checkout, then on GitHub when the checkout does not have it; with
    /// --repo it is resolved on GitHub, where `HEAD` means the default branch. For
    /// a tag, only a run the tag started counts, not a branch push's run on the
    /// same commit
    rev: String,

    /// Repository as owner/name [default: the current directory's]
    #[arg(long)]
    repo: Option<String>,
}

pub(super) async fn run(args: WatchRunArgs) -> Result<Report> {
    // --repo may name a repository other than the current directory's, whose
    // refs would then resolve to unrelated commits
    let source = match args.repo {
        Some(_) => RevSource::Github,
        None => RevSource::Checkout,
    };
    let watch = RunWatch {
        github: Github::new(None)?,
        repo: Repo::resolve(args.repo.as_deref())?,
        workflow: args.workflow,
        timing: Timing::GITHUB,
    };
    let target = watch.resolve(&args.rev, source).await?;

    watch.wait(&target).await
}

/// The commit a run is wanted for, and the ref that must have started it
#[derive(Debug, Clone, PartialEq, Eq)]
struct Target {
    sha: String,
    trigger: Trigger,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Trigger {
    /// Any run on the commit, such as for a sha or branch
    AnyRef,
    /// Only a run the tag started; the branch push of the same commit runs the
    /// same workflows first, and its run is not the release
    Tag(String),
}

impl Target {
    fn wants(&self, run: &WorkflowRun) -> bool {
        match &self.trigger {
            Trigger::AnyRef => true,
            Trigger::Tag(tag) => run.head_branch.as_deref() == Some(tag),
        }
    }
}

/// Where a rev given on the command line is looked up
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RevSource {
    /// The current checkout is the watched repository, so local names such as
    /// `HEAD~1` work; a tag or branch it has not fetched yet is looked up on GitHub
    Checkout,
    /// Only GitHub can say, since the current directory may be another repository
    Github,
}

/// Poll cadence and patience, so tests can run them without waiting
#[derive(Debug, Clone, Copy)]
struct Timing {
    /// Delay between polls while looking up the rev or the run
    find_poll: Duration,
    /// Answered polls without the run before it counts as never starting
    find_polls: u32,
    /// Delay between polls of a run that is still going
    run_poll: Duration,
}

impl Timing {
    /// A new run takes a few seconds to register after a push; give it 10 minutes
    /// of answered polls, so an outage does not use them up
    const GITHUB: Self = Self {
        find_poll: Duration::from_secs(10),
        find_polls: 60,
        run_poll: Duration::from_secs(20),
    };
}

struct RunWatch {
    github: Github,
    repo: Repo,
    workflow: String,
    timing: Timing,
}

impl RunWatch {
    /// The full commit sha of `rev`, peeling an annotated tag to its commit, and
    /// whether `rev` is a tag
    async fn resolve(&self, rev: &str, source: RevSource) -> Result<Target> {
        if source == RevSource::Checkout {
            match rev_parse(rev) {
                Ok(sha) => {
                    let trigger = match local_tag(rev) {
                        Some(tag) => Trigger::Tag(tag),
                        None => Trigger::AnyRef,
                    };
                    return Ok(Target { sha, trigger });
                }
                Err(error) => eprintln!("{}; looking {rev} up on GitHub", one_line(&error)),
            }
        }

        let tag_name = ["refs/tags/", "tags/"]
            .iter()
            .find_map(|prefix| rev.strip_prefix(prefix));
        // GitHub's commits API knows `refs/tags/<name>` but answers `tags/<name>` with 422
        let qualified = tag_name.map(|tag| format!("refs/tags/{tag}"));
        let rev = qualified.as_deref().unwrap_or(rev);
        let tag_name = tag_name.unwrap_or(rev);
        let Repo { owner, name } = &self.repo;
        let mut errors = Retry::new();
        loop {
            let lookup = async {
                let sha = self.github.fetch_commit_sha(owner, name, rev).await?;
                let is_tag = self.github.fetch_is_tag(owner, name, tag_name).await?;
                eyre::Ok((sha, is_tag))
            };

            match lookup.await {
                Ok((sha, is_tag)) => {
                    let trigger = match is_tag {
                        true => Trigger::Tag(tag_name.to_string()),
                        false => Trigger::AnyRef,
                    };
                    return Ok(Target { sha, trigger });
                }
                // GitHub answers an unknown rev with 422, which no retry can fix
                Err(error) if is_unprocessable(&error) => return Err(error),
                Err(error) => errors.absorb(error)?,
            }

            tokio::time::sleep(self.timing.find_poll).await;
        }
    }

    /// Wait for the workflow's run for `target` to end, and report how it ended
    async fn wait(&self, target: &Target) -> Result<Report> {
        let workflow = &self.workflow;
        let Some(id) = self.find_run(target).await? else {
            let sha = &target.sha;
            let line = match &target.trigger {
                Trigger::AnyRef => format!("{workflow}: no run for {sha} after 10 minutes"),
                Trigger::Tag(tag) => {
                    format!("{workflow}: no run for tag {tag} ({sha}) after 10 minutes")
                }
            };
            return Ok(Report::new(line, false));
        };

        let run = self.wait_for_completion(id).await?;
        let attempt = run.run_attempt;
        let url = &run.html_url;
        // only success counts: a run whose jobs were all skipped released nothing
        if run.conclusion == Some(RunConclusion::Success) {
            return Ok(Report::new(
                format!("{workflow} run {id} attempt {attempt}: success {url}"),
                true,
            ));
        }

        let Repo { owner, name } = &self.repo;
        let failed = self
            .github
            .fetch_failed_jobs(owner, name, id, attempt)
            .await
            .map(|jobs| jobs.join(", "))
            .unwrap_or_else(|error| format!("could not list jobs: {}", one_line(&error)));
        let conclusion = run.conclusion.map_or("unknown", |c| c.as_str());

        // the attempt tells this ending apart from a rerun started after it
        Ok(Report::new(
            format!("{workflow} run {id} attempt {attempt}: {conclusion} ({failed}) {url}"),
            false,
        ))
    }

    async fn find_run(&self, target: &Target) -> Result<Option<u64>> {
        let mut errors = Retry::new();
        let mut answered = 0;

        while answered < self.timing.find_polls {
            match self.matching_runs(target).await {
                Ok(runs) => {
                    if let Some(run) = run_to_watch(&runs, &self.workflow) {
                        return Ok(Some(run.id));
                    }

                    errors.succeeded();
                    answered += 1;
                }
                Err(error) => errors.absorb(error)?,
            }

            tokio::time::sleep(self.timing.find_poll).await;
        }

        Ok(None)
    }

    /// The runs for `target`. GitHub's `head_sha` filter can leave a run out for
    /// hours, as it did cln's v0.3.9 Release run 46924980413 and gpu-ab's v0.4.0
    /// Release run 46928046159, while the workflow's own run list showed them, so
    /// when the filtered list has no run of the workflow those lists are searched
    /// by commit too
    async fn matching_runs(&self, target: &Target) -> Result<Vec<WorkflowRun>> {
        let Repo { owner, name } = &self.repo;
        let mut runs = self
            .github
            .fetch_workflow_runs(owner, name, &target.sha)
            .await?;
        runs.retain(|run| target.wants(run));
        if run_to_watch(&runs, &self.workflow).is_some() {
            return Ok(runs);
        }

        let workflows = self.github.fetch_workflows(owner, name).await?;
        let mut found = Vec::new();
        for workflow in workflows
            .iter()
            .filter(|workflow| names(&self.workflow, Some(&workflow.name), &workflow.path))
        {
            let mut runs = self
                .github
                .fetch_runs_of_workflow(owner, name, workflow.id)
                .await?;
            runs.retain(|run| run.head_sha == target.sha && target.wants(run));
            found.extend(runs);
        }
        Ok(found)
    }

    /// Poll run `id` until it completes. A job held by an environment's
    /// protection rules, such as a required reviewer, leaves the run `waiting`,
    /// which is not an ending
    async fn wait_for_completion(&self, id: u64) -> Result<WorkflowRun> {
        let Repo { owner, name } = &self.repo;
        let mut errors = Retry::new();
        let mut waiting = false;

        loop {
            match self.github.fetch_workflow_run(owner, name, id).await {
                Ok(run) if run.is_completed() => return Ok(run),
                Ok(run) => {
                    errors.succeeded();

                    let now_waiting = run.status == RunStatus::Waiting;
                    if now_waiting && !waiting {
                        eprintln!(
                            "{} run {id} attempt {} is waiting for an environment approval",
                            self.workflow, run.run_attempt
                        );
                    }

                    waiting = now_waiting;
                }
                Err(error) => errors.absorb(error)?,
            }

            tokio::time::sleep(self.timing.run_poll).await;
        }
    }
}

/// The full commit sha of `rev` in the current checkout
fn rev_parse(rev: &str) -> Result<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--verify", &format!("{rev}^{{commit}}")])
        .output()
        .context("could not run git rev-parse")?;

    if !output.status.success() {
        bail!(
            "git rev-parse {rev} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// The tag `rev` names in the current checkout, however it is spelled, such as `v1`,
/// `tags/v1` or `refs/tags/v1`
fn local_tag(rev: &str) -> Option<String> {
    local_tag_in(Path::new("."), rev)
}

fn local_tag_in(checkout: &Path, rev: &str) -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--symbolic-full-name", rev])
        .current_dir(checkout)
        .output()
        .ok()?;
    let full = String::from_utf8_lossy(&output.stdout);

    full.trim()
        .strip_prefix("refs/tags/")
        .filter(|_| output.status.success())
        .map(str::to_owned)
}

fn is_unprocessable(error: &eyre::Report) -> bool {
    error
        .downcast_ref::<ApiStatusError>()
        .is_some_and(|error| error.status == reqwest::StatusCode::UNPROCESSABLE_ENTITY)
}

/// The run of `workflow` to wait for. A run still going wins over a newer
/// finished one, since a rerun keeps its old id and the release it retries is
/// not out yet
fn run_to_watch<'a>(runs: &'a [WorkflowRun], workflow: &str) -> Option<&'a WorkflowRun> {
    runs.iter()
        .filter(|run| names(workflow, run.name.as_deref(), &run.path))
        .max_by_key(|run| (!run.is_completed(), run.id))
}

/// Whether `workflow` names the workflow with display name `name` at `path`,
/// by display name or by path, file, or file stem
fn names(workflow: &str, name: Option<&str>, path: &str) -> bool {
    // a reusable or remote workflow's path ends in `@<ref>`
    let path = path.split_once('@').map_or(path, |(path, _)| path);
    let file = path.rsplit('/').next().unwrap_or(path);
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    name == Some(workflow) || [path, file, stem].contains(&workflow)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::{json, Value};
    use wiremock::{
        matchers::{header, method, path, query_param},
        Mock, MockServer, ResponseTemplate,
    };

    use super::{local_tag_in, run_to_watch, RevSource, RunWatch, Target, Timing, Trigger};
    use crate::cmd::ship::{Repo, Report};
    use crate::github::ci::{RunStatus, WorkflowRun};
    use crate::github::Github;

    const SHA: &str = "1b5a76f47e17c128a3b5b544e98c901600c36c4b";
    const URL: &str = "https://github.com/o/r/actions/runs/7";

    const FAST: Timing = Timing {
        find_poll: Duration::ZERO,
        find_polls: 3,
        run_poll: Duration::ZERO,
    };

    fn run(id: u64, name: &str, path: &str, status: RunStatus) -> WorkflowRun {
        WorkflowRun {
            id,
            name: Some(name.into()),
            path: path.into(),
            event: "push".into(),
            status,
            conclusion: None,
            run_attempt: 1,
            html_url: String::new(),
            pull_requests: Vec::new(),
            head_branch: None,
            head_sha: String::new(),
        }
    }

    /// Run 7 of the Package workflow on `SHA`, as the runs API spells it
    fn package_run(status: &str, conclusion: Option<&str>) -> Value {
        json!({
            "id": 7, "name": "Package", "path": ".github/workflows/package.yml",
            "event": "push", "status": status, "conclusion": conclusion,
            "run_attempt": 1, "html_url": URL, "head_branch": "v0.8.0-only-on-github"
        })
    }

    async fn mount_runs_list(server: &MockServer, run: Value) {
        Mock::given(method("GET"))
            .and(path("/repos/o/r/actions/runs"))
            .and(query_param("head_sha", SHA))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"total_count": 1, "workflow_runs": [run]})),
            )
            .mount(server)
            .await;
    }

    fn any_ref(sha: &str) -> Target {
        Target {
            sha: sha.into(),
            trigger: Trigger::AnyRef,
        }
    }

    fn watch(server: &MockServer) -> RunWatch {
        RunWatch {
            github: Github::with_base_url(server.uri(), None).unwrap(),
            repo: Repo::parse("o/r").unwrap(),
            workflow: "Package".into(),
            timing: FAST,
        }
    }

    #[tokio::test]
    async fn approval_gate_is_waited_through() {
        // the Publish to PyPI job waits for the pypi environment's reviewer for
        // three polls, then fails after approval
        let server = MockServer::start().await;
        mount_runs_list(&server, package_run("waiting", None)).await;
        Mock::given(method("GET"))
            .and(path("/repos/o/r/actions/runs/7"))
            .respond_with(ResponseTemplate::new(200).set_body_json(package_run("waiting", None)))
            .up_to_n_times(3)
            .expect(3)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/repos/o/r/actions/runs/7"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(package_run("completed", Some("failure"))),
            )
            .mount(&server)
            .await;
        // only the ended attempt's jobs name the failure; a rerun's queued jobs do not
        Mock::given(method("GET"))
            .and(path("/repos/o/r/actions/runs/7/attempts/1/jobs"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "total_count": 2,
                "jobs": [
                    {"name": "Publish to TestPyPI", "conclusion": "success"},
                    {"name": "Publish to PyPI", "conclusion": "failure"}
                ]
            })))
            .mount(&server)
            .await;

        let report = watch(&server).wait(&any_ref(SHA)).await.unwrap();

        assert_eq!(
            report,
            Report::new(
                format!("Package run 7 attempt 1: failure (Publish to PyPI) {URL}"),
                false
            )
        );
    }

    #[tokio::test]
    async fn rev_only_on_github_is_resolved_there() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/repos/o/r/commits/v0.8.0-only-on-github"))
            .and(header("Accept", "application/vnd.github.sha"))
            .respond_with(ResponseTemplate::new(200).set_body_string(SHA))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/repos/o/r/commits/v9.9.9"))
            .respond_with(ResponseTemplate::new(422).set_body_json(json!({
                "message": "No commit found for SHA: v9.9.9", "status": "422"
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path(
                "/repos/o/r/git/matching-refs/tags/v0.8.0-only-on-github",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"ref": "refs/tags/v0.8.0-only-on-github"}
            ])))
            .mount(&server)
            .await;
        mount_runs_list(&server, package_run("completed", Some("success"))).await;
        Mock::given(method("GET"))
            .and(path("/repos/o/r/actions/runs/7"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(package_run("completed", Some("success"))),
            )
            .mount(&server)
            .await;
        // GitHub answers `tags/<name>` with 422 and knows `refs/tags/<name>`
        Mock::given(method("GET"))
            .and(path("/repos/o/r/commits/refs/tags/v0.8.0-only-on-github"))
            .respond_with(ResponseTemplate::new(200).set_body_string(SHA))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/repos/o/r/commits/tags/v0.8.0-only-on-github"))
            .respond_with(ResponseTemplate::new(422).set_body_json(json!({
                "message": "No commit found for SHA: tags/v0.8.0-only-on-github"
            })))
            .mount(&server)
            .await;
        let watch = watch(&server);

        let spelled = watch
            .resolve("tags/v0.8.0-only-on-github", RevSource::Github)
            .await
            .unwrap();
        assert_eq!(
            spelled.trigger,
            Trigger::Tag("v0.8.0-only-on-github".into())
        );

        // with --repo the local checkout is never consulted, and without it a tag
        // the checkout has not fetched is looked up on GitHub
        for source in [RevSource::Github, RevSource::Checkout] {
            let sha = watch
                .resolve("v0.8.0-only-on-github", source)
                .await
                .unwrap();
            assert_eq!(
                sha,
                Target {
                    sha: SHA.into(),
                    trigger: Trigger::Tag("v0.8.0-only-on-github".into()),
                }
            );
        }

        let report = watch
            .wait(&Target {
                sha: SHA.into(),
                trigger: Trigger::Tag("v0.8.0-only-on-github".into()),
            })
            .await
            .unwrap();
        assert_eq!(
            report,
            Report::new(format!("Package run 7 attempt 1: success {URL}"), true)
        );

        // a rev GitHub does not know ends the watch rather than retrying forever
        let unknown = tokio::time::timeout(
            Duration::from_secs(5),
            watch.resolve("v9.9.9", RevSource::Github),
        )
        .await
        .expect("an unknown rev is not retried");
        assert!(format!("{:#}", unknown.unwrap_err()).contains("No commit found for SHA: v9.9.9"));
    }

    #[tokio::test]
    async fn tag_watch_skips_the_branch_run_on_the_same_commit() {
        // avencera/speakrs v0.8.0 as GitHub recorded it: the master push of
        // 1b5a76f ran Package as 43513925291, and the tag push ran it again as
        // 43513951925 about 30 seconds later. The first two polls see only the
        // master push's runs, as they did before the tag's runs registered
        let recorded: Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/ship/speakrs-v0.8.0-runs.json"
        )))
        .unwrap();
        let all_runs = recorded["workflow_runs"].as_array().unwrap().clone();
        let master_runs = all_runs
            .iter()
            .filter(|run| run["head_branch"] == "master")
            .cloned()
            .collect::<Vec<_>>();
        let tag_package = all_runs
            .iter()
            .find(|run| run["id"] == 43513951925_u64)
            .unwrap()
            .clone();

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/repos/avencera/speakrs/commits/v0.8.0"))
            .respond_with(ResponseTemplate::new(200).set_body_string(SHA))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path(
                "/repos/avencera/speakrs/git/matching-refs/tags/v0.8.0",
            ))
            .respond_with(
                ResponseTemplate::new(200).set_body_string(include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/fixtures/ship/speakrs-v0.8.0-matching-refs.json"
                ))),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/repos/avencera/speakrs/actions/runs"))
            .and(query_param("head_sha", SHA))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                json!({"total_count": master_runs.len(), "workflow_runs": master_runs}),
            ))
            .up_to_n_times(2)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/repos/avencera/speakrs/actions/runs"))
            .and(query_param("head_sha", SHA))
            .respond_with(ResponseTemplate::new(200).set_body_json(&recorded))
            .mount(&server)
            .await;
        // Package's own run list, which the watch also searches while the
        // commit's list has no Package run for the tag, held only the master
        // push's then
        Mock::given(method("GET"))
            .and(path("/repos/avencera/speakrs/actions/workflows"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "total_count": 1,
                "workflows": [{
                    "id": 285293742,
                    "name": "Package",
                    "path": ".github/workflows/package.yml",
                    "state": "active",
                }],
            })))
            .mount(&server)
            .await;
        let master_package = master_runs
            .iter()
            .filter(|run| run["name"] == "Package")
            .cloned()
            .collect::<Vec<_>>();
        Mock::given(method("GET"))
            .and(path(
                "/repos/avencera/speakrs/actions/workflows/285293742/runs",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                json!({"total_count": master_package.len(), "workflow_runs": master_package}),
            ))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/repos/avencera/speakrs/actions/runs/43513951925"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&tag_package))
            .mount(&server)
            .await;
        let watch = RunWatch {
            github: Github::with_base_url(server.uri(), None).unwrap(),
            repo: Repo::parse("avencera/speakrs").unwrap(),
            workflow: "Package".into(),
            timing: FAST,
        };

        let target = watch.resolve("v0.8.0", RevSource::Github).await.unwrap();
        let report = watch.wait(&target).await.unwrap();

        assert_eq!(
            report,
            Report::new(
                "Package run 43513951925 attempt 1: success https://github.com/avencera/speakrs/actions/runs/43513951925".into(),
                true
            )
        );
    }

    /// Replay a release whose run GitHub's `head_sha` filter left out, from the
    /// fixtures `<prefix>-runs-by-sha.json`, `<repo>-workflows.json`,
    /// `<repo>-release-runs.json` and `<prefix>-release-run.json`
    async fn replay_filtered_out_release(
        repo: &str,
        prefix: &str,
        workflow: u64,
        target: Target,
        run: u64,
    ) -> Report {
        let fixture = |name: &str| {
            std::fs::read_to_string(format!(
                "{}/tests/fixtures/ship/{name}",
                env!("CARGO_MANIFEST_DIR")
            ))
            .unwrap()
        };
        let short = repo.rsplit('/').next().unwrap();
        let mounts = [
            (
                format!("/repos/{repo}/actions/runs"),
                format!("{prefix}-runs-by-sha.json"),
            ),
            (
                format!("/repos/{repo}/actions/workflows"),
                format!("{short}-workflows.json"),
            ),
            (
                format!("/repos/{repo}/actions/workflows/{workflow}/runs"),
                format!("{short}-release-runs.json"),
            ),
            (
                format!("/repos/{repo}/actions/runs/{run}"),
                format!("{prefix}-release-run.json"),
            ),
        ];
        let server = MockServer::start().await;
        for (route, file) in mounts {
            Mock::given(method("GET"))
                .and(path(route))
                .respond_with(ResponseTemplate::new(200).set_body_string(fixture(&file)))
                .mount(&server)
                .await;
        }
        let watch = RunWatch {
            github: Github::with_base_url(server.uri(), None).unwrap(),
            repo: Repo::parse(repo).unwrap(),
            workflow: "Release".into(),
            timing: FAST,
        };

        watch.wait(&target).await.unwrap()
    }

    #[tokio::test]
    async fn run_left_out_of_the_commit_filter_is_found_in_the_workflows_runs() {
        // praveenperera/cln v0.3.9 as GitHub reported it on 2026-12-02, trimmed to
        // the fields the watcher reads since cln is private: listing runs by the
        // release commit returned none for hours, while Release's own run list
        // had run 46924980413. `cmd ship watch-run Release HEAD` watched any ref
        let cln = replay_filtered_out_release(
            "praveenperera/cln",
            "cln-v0.3.9",
            385997846,
            any_ref("de2faf7b63a38a8a710c7875f13b831b13bae4d8"),
            46924980413,
        )
        .await;

        // praveenperera/gpu-ab v0.4.0 on the same day, watched by its tag: the
        // commit's list stayed empty 25 minutes after run 46928046159 started
        let gpu_ab = replay_filtered_out_release(
            "praveenperera/gpu-ab",
            "gpu-ab-v0.4.0",
            420924030,
            Target {
                sha: "317009d896b5a8a9f803e50ab7bcc857f916ba1d".into(),
                trigger: Trigger::Tag("v0.4.0".into()),
            },
            46928046159,
        )
        .await;

        assert_eq!(
            [cln, gpu_ab],
            [
                Report::new(
                    "Release run 46924980413 attempt 1: success https://github.com/praveenperera/cln/actions/runs/46924980413".into(),
                    true
                ),
                Report::new(
                    "Release run 46928046159 attempt 1: success https://github.com/praveenperera/gpu-ab/actions/runs/46928046159".into(),
                    true
                ),
            ]
        );
    }

    #[test]
    fn a_tag_is_a_tag_however_it_is_spelled() {
        let repo = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            let status = std::process::Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args)
                .current_dir(repo.path())
                .output()
                .unwrap()
                .status;
            assert!(status.success(), "git {args:?}");
        };
        git(&["init", "-q", "-b", "master"]);
        git(&["commit", "-q", "--allow-empty", "-m", "one"]);
        git(&["tag", "-a", "v0.0.100", "-m", "v0.0.100"]);

        for rev in ["v0.0.100", "tags/v0.0.100", "refs/tags/v0.0.100"] {
            assert_eq!(
                local_tag_in(repo.path(), rev).as_deref(),
                Some("v0.0.100"),
                "{rev}"
            );
        }
        assert_eq!(local_tag_in(repo.path(), "master"), None);
        assert_eq!(local_tag_in(repo.path(), "HEAD"), None);
    }

    #[test]
    fn matches_workflow_by_name_or_file_and_takes_the_newest() {
        let runs = [
            run(
                10,
                "Release",
                ".github/workflows/release.yml",
                RunStatus::Completed,
            ),
            run(
                12,
                "Release",
                ".github/workflows/release.yml",
                RunStatus::Completed,
            ),
            run(11, "CI", ".github/workflows/ci.yml", RunStatus::Completed),
            run(
                13,
                "Build",
                ".github/workflows/build.yml@main",
                RunStatus::Completed,
            ),
        ];

        let id = |workflow| run_to_watch(&runs, workflow).map(|run| run.id);

        assert_eq!(id("Release"), Some(12));
        assert_eq!(id("release.yml"), Some(12));
        assert_eq!(id(".github/workflows/release.yml"), Some(12));
        assert_eq!(id("release"), Some(12));
        assert_eq!(id("ci"), Some(11));
        assert_eq!(id("build.yml"), Some(13));
        assert_eq!(id("Deploy"), None);
    }

    #[test]
    fn rerun_of_an_older_run_wins_over_a_newer_finished_one() {
        let runs = [
            run(
                10,
                "Release",
                ".github/workflows/release.yml",
                RunStatus::InProgress,
            ),
            run(
                11,
                "Release",
                ".github/workflows/release.yml",
                RunStatus::Completed,
            ),
        ];

        assert_eq!(run_to_watch(&runs, "Release").map(|run| run.id), Some(10));
    }
}
