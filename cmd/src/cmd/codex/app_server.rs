use super::fs::SessionMarkerHandle;
use eyre::{eyre, Result, WrapErr};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc,
};
use std::thread::JoinHandle;
use std::time::Duration;
use tokio::net::UnixStream;
use tokio_tungstenite::{client_async, tungstenite::Message, WebSocketStream};

const APP_SERVER_START_TIMEOUT: Duration = Duration::from_secs(10);
const APP_SERVER_REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
const APP_SERVER_CONNECT_ATTEMPT_TIMEOUT: Duration = Duration::from_millis(500);
const APP_SERVER_RETRY_INTERVAL: Duration = Duration::from_millis(50);
const APP_SERVER_STOP_TIMEOUT: Duration = Duration::from_secs(2);
const TUI_SIGNAL_GRACE_PERIOD: Duration = Duration::from_millis(250);
const TUI_STOP_TIMEOUT: Duration = Duration::from_secs(2);
const PERSISTED_THREAD_MAX_RETRY_INTERVAL: Duration = Duration::from_secs(1);
const APP_SERVER_SOCKET_DIR: &str = "app-server-control";
const APP_SERVER_SOCKET_NAME: &str = "app-server-control.sock";
const WRITER_CONFLICT_PREFIX: &str = "thread-store conflict: thread ";
const WRITER_CONFLICT_SUFFIX: &str = " already has an active writer";
#[cfg(unix)]
const MAX_UNIX_SOCKET_PATH_BYTES: usize = 103;

/// Client name this integration registers with the app-server. Codex records it
/// as the originator of threads the tmux TUI starts
pub(crate) const CLIENT_NAME: &str = "dotfiles_tmux";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum SessionControl {
    Local {
        socket_path: PathBuf,
    },
    External,
    Embedded,
    #[default]
    Legacy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SessionThread {
    pub(crate) id: String,
    pub(crate) rollout_path: Option<PathBuf>,
    pub(crate) name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SessionMarker {
    #[serde(default)]
    pub(crate) version: u8,
    #[serde(alias = "pid")]
    pub(crate) owner_pid: u32,
    #[serde(default)]
    pub(crate) session_pid: Option<u32>,
    #[serde(default)]
    pub(crate) app_server_pid: Option<u32>,
    pub(crate) started_at: chrono::DateTime<chrono::Utc>,
    pub(crate) launch_home: PathBuf,
    #[serde(default)]
    pub(crate) pane_id: Option<String>,
    #[serde(default)]
    pub(crate) control: SessionControl,
    #[serde(default)]
    pub(crate) current_thread: Option<SessionThread>,
}

impl SessionMarker {
    pub(crate) const VERSION: u8 = 3;

    pub(crate) fn new(
        owner_pid: u32,
        launch_home: PathBuf,
        pane_id: Option<String>,
        control: SessionControl,
    ) -> Self {
        Self {
            version: Self::VERSION,
            owner_pid,
            session_pid: None,
            app_server_pid: None,
            started_at: chrono::Utc::now(),
            launch_home,
            pane_id,
            control,
            current_thread: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AppServerLaunch {
    Managed {
        tui_args: Vec<std::ffi::OsString>,
        config_overrides: Vec<ConfigOverride>,
        strict_config: bool,
        initial_thread_sync: InitialThreadSync,
    },
    External,
    Embedded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InitialThreadSync {
    EventsOnly,
    ResolveLoadedThread,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConfigOverride {
    pub(crate) key: String,
    pub(crate) value: String,
}

pub(crate) fn plan_app_server_launch(args: &[std::ffi::OsString]) -> AppServerLaunch {
    if has_option(args, |value| {
        value == "--remote"
            || value.starts_with("--remote=")
            || value == "--remote-auth-token-env"
            || value.starts_with("--remote-auth-token-env=")
    }) {
        return AppServerLaunch::External;
    }
    if has_option(args, |value| {
        value == "--profile"
            || value.starts_with("--profile=")
            || value == "-p"
            || (value.starts_with("-p") && value.len() > 2)
            || value == "--dangerously-bypass-hook-trust"
    }) {
        return AppServerLaunch::Embedded;
    }

    let mut tui_args = Vec::with_capacity(args.len());
    let mut config_overrides = Vec::new();
    let mut strict_config = false;
    let mut web_search = false;
    let mut saw_positional = false;
    let mut index = 0;

    while index < args.len() {
        let value = args[index].to_string_lossy();
        if value == "--" {
            tui_args.extend_from_slice(&args[index..]);
            break;
        }
        if value == "--strict-config" {
            strict_config = true;
            index += 1;
            continue;
        }
        if value == "--search" {
            web_search = true;
            index += 1;
            continue;
        }
        if matches!(value.as_ref(), "-c" | "--config" | "--enable" | "--disable") {
            let Some(raw_value) = args.get(index + 1).and_then(|arg| arg.to_str()) else {
                return AppServerLaunch::Embedded;
            };
            let Some(config_override) = config_override(&value, raw_value) else {
                return AppServerLaunch::Embedded;
            };
            config_overrides.push(config_override);
            index += 2;
            continue;
        }
        if let Some(raw_value) = value.strip_prefix("--config=") {
            let Some(config_override) = config_override("--config", raw_value) else {
                return AppServerLaunch::Embedded;
            };
            config_overrides.push(config_override);
            index += 1;
            continue;
        }
        if let Some(raw_value) = value.strip_prefix("--enable=") {
            config_overrides.push(feature_override(raw_value, true));
            index += 1;
            continue;
        }
        if let Some(raw_value) = value.strip_prefix("--disable=") {
            config_overrides.push(feature_override(raw_value, false));
            index += 1;
            continue;
        }
        if let Some(raw_value) = value.strip_prefix("-c").filter(|value| !value.is_empty()) {
            let Some(config_override) = config_override("-c", raw_value) else {
                return AppServerLaunch::Embedded;
            };
            config_overrides.push(config_override);
            index += 1;
            continue;
        }

        if !value.starts_with('-') {
            if !saw_positional && is_noninteractive_subcommand(&value) {
                return AppServerLaunch::Embedded;
            }
            saw_positional = true;
        }

        tui_args.push(args[index].clone());
        if option_takes_one_value(&value) {
            let Some(option_value) = args.get(index + 1) else {
                return AppServerLaunch::Embedded;
            };
            tui_args.push(option_value.clone());
            index += 2;
        } else {
            index += 1;
        }
    }

    if web_search {
        config_overrides.push(ConfigOverride {
            key: "web_search".into(),
            value: "\"live\"".into(),
        });
    }

    let initial_thread_sync = codex_command_index(&tui_args)
        .and_then(|command_index| tui_args.get(command_index))
        .filter(|command| command.as_os_str() == "resume")
        .map_or(InitialThreadSync::EventsOnly, |_| {
            InitialThreadSync::ResolveLoadedThread
        });

    AppServerLaunch::Managed {
        tui_args,
        config_overrides,
        strict_config,
        initial_thread_sync,
    }
}

pub(crate) fn writer_conflict_retry_args(
    args: &[std::ffi::OsString],
    conflict: &ThreadWriterConflict,
) -> Vec<std::ffi::OsString> {
    let had_last = args.iter().any(|arg| arg.to_str() == Some("--last"));
    let mut retry_args = args
        .iter()
        .filter(|arg| arg.to_str() != Some("--last"))
        .cloned()
        .collect::<Vec<_>>();
    let Some(resume_index) = retry_args
        .iter()
        .position(|arg| arg.to_str() == Some("resume"))
    else {
        return retry_args;
    };
    let target_index = (!had_last)
        .then(|| session_target_index(&retry_args, resume_index + 1))
        .flatten();
    let thread_id = std::ffi::OsString::from(conflict.thread_id());
    match target_index {
        Some(target_index) => retry_args[target_index] = thread_id,
        None => retry_args.insert(resume_index + 1, thread_id),
    }

    retry_args
}

pub(crate) fn take_resume_force_flag(args: &mut Vec<std::ffi::OsString>) -> bool {
    let Some(command_index) = codex_command_index(args) else {
        return false;
    };
    if args[command_index] != "resume" {
        return false;
    }

    let option_boundary = args
        .iter()
        .position(|arg| arg == "--")
        .unwrap_or(args.len());
    let Some(force_index) = args[..option_boundary]
        .iter()
        .position(|arg| matches!(arg.to_str(), Some("-f" | "--force")))
    else {
        return false;
    };

    args.remove(force_index);
    true
}

fn codex_command_index(args: &[std::ffi::OsString]) -> Option<usize> {
    let mut index = 0;
    while index < args.len() {
        let value = args[index].to_string_lossy();
        if value == "--" {
            return (index + 1 < args.len()).then_some(index + 1);
        }

        if option_takes_one_value(&value)
            || matches!(
                value.as_ref(),
                "-c" | "--config"
                    | "--enable"
                    | "--disable"
                    | "--remote"
                    | "--remote-auth-token-env"
                    | "--profile"
                    | "-p"
            )
        {
            index += 2;
            continue;
        }

        if value.starts_with('-') {
            index += 1;
            continue;
        }

        return Some(index);
    }

    None
}

fn session_target_index(args: &[std::ffi::OsString], start: usize) -> Option<usize> {
    let mut index = start;
    while index < args.len() {
        let value = args[index].to_string_lossy();
        if value == "--" {
            return (index + 1 < args.len()).then_some(index + 1);
        }
        if option_takes_one_value(&value) {
            index += 2;
            continue;
        }
        if value.starts_with('-') {
            index += 1;
            continue;
        }

        return Some(index);
    }

    None
}

fn has_option(args: &[std::ffi::OsString], predicate: impl Fn(&str) -> bool) -> bool {
    args.iter()
        .map(|arg| arg.to_string_lossy())
        .take_while(|arg| arg != "--")
        .any(|arg| predicate(&arg))
}

fn config_override(flag: &str, raw_value: &str) -> Option<ConfigOverride> {
    match flag {
        "--enable" => Some(feature_override(raw_value, true)),
        "--disable" => Some(feature_override(raw_value, false)),
        "-c" | "--config" => {
            let (key, value) = raw_value.split_once('=')?;
            (!key.trim().is_empty()).then(|| ConfigOverride {
                key: key.trim().to_owned(),
                value: value.to_owned(),
            })
        }
        _ => None,
    }
}

fn feature_override(feature: &str, enabled: bool) -> ConfigOverride {
    ConfigOverride {
        key: format!("features.{feature}"),
        value: enabled.to_string(),
    }
}

fn option_takes_one_value(value: &str) -> bool {
    matches!(
        value,
        "-i" | "--image"
            | "-m"
            | "--model"
            | "--local-provider"
            | "-s"
            | "--sandbox"
            | "-C"
            | "--cd"
            | "--add-dir"
            | "-a"
            | "--ask-for-approval"
    )
}

fn is_noninteractive_subcommand(value: &str) -> bool {
    matches!(
        value,
        "exec"
            | "e"
            | "review"
            | "login"
            | "logout"
            | "mcp"
            | "plugin"
            | "mcp-server"
            | "app-server"
            | "remote-control"
            | "app"
            | "completion"
            | "update"
            | "doctor"
            | "sandbox"
            | "debug"
            | "apply"
            | "a"
            | "archive"
            | "delete"
            | "unarchive"
            | "cloud"
            | "exec-server"
            | "features"
            | "help"
    )
}

pub(crate) fn control_socket_path(launch_home: &Path) -> PathBuf {
    launch_home
        .join(APP_SERVER_SOCKET_DIR)
        .join(APP_SERVER_SOCKET_NAME)
}

fn remote_endpoint(socket_path: &Path) -> std::ffi::OsString {
    let mut endpoint = std::ffi::OsString::from("unix://");
    endpoint.push(socket_path);
    endpoint
}

pub(crate) fn managed_tui_connection_args(
    socket_path: &Path,
    cwd: &Path,
) -> [std::ffi::OsString; 4] {
    [
        "--remote".into(),
        remote_endpoint(socket_path),
        "--cd".into(),
        cwd.into(),
    ]
}

pub(crate) struct ManagedAppServer {
    process: ManagedProcess,
    monitor: SessionMonitor,
    log_path: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShutdownSignal {
    Interrupt,
    Hangup,
    Terminate,
}

impl ShutdownSignal {
    #[cfg(unix)]
    fn number(self) -> libc::c_int {
        match self {
            Self::Interrupt => libc::SIGINT,
            Self::Hangup => libc::SIGHUP,
            Self::Terminate => libc::SIGTERM,
        }
    }

    pub(crate) fn exit_code(self) -> i32 {
        match self {
            Self::Interrupt => 130,
            Self::Hangup => 129,
            Self::Terminate => 143,
        }
    }
}

pub(crate) struct ManagedShutdown {
    #[cfg(unix)]
    receiver: mpsc::Receiver<ShutdownSignal>,
    #[cfg(unix)]
    stop_sender: Option<tokio::sync::oneshot::Sender<()>>,
    #[cfg(unix)]
    listener: Option<JoinHandle<()>>,
    #[cfg(unix)]
    terminal_state: Option<TerminalState>,
}

impl ManagedShutdown {
    pub(crate) fn install() -> Result<Self> {
        #[cfg(unix)]
        {
            let (signal_sender, receiver) = mpsc::channel();
            let (stop_sender, stop_receiver) = tokio::sync::oneshot::channel();
            let (ready_sender, ready_receiver) = mpsc::sync_channel(1);
            let listener = std::thread::spawn(move || {
                run_signal_listener(signal_sender, stop_receiver, ready_sender);
            });
            let ready = ready_receiver
                .recv()
                .map_err(|_| eyre!("Managed shutdown signal listener stopped during startup"))?;
            if let Err(err) = ready {
                listener.join().ok();
                return Err(eyre!(err));
            }

            Ok(Self {
                receiver,
                stop_sender: Some(stop_sender),
                listener: Some(listener),
                terminal_state: TerminalState::capture(),
            })
        }

        #[cfg(not(unix))]
        {
            Ok(Self {})
        }
    }

    pub(crate) fn next_signal(&self) -> Option<ShutdownSignal> {
        #[cfg(unix)]
        {
            self.receiver.try_recv().ok()
        }

        #[cfg(not(unix))]
        {
            None
        }
    }

    pub(crate) fn stop_tui(
        &self,
        child: &mut Child,
        signal: ShutdownSignal,
    ) -> std::io::Result<std::process::ExitStatus> {
        #[cfg(unix)]
        let result = self.stop_tui_unix(child, signal);
        #[cfg(not(unix))]
        let result = child.kill().and_then(|()| child.wait());

        self.restore_terminal();
        result
    }

    pub(crate) fn restore_terminal(&self) {
        #[cfg(unix)]
        if let Some(terminal_state) = &self.terminal_state {
            terminal_state.restore();
        }
    }

    pub(crate) fn finish(mut self) {
        self.stop_listener();
    }

    #[cfg(unix)]
    fn stop_tui_unix(
        &self,
        child: &mut Child,
        signal: ShutdownSignal,
    ) -> std::io::Result<std::process::ExitStatus> {
        if let Some(status) = wait_for_child_exit(child, TUI_SIGNAL_GRACE_PERIOD)? {
            return Ok(status);
        }

        signal_process(child.id(), signal.number()).ok();
        if let Some(status) = wait_for_child_exit(child, TUI_STOP_TIMEOUT)? {
            return Ok(status);
        }

        if signal != ShutdownSignal::Terminate {
            signal_process(child.id(), libc::SIGTERM).ok();
            if let Some(status) = wait_for_child_exit(child, TUI_STOP_TIMEOUT)? {
                return Ok(status);
            }
        }

        child.kill().ok();
        child.wait()
    }

    fn stop_listener(&mut self) {
        #[cfg(unix)]
        {
            if let Some(stop_sender) = self.stop_sender.take() {
                stop_sender.send(()).ok();
            }
            if let Some(listener) = self.listener.take() {
                listener.join().ok();
            }
        }
    }
}

impl Drop for ManagedShutdown {
    fn drop(&mut self) {
        self.stop_listener();
    }
}

#[cfg(unix)]
struct TerminalState(std::ffi::OsString);

#[cfg(unix)]
impl TerminalState {
    fn capture() -> Option<Self> {
        let output = Command::new("stty")
            .arg("-g")
            .stdin(Stdio::inherit())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }

        let state = String::from_utf8(output.stdout).ok()?;
        let state = state.trim();
        (!state.is_empty()).then(|| Self(state.into()))
    }

    fn restore(&self) {
        Command::new("stty")
            .arg(&self.0)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .ok();
    }
}

#[cfg(unix)]
fn run_signal_listener(
    signal_sender: mpsc::Sender<ShutdownSignal>,
    mut stop_receiver: tokio::sync::oneshot::Receiver<()>,
    ready_sender: mpsc::SyncSender<std::result::Result<(), String>>,
) {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(err) => {
            ready_sender.send(Err(err.to_string())).ok();
            return;
        }
    };

    runtime.block_on(async move {
        use tokio::signal::unix::{signal, SignalKind};

        let mut interrupt = match signal(SignalKind::interrupt()) {
            Ok(signal) => signal,
            Err(err) => {
                ready_sender.send(Err(err.to_string())).ok();
                return;
            }
        };
        let mut hangup = match signal(SignalKind::hangup()) {
            Ok(signal) => signal,
            Err(err) => {
                ready_sender.send(Err(err.to_string())).ok();
                return;
            }
        };
        let mut terminate = match signal(SignalKind::terminate()) {
            Ok(signal) => signal,
            Err(err) => {
                ready_sender.send(Err(err.to_string())).ok();
                return;
            }
        };
        ready_sender.send(Ok(())).ok();

        loop {
            let received = tokio::select! {
                _ = interrupt.recv() => ShutdownSignal::Interrupt,
                _ = hangup.recv() => ShutdownSignal::Hangup,
                _ = terminate.recv() => ShutdownSignal::Terminate,
                _ = &mut stop_receiver => break,
            };
            if signal_sender.send(received).is_err() {
                break;
            }
        }
    });
}

impl ManagedAppServer {
    pub(crate) fn start(
        launch_home: &Path,
        strict_config: bool,
        initial_thread_sync: InitialThreadSync,
        marker: SessionMarkerHandle,
        pane_id: Option<String>,
    ) -> Result<Self> {
        let socket_path = control_socket_path(launch_home);
        validate_socket_path(&socket_path)?;
        let log_path = launch_home.join("app-server.log");
        let stdout = app_server_log(&log_path)?;
        let stderr = stdout.try_clone()?;
        let mut command = Command::new("codex");
        command
            .arg("app-server")
            .arg("--listen")
            .arg("unix://")
            .env("CODEX_HOME", launch_home)
            .stdin(Stdio::null())
            .stdout(Stdio::from(stdout))
            .stderr(Stdio::from(stderr));
        if strict_config {
            command.arg("--strict-config");
        }

        let mut process =
            ManagedProcess::spawn(&mut command).wrap_err("Failed to start Codex app server")?;
        if let Err(err) = marker.set_app_server_pid(process.id()) {
            process.stop();
            return Err(err).wrap_err("Failed to record Codex app server process");
        }

        let monitor = match SessionMonitor::start(socket_path, initial_thread_sync, marker, pane_id)
        {
            Ok(monitor) => monitor,
            Err(err) => {
                process.stop();
                return Err(err).wrap_err_with(|| {
                    format!(
                        "Codex app server failed to become ready; log: {}",
                        log_path.display()
                    )
                });
            }
        };

        Ok(Self {
            process,
            monitor,
            log_path,
        })
    }

    pub(crate) fn id(&self) -> u32 {
        self.process.id()
    }

    pub(crate) fn writer_conflicts(&self) -> Result<WriterConflictLog> {
        WriterConflictLog::new(&self.log_path)
    }

    pub(crate) fn stop(mut self) {
        self.monitor.stop();
        self.process.stop();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ThreadWriterConflict(String);

impl ThreadWriterConflict {
    pub(crate) fn thread_id(&self) -> &str {
        &self.0
    }
}

fn parse_latest_writer_conflict(log: &str) -> Option<ThreadWriterConflict> {
    log.lines().rev().find_map(|line| {
        let (_, message) = line.rsplit_once(WRITER_CONFLICT_PREFIX)?;
        let thread_id = message.strip_suffix(WRITER_CONFLICT_SUFFIX)?;
        is_uuid(thread_id).then(|| ThreadWriterConflict(thread_id.to_owned()))
    })
}

pub(crate) struct WriterConflictLog {
    path: PathBuf,
    offset: u64,
    partial_line: Vec<u8>,
}

impl WriterConflictLog {
    pub(crate) fn new(path: &Path) -> Result<Self> {
        let offset = std::fs::metadata(path)?.len();
        Ok(Self {
            path: path.to_path_buf(),
            offset,
            partial_line: Vec::new(),
        })
    }

    pub(crate) fn latest_conflict(&mut self) -> Result<Option<ThreadWriterConflict>> {
        let length = std::fs::metadata(&self.path)?.len();
        if length < self.offset {
            self.offset = 0;
            self.partial_line.clear();
        }
        if length == self.offset {
            return Ok(None);
        }

        let mut file = File::open(&self.path)?;
        file.seek(SeekFrom::Start(self.offset))?;
        let mut appended = Vec::new();
        file.read_to_end(&mut appended)?;
        self.offset += u64::try_from(appended.len())?;
        self.partial_line.extend(appended);

        let Some(complete_len) = self
            .partial_line
            .iter()
            .rposition(|byte| *byte == b'\n')
            .map(|index| index + 1)
        else {
            return Ok(None);
        };
        let complete = self.partial_line.drain(..complete_len).collect::<Vec<_>>();
        // only the last selection can still be waiting in the terminal
        Ok(complete
            .as_slice()
            .rsplit(|byte| *byte == b'\n')
            .find_map(|line| {
                let line = String::from_utf8_lossy(line);
                parse_latest_writer_conflict(line.trim_end_matches('\r'))
            }))
    }
}

fn is_uuid(value: &str) -> bool {
    value.len() == 36
        && value.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

struct ManagedProcess {
    child: Child,
    #[cfg(unix)]
    process_group_id: u32,
}

impl ManagedProcess {
    fn spawn(command: &mut Command) -> std::io::Result<Self> {
        #[cfg(unix)]
        command.process_group(0);

        let child = command.spawn()?;
        #[cfg(unix)]
        let process_group_id = child.id();

        Ok(Self {
            child,
            #[cfg(unix)]
            process_group_id,
        })
    }

    fn id(&self) -> u32 {
        self.child.id()
    }

    #[cfg(unix)]
    fn stop(&mut self) {
        signal_process_group(self.process_group_id, libc::SIGTERM).ok();
        if self.wait_for_group_exit(APP_SERVER_STOP_TIMEOUT) {
            return;
        }

        signal_process_group(self.process_group_id, libc::SIGKILL).ok();
        if self.wait_for_group_exit(APP_SERVER_STOP_TIMEOUT) {
            return;
        }

        self.child.kill().ok();
        self.child.wait().ok();
    }

    #[cfg(not(unix))]
    fn stop(&mut self) {
        self.child.kill().ok();
        self.child.wait().ok();
    }

    #[cfg(unix)]
    fn wait_for_group_exit(&mut self, timeout: Duration) -> bool {
        let deadline = std::time::Instant::now() + timeout;
        while std::time::Instant::now() < deadline {
            match self.child.try_wait() {
                Ok(_) if !process_group_is_running(self.process_group_id) => return true,
                Ok(_) => std::thread::sleep(APP_SERVER_RETRY_INTERVAL),
                Err(_) => return false,
            }
        }

        !process_group_is_running(self.process_group_id)
    }
}

/// Send `signal` to every process in a group
///
/// The system call, not the `kill` program: procps `kill` reads a group's
/// leading `-` as an option, so on Linux it never reached the group
#[cfg(unix)]
fn signal_process_group(process_group_id: u32, signal: libc::c_int) -> std::io::Result<()> {
    // SAFETY: `killpg` only sends a signal
    signal_result(unsafe { libc::killpg(process_group_id as libc::pid_t, signal) })
}

#[cfg(unix)]
fn signal_process(process_id: u32, signal: libc::c_int) -> std::io::Result<()> {
    // SAFETY: `kill` only sends a signal
    signal_result(unsafe { libc::kill(process_id as libc::pid_t, signal) })
}

#[cfg(unix)]
fn signal_result(result: libc::c_int) -> std::io::Result<()> {
    if result == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(unix)]
fn wait_for_child_exit(
    child: &mut Child,
    timeout: Duration,
) -> std::io::Result<Option<std::process::ExitStatus>> {
    let deadline = std::time::Instant::now() + timeout;
    while std::time::Instant::now() < deadline {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }

        std::thread::sleep(APP_SERVER_RETRY_INTERVAL);
    }

    child.try_wait()
}

#[cfg(unix)]
fn process_group_is_running(process_group_id: u32) -> bool {
    // signal 0 only checks that the group exists
    signal_process_group(process_group_id, 0).is_ok()
}

#[cfg(unix)]
fn validate_socket_path(socket_path: &Path) -> Result<()> {
    use std::os::unix::ffi::OsStrExt;

    let path_bytes = socket_path.as_os_str().as_bytes().len();
    if path_bytes > MAX_UNIX_SOCKET_PATH_BYTES {
        return Err(eyre!(
            "Codex app-server socket path is {path_bytes} bytes; maximum is {MAX_UNIX_SOCKET_PATH_BYTES}: {}",
            socket_path.display()
        ));
    }
    Ok(())
}

#[cfg(not(unix))]
fn validate_socket_path(_socket_path: &Path) -> Result<()> {
    Ok(())
}

fn app_server_log(path: &Path) -> Result<File> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .wrap_err_with(|| format!("Failed to open app-server log at {}", path.display()))
}

struct SessionMonitor {
    stop: Arc<AtomicBool>,
    handle: JoinHandle<()>,
}

impl SessionMonitor {
    fn start(
        socket_path: PathBuf,
        initial_thread_sync: InitialThreadSync,
        marker: SessionMarkerHandle,
        pane_id: Option<String>,
    ) -> Result<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = stop.clone();
        let (ready_tx, ready_rx) = mpsc::sync_channel(1);
        let handle = std::thread::spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(err) => {
                    ready_tx.send(Err(err.to_string())).ok();
                    return;
                }
            };
            runtime.block_on(run_monitor(
                &socket_path,
                initial_thread_sync,
                marker,
                pane_id.as_deref(),
                &thread_stop,
                ready_tx,
            ));
        });

        match ready_rx.recv_timeout(APP_SERVER_START_TIMEOUT) {
            Ok(Ok(())) => Ok(Self { stop, handle }),
            Ok(Err(err)) => {
                stop.store(true, Ordering::Relaxed);
                handle.join().ok();
                Err(eyre!(err))
            }
            Err(err) => {
                stop.store(true, Ordering::Relaxed);
                handle.join().ok();
                Err(eyre!("Timed out waiting for Codex app server: {err}"))
            }
        }
    }

    fn stop(self) {
        self.stop.store(true, Ordering::Relaxed);
        self.handle.join().ok();
    }
}

async fn run_monitor(
    socket_path: &Path,
    initial_thread_sync: InitialThreadSync,
    marker: SessionMarkerHandle,
    pane_id: Option<&str>,
    stop: &AtomicBool,
    ready: mpsc::SyncSender<std::result::Result<(), String>>,
) {
    let mut socket = match connect_initialized_with_retry(socket_path, stop).await {
        Ok(socket) => socket,
        Err(err) => {
            ready.send(Err(err.to_string())).ok();
            return;
        }
    };
    ready.send(Ok(())).ok();

    let mut state = ThreadMonitorState::from(initial_thread_sync);
    let mut loaded_thread = Box::pin(wait_for_persisted_thread(socket_path, stop));
    while !stop.load(Ordering::Relaxed) {
        let input = tokio::select! {
            thread = &mut loaded_thread, if state.is_resolving() => {
                MonitorInput::LoadedThread(thread)
            }
            _ = tokio::time::sleep(Duration::from_millis(100)) => MonitorInput::CheckStop,
            message = socket.next() => MonitorInput::Message(message),
        };
        let message = match input {
            MonitorInput::LoadedThread(Some(thread)) => {
                state = track_thread(&marker, pane_id, thread);
                continue;
            }
            MonitorInput::LoadedThread(None) => return,
            MonitorInput::CheckStop => continue,
            MonitorInput::Message(Some(Ok(message))) => message,
            MonitorInput::Message(Some(Err(_)) | None) => return,
        };
        if let Message::Ping(payload) = message {
            socket.send(Message::Pong(payload)).await.ok();
            continue;
        }
        let Some(event) = session_event(message) else {
            continue;
        };

        match event {
            SessionEvent::ThreadStarted(thread) if thread.is_top_level() => {
                if thread.path.is_none() {
                    if matches!(state, ThreadMonitorState::AwaitingEvents) {
                        loaded_thread = Box::pin(wait_for_persisted_thread(socket_path, stop));
                        state = ThreadMonitorState::ResolvingLoadedThread;
                    }
                    continue;
                }

                let session_thread = if thread.name.is_none() {
                    let thread_id = thread.id.clone();
                    SessionThread::from(
                        read_thread_async(socket_path, &thread_id)
                            .await
                            .unwrap_or(thread),
                    )
                } else {
                    SessionThread::from(thread)
                };
                if state.tracked_thread_id() == Some(session_thread.id.as_str()) {
                    continue;
                }

                state = track_thread(&marker, pane_id, session_thread);
            }
            SessionEvent::ThreadNameUpdated { thread_id, name }
                if state.tracked_thread_id() == Some(thread_id.as_str()) =>
            {
                marker.update_current_thread_name(name.clone()).ok();
                sync_pane_name(pane_id, name.as_deref());
            }
            SessionEvent::ThreadNameUpdated { thread_id, name } => {
                let Ok(thread) = read_thread_async(socket_path, &thread_id).await else {
                    continue;
                };
                if !thread.is_top_level() || thread.path.is_none() {
                    continue;
                }

                let mut session_thread = SessionThread::from(thread);
                session_thread.name = name.clone();
                state = track_thread(&marker, pane_id, session_thread);
            }
            _ => {}
        }
    }
}

enum MonitorInput {
    LoadedThread(Option<SessionThread>),
    CheckStop,
    Message(Option<std::result::Result<Message, tokio_tungstenite::tungstenite::Error>>),
}

enum ThreadMonitorState {
    AwaitingEvents,
    ResolvingLoadedThread,
    Tracking(String),
}

impl ThreadMonitorState {
    fn is_resolving(&self) -> bool {
        matches!(self, Self::ResolvingLoadedThread)
    }

    fn tracked_thread_id(&self) -> Option<&str> {
        match self {
            Self::Tracking(thread_id) => Some(thread_id),
            Self::AwaitingEvents | Self::ResolvingLoadedThread => None,
        }
    }
}

impl From<InitialThreadSync> for ThreadMonitorState {
    fn from(initial_thread_sync: InitialThreadSync) -> Self {
        match initial_thread_sync {
            InitialThreadSync::EventsOnly => Self::AwaitingEvents,
            InitialThreadSync::ResolveLoadedThread => Self::ResolvingLoadedThread,
        }
    }
}

fn track_thread(
    marker: &SessionMarkerHandle,
    pane_id: Option<&str>,
    thread: SessionThread,
) -> ThreadMonitorState {
    let thread_id = thread.id.clone();
    let pane_name = thread.name.clone();
    marker.set_current_thread(Some(thread)).ok();
    sync_pane_name(pane_id, pane_name.as_deref());

    ThreadMonitorState::Tracking(thread_id)
}

async fn wait_for_persisted_thread(socket_path: &Path, stop: &AtomicBool) -> Option<SessionThread> {
    let mut retry_interval = APP_SERVER_RETRY_INTERVAL;
    loop {
        if stop.load(Ordering::Relaxed) {
            return None;
        }
        let thread = current_loaded_thread_async(socket_path)
            .await
            .ok()
            .flatten();
        if thread
            .as_ref()
            .is_some_and(|thread| thread.rollout_path.is_some())
        {
            return thread;
        }
        tokio::time::sleep(retry_interval).await;
        retry_interval = retry_interval
            .saturating_mul(2)
            .min(PERSISTED_THREAD_MAX_RETRY_INTERVAL);
    }
}

fn sync_pane_name(pane_id: Option<&str>, name: Option<&str>) {
    let Some(pane_id) = pane_id else {
        return;
    };
    let mut command = Command::new("tmux");
    command.args(["set", "-p"]);
    match name.filter(|name| !name.trim().is_empty()) {
        Some(name) => {
            command.args(["-t", pane_id, "@pane_name", name]);
        }
        None => {
            command.args(["-u", "-t", pane_id, "@pane_name"]);
        }
    }
    command
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok();
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppServerThread {
    id: String,
    path: Option<PathBuf>,
    parent_thread_id: Option<String>,
    agent_role: Option<String>,
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ThreadLoadedListResponse {
    data: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct ThreadReadResponse {
    thread: AppServerThread,
}

impl AppServerThread {
    fn is_top_level(&self) -> bool {
        self.parent_thread_id.is_none() && self.agent_role.is_none()
    }
}

impl From<AppServerThread> for SessionThread {
    fn from(thread: AppServerThread) -> Self {
        Self {
            id: thread.id,
            rollout_path: thread.path,
            name: thread.name,
        }
    }
}

enum SessionEvent {
    ThreadStarted(AppServerThread),
    ThreadNameUpdated {
        thread_id: String,
        name: Option<String>,
    },
}

fn session_event(message: Message) -> Option<SessionEvent> {
    let Message::Text(text) = message else {
        return None;
    };
    let message = serde_json::from_str::<RpcMessage>(&text).ok()?;
    match message.method.as_deref()? {
        "thread/started" => {
            #[derive(Deserialize)]
            struct Params {
                thread: AppServerThread,
            }
            let params = serde_json::from_value::<Params>(message.params?).ok()?;
            Some(SessionEvent::ThreadStarted(params.thread))
        }
        "thread/name/updated" => {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Params {
                thread_id: String,
                thread_name: Option<String>,
            }
            let params = serde_json::from_value::<Params>(message.params?).ok()?;
            Some(SessionEvent::ThreadNameUpdated {
                thread_id: params.thread_id,
                name: params.thread_name,
            })
        }
        _ => None,
    }
}

type AppServerSocket = WebSocketStream<UnixStream>;

async fn connect_initialized_with_retry(
    socket_path: &Path,
    stop: &AtomicBool,
) -> Result<AppServerSocket> {
    let deadline = tokio::time::Instant::now() + APP_SERVER_START_TIMEOUT;
    loop {
        let attempt = tokio::time::timeout(
            APP_SERVER_CONNECT_ATTEMPT_TIMEOUT,
            connect_initialized(socket_path),
        )
        .await
        .unwrap_or_else(|_| Err(eyre!("Timed out connecting to Codex app server")));
        match attempt {
            Ok(socket) => return Ok(socket),
            Err(err) if tokio::time::Instant::now() < deadline && !stop.load(Ordering::Relaxed) => {
                let _ = err;
                tokio::time::sleep(APP_SERVER_RETRY_INTERVAL).await;
            }
            Err(err) => return Err(err),
        }
    }
}

async fn connect_initialized(socket_path: &Path) -> Result<AppServerSocket> {
    let stream = UnixStream::connect(socket_path)
        .await
        .wrap_err_with(|| format!("Failed to connect to {}", socket_path.display()))?;
    let (mut socket, _) = client_async("ws://localhost", stream)
        .await
        .wrap_err("Failed to upgrade Codex app-server connection")?;
    send_json(
        &mut socket,
        json!({
            "method": "initialize",
            "id": 1,
            "params": {
                "clientInfo": {
                    "name": CLIENT_NAME,
                    "title": "Dotfiles tmux integration",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        }),
    )
    .await?;
    read_response(&mut socket, 1).await?;
    send_json(&mut socket, json!({ "method": "initialized" })).await?;
    Ok(socket)
}

pub(crate) fn set_thread_name(socket_path: &Path, thread_id: &str, name: &str) -> Result<()> {
    crate::runtime::block_on(set_thread_name_async(socket_path, thread_id, name))?
}

pub(crate) fn current_loaded_thread(socket_path: &Path) -> Result<Option<SessionThread>> {
    crate::runtime::block_on(current_loaded_thread_async(socket_path))?
}

async fn current_loaded_thread_async(socket_path: &Path) -> Result<Option<SessionThread>> {
    let future = async {
        let mut socket = connect_initialized(socket_path).await?;
        send_json(
            &mut socket,
            json!({
                "method": "thread/loaded/list",
                "id": 2,
                "params": {}
            }),
        )
        .await?;
        let response = serde_json::from_value::<ThreadLoadedListResponse>(
            read_response(&mut socket, 2).await?,
        )
        .wrap_err("Codex app server returned an invalid loaded thread list")?;

        let mut top_level_threads = Vec::new();
        for (request_id, thread_id) in (3..).zip(response.data) {
            let thread = read_thread(&mut socket, &thread_id, request_id).await?;
            if thread.is_top_level() {
                top_level_threads.push(thread);
            }
        }

        if top_level_threads.is_empty() {
            return Ok(None);
        }

        let (mut persisted_threads, mut transient_threads): (Vec<_>, Vec<_>) = top_level_threads
            .into_iter()
            .partition(|thread| thread.path.is_some());
        if persisted_threads.len() > 1 {
            return Err(eyre!(
                "Codex app server reported {} persisted top-level threads; cannot identify the active session",
                persisted_threads.len()
            ));
        }
        let thread = match persisted_threads.pop() {
            Some(thread) => thread,
            None if transient_threads.len() == 1 => transient_threads
                .pop()
                .expect("one transient thread exists"),
            None => {
                return Err(eyre!(
                    "Codex app server reported {} transient top-level threads; cannot identify the active session",
                    transient_threads.len()
                ));
            }
        };

        Ok(Some(SessionThread::from(thread)))
    };
    tokio::time::timeout(APP_SERVER_REQUEST_TIMEOUT, future)
        .await
        .map_err(|_| eyre!("Timed out resolving the active Codex session"))?
}

async fn read_thread_async(socket_path: &Path, thread_id: &str) -> Result<AppServerThread> {
    let future = async {
        let mut socket = connect_initialized(socket_path).await?;
        read_thread(&mut socket, thread_id, 2).await
    };

    tokio::time::timeout(APP_SERVER_REQUEST_TIMEOUT, future)
        .await
        .map_err(|_| eyre!("Timed out reading Codex thread metadata"))?
}

async fn read_thread(
    socket: &mut AppServerSocket,
    thread_id: &str,
    request_id: i64,
) -> Result<AppServerThread> {
    send_json(
        socket,
        json!({
            "method": "thread/read",
            "id": request_id,
            "params": {
                "threadId": thread_id,
                "includeTurns": false
            }
        }),
    )
    .await?;
    let response =
        serde_json::from_value::<ThreadReadResponse>(read_response(socket, request_id).await?)
            .wrap_err("Codex app server returned invalid thread metadata")?;

    Ok(response.thread)
}

async fn set_thread_name_async(socket_path: &Path, thread_id: &str, name: &str) -> Result<()> {
    let future = async {
        let mut socket = connect_initialized(socket_path).await?;
        send_json(
            &mut socket,
            json!({
                "method": "thread/name/set",
                "id": 2,
                "params": { "threadId": thread_id, "name": name }
            }),
        )
        .await?;
        read_response(&mut socket, 2).await
    };
    tokio::time::timeout(APP_SERVER_REQUEST_TIMEOUT, future)
        .await
        .map_err(|_| eyre!("Timed out renaming Codex session"))??;
    Ok(())
}

async fn send_json(socket: &mut AppServerSocket, value: Value) -> Result<()> {
    socket
        .send(Message::Text(serde_json::to_string(&value)?.into()))
        .await
        .wrap_err("Failed to send Codex app-server request")
}

async fn read_response(socket: &mut AppServerSocket, expected_id: i64) -> Result<Value> {
    while let Some(message) = socket.next().await {
        let message = message.wrap_err("Failed to read Codex app-server response")?;
        match message {
            Message::Text(text) => {
                let message = serde_json::from_str::<RpcMessage>(&text)
                    .wrap_err("Codex app server returned invalid JSON")?;
                if message.id.as_ref().and_then(Value::as_i64) != Some(expected_id) {
                    continue;
                }
                if let Some(error) = message.error {
                    return Err(eyre!(
                        "Codex app server error {}: {}",
                        error.code,
                        error.message
                    ));
                }
                return message
                    .result
                    .ok_or_else(|| eyre!("Codex app server response had no result"));
            }
            Message::Ping(payload) => {
                socket.send(Message::Pong(payload)).await?;
            }
            Message::Close(_) => break,
            Message::Binary(_) | Message::Pong(_) | Message::Frame(_) => {}
        }
    }
    Err(eyre!("Codex app server closed the connection"))
}

#[derive(Debug, Deserialize)]
struct RpcMessage {
    #[serde(default)]
    id: Option<Value>,
    #[serde(default)]
    method: Option<String>,
    #[serde(default)]
    params: Option<Value>,
    #[serde(default)]
    result: Option<Value>,
    #[serde(default)]
    error: Option<RpcError>,
}

#[derive(Debug, Deserialize)]
struct RpcError {
    code: i64,
    message: String,
}

#[cfg(test)]
mod tests {
    use super::{
        current_loaded_thread_async, managed_tui_connection_args, parse_latest_writer_conflict,
        plan_app_server_launch, session_event, set_thread_name_async, validate_socket_path,
        writer_conflict_retry_args, AppServerLaunch, InitialThreadSync, SessionControl,
        SessionEvent, SessionMarker, SessionMonitor, ThreadWriterConflict, WriterConflictLog,
    };
    #[cfg(unix)]
    use super::{process_group_is_running, signal_process, ManagedProcess, ManagedShutdown};
    // only the macOS terminal-restore test uses these
    #[cfg(target_os = "macos")]
    use super::{ShutdownSignal, TerminalState};
    use futures_util::{SinkExt, StreamExt};
    use serde_json::{json, Value};
    use std::ffi::OsString;
    use std::fs::OpenOptions;
    use std::io::Write;
    #[cfg(unix)]
    use std::path::{Path, PathBuf};
    #[cfg(unix)]
    use std::process::Stdio;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};
    use tempfile::tempdir;
    use tokio::net::UnixListener;
    use tokio_tungstenite::{accept_async, tungstenite::Message};

    #[test]
    fn latest_writer_conflict_uses_the_last_valid_thread_id() {
        let first = "019fddc8-e0e4-7992-a85d-84d5b50d0068";
        let last = "019fe286-71f0-7513-ba31-fa0433073e6b";
        let log = format!(
            "thread-store conflict: thread {first} already has an active writer\n\
             thread-store conflict: thread not-a-thread already has an active writer\n\
             thread-store conflict: thread {last} already has an active writer\n"
        );

        let conflict = parse_latest_writer_conflict(&log).unwrap();

        assert_eq!(conflict.thread_id(), last);
    }

    #[test]
    fn writer_conflict_log_reads_new_complete_lines_once() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("app-server.log");
        let first = "019fddc8-e0e4-7992-a85d-84d5b50d0068";
        let second = "019fe286-71f0-7513-ba31-fa0433073e6b";
        std::fs::write(&log_path, "app-server started\n").unwrap();
        let mut log = WriterConflictLog::new(&log_path).unwrap();

        let mut file = OpenOptions::new().append(true).open(&log_path).unwrap();
        write!(file, "thread-store conflict: thread {first}").unwrap();
        assert!(log.latest_conflict().unwrap().is_none());

        writeln!(
            file,
            " already has an active writer\nthread-store conflict: thread {second} already has an active writer"
        )
        .unwrap();
        assert_eq!(log.latest_conflict().unwrap().unwrap().thread_id(), second);
        assert!(log.latest_conflict().unwrap().is_none());
        assert!(log.latest_conflict().unwrap().is_none());
    }

    #[cfg(unix)]
    #[test]
    fn managed_process_stops_its_child_process_group() {
        let mut command = std::process::Command::new("sh");
        command.args(["-c", "sleep 30 & wait"]);
        let mut process = ManagedProcess::spawn(&mut command).unwrap();
        let process_group_id = process.process_group_id;

        assert!(process_group_is_running(process_group_id));

        process.stop();

        assert!(!process_group_is_running(process_group_id));
    }

    #[cfg(unix)]
    #[test]
    fn managed_shutdown_survives_repeated_interrupts_during_cleanup() {
        const HELPER_TEST: &str =
            "cmd::codex::app_server::tests::managed_shutdown_subprocess_helper";

        let dir = tempdir().unwrap();
        let mut helper = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", HELPER_TEST, "--nocapture"])
            .env("CMD_MANAGED_SHUTDOWN_TEST_DIR", dir.path())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        wait_for_test_phase(dir.path(), "protected", deadline);

        signal_process(helper.id(), libc::SIGINT).unwrap();
        wait_for_test_phase(dir.path(), "cleanup", deadline);
        for _ in 0..3 {
            signal_process(helper.id(), libc::SIGINT).unwrap();
        }

        let status = wait_for_test_child(&mut helper, deadline).unwrap_or_else(|| {
            helper.kill().ok();
            helper.wait().ok();
            panic!("managed shutdown helper did not exit");
        });
        let pids = std::fs::read_to_string(dir.path().join("pids")).unwrap();
        let mut pids = pids
            .split_whitespace()
            .map(|pid| pid.parse::<u32>().unwrap());
        let server_process_group = pids.next().unwrap();
        let tui_pid = pids.next().unwrap();

        assert!(status.success(), "managed shutdown helper failed: {status}");
        assert!(!process_group_is_running(server_process_group));
        assert!(!process_is_running(tui_pid));
    }

    #[cfg(unix)]
    #[test]
    fn managed_shutdown_subprocess_helper() {
        let Some(dir) = std::env::var_os("CMD_MANAGED_SHUTDOWN_TEST_DIR").map(PathBuf::from) else {
            return;
        };
        let shutdown = ManagedShutdown::install().unwrap();
        std::fs::write(dir.join("phase"), "protected").unwrap();

        // model a signal that arrives while the managed server is still starting
        std::thread::sleep(Duration::from_millis(300));
        let mut tui = std::process::Command::new("sh")
            .args([
                "-c",
                "trap 'exit 42' INT; trap 'exit 43' HUP; trap 'exit 44' TERM; while :; do :; done",
            ])
            .spawn()
            .unwrap();
        let mut server_command = std::process::Command::new("sh");
        server_command.args(["-c", "trap '' TERM INT HUP; exec sleep 30"]);
        let mut server = ManagedProcess::spawn(&mut server_command).unwrap();
        std::fs::write(
            dir.join("pids"),
            format!("{} {}", server.process_group_id, tui.id()),
        )
        .unwrap();

        let signal = wait_for_test_signal(&shutdown).unwrap_or_else(|| {
            tui.kill().ok();
            tui.wait().ok();
            server.stop();
            panic!("managed shutdown helper did not receive a signal");
        });
        let tui_status = shutdown.stop_tui(&mut tui, signal).unwrap();
        assert_eq!(tui_status.code(), Some(42));
        std::fs::write(dir.join("phase"), "cleanup").unwrap();

        server.stop();

        assert!(!process_group_is_running(server.process_group_id));
        std::fs::write(dir.join("phase"), "done").unwrap();
        shutdown.finish();
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn managed_shutdown_restores_terminal_after_forced_tui_stop() {
        const HELPER_TEST: &str =
            "cmd::codex::app_server::tests::managed_terminal_subprocess_helper";

        let dir = tempdir().unwrap();
        let status = std::process::Command::new("script")
            .args(["-q", "/dev/null"])
            .arg(std::env::current_exe().unwrap())
            .args(["--exact", HELPER_TEST, "--nocapture"])
            .env("CMD_MANAGED_TERMINAL_TEST_DIR", dir.path())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap();

        assert!(status.success(), "terminal restore helper failed: {status}");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn managed_terminal_subprocess_helper() {
        let Some(dir) = std::env::var_os("CMD_MANAGED_TERMINAL_TEST_DIR").map(PathBuf::from) else {
            return;
        };
        let shutdown = ManagedShutdown::install().unwrap();
        let initial_state = TerminalState::capture().unwrap().0;
        let ready_path = dir.join("terminal-ready");
        let mut tui = std::process::Command::new("sh")
            .args([
                "-c",
                "stty -echo; echo ready > \"$1\"; trap '' TERM; while :; do :; done",
                "sh",
            ])
            .arg(&ready_path)
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !ready_path.exists() {
            assert!(
                Instant::now() < deadline,
                "fake TUI did not change terminal mode"
            );
            std::thread::sleep(Duration::from_millis(10));
        }

        shutdown
            .stop_tui(&mut tui, ShutdownSignal::Terminate)
            .unwrap();

        assert_eq!(TerminalState::capture().unwrap().0, initial_state);
        shutdown.finish();
    }

    #[cfg(unix)]
    fn wait_for_test_phase(path: &Path, expected: &str, deadline: Instant) {
        while Instant::now() < deadline {
            let phase = std::fs::read_to_string(path.join("phase")).unwrap_or_default();
            if phase == expected {
                return;
            }

            std::thread::sleep(Duration::from_millis(10));
        }

        panic!("managed shutdown helper did not reach {expected}");
    }

    #[cfg(unix)]
    fn wait_for_test_child(
        child: &mut std::process::Child,
        deadline: Instant,
    ) -> Option<std::process::ExitStatus> {
        while Instant::now() < deadline {
            if let Some(status) = child.try_wait().unwrap() {
                return Some(status);
            }

            std::thread::sleep(Duration::from_millis(10));
        }

        None
    }

    #[cfg(unix)]
    fn wait_for_test_signal(shutdown: &ManagedShutdown) -> Option<super::ShutdownSignal> {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if let Some(signal) = shutdown.next_signal() {
                return Some(signal);
            }

            std::thread::sleep(Duration::from_millis(10));
        }

        None
    }

    #[cfg(unix)]
    fn process_is_running(process_id: u32) -> bool {
        std::process::Command::new("kill")
            .args(["-0", &process_id.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }

    #[test]
    fn writer_conflict_retry_targets_picker_selection_directly() {
        let args = ["resume", "--all"].map(OsString::from);
        let conflict = ThreadWriterConflict("019fe286-71f0-7513-ba31-fa0433073e6b".into());

        let retry = writer_conflict_retry_args(&args, &conflict);

        assert_eq!(
            retry,
            ["resume", "019fe286-71f0-7513-ba31-fa0433073e6b", "--all"].map(OsString::from)
        );
    }

    #[test]
    fn writer_conflict_retry_replaces_last_and_preserves_prompt() {
        let args = ["resume", "--last", "continue here"].map(OsString::from);
        let conflict = ThreadWriterConflict("019fe286-71f0-7513-ba31-fa0433073e6b".into());

        let retry = writer_conflict_retry_args(&args, &conflict);

        assert_eq!(
            retry,
            [
                "resume",
                "019fe286-71f0-7513-ba31-fa0433073e6b",
                "continue here"
            ]
            .map(OsString::from)
        );
    }

    #[test]
    fn writer_conflict_retry_replaces_named_session() {
        let args = ["resume", "session name", "continue here"].map(OsString::from);
        let conflict = ThreadWriterConflict("019fe286-71f0-7513-ba31-fa0433073e6b".into());

        let retry = writer_conflict_retry_args(&args, &conflict);

        assert_eq!(
            retry,
            [
                "resume",
                "019fe286-71f0-7513-ba31-fa0433073e6b",
                "continue here"
            ]
            .map(OsString::from)
        );
    }

    #[test]
    fn launch_plan_extracts_replayable_config() {
        let args = [
            "-c",
            "model=\"gpt-5\"",
            "--enable",
            "web_search",
            "resume",
            "--last",
        ]
        .map(OsString::from);

        let AppServerLaunch::Managed {
            tui_args,
            config_overrides,
            strict_config,
            initial_thread_sync,
        } = plan_app_server_launch(&args)
        else {
            panic!("expected managed launch");
        };

        assert_eq!(tui_args, ["resume", "--last"].map(OsString::from));
        assert_eq!(config_overrides[0].key, "model");
        assert_eq!(config_overrides[0].value, "\"gpt-5\"");
        assert_eq!(config_overrides[1].key, "features.web_search");
        assert_eq!(config_overrides[1].value, "true");
        assert!(!strict_config);
        assert_eq!(initial_thread_sync, InitialThreadSync::ResolveLoadedThread);
    }

    #[test]
    fn launch_plan_preserves_external_remote() {
        let args = ["--remote", "unix:///tmp/codex.sock"].map(OsString::from);
        assert_eq!(plan_app_server_launch(&args), AppServerLaunch::External);
    }

    #[test]
    fn launch_plan_keeps_nonreplayable_profile_launch_embedded() {
        let args = ["--profile", "work"].map(OsString::from);
        assert_eq!(plan_app_server_launch(&args), AppServerLaunch::Embedded);
    }

    #[test]
    fn launch_plan_extracts_config_after_prompt() {
        let args = ["start here", "-c", "model=\"gpt-5\""].map(OsString::from);
        let AppServerLaunch::Managed {
            tui_args,
            config_overrides,
            initial_thread_sync,
            ..
        } = plan_app_server_launch(&args)
        else {
            panic!("expected managed launch");
        };

        assert_eq!(tui_args, ["start here"].map(OsString::from));
        assert_eq!(config_overrides[0].key, "model");
        assert_eq!(initial_thread_sync, InitialThreadSync::EventsOnly);
    }

    #[test]
    fn launch_plan_materializes_search_flag() {
        let args = ["--search", "resume", "--last"].map(OsString::from);
        let AppServerLaunch::Managed {
            tui_args,
            config_overrides,
            ..
        } = plan_app_server_launch(&args)
        else {
            panic!("expected managed launch");
        };

        assert_eq!(tui_args, ["resume", "--last"].map(OsString::from));
        assert_eq!(config_overrides[0].key, "web_search");
        assert_eq!(config_overrides[0].value, "\"live\"");
    }

    #[test]
    fn unix_socket_path_limit_is_checked_before_launch() {
        let long_path = std::path::PathBuf::from("/").join("x".repeat(104));
        assert!(validate_socket_path(&long_path).is_err());
    }

    #[test]
    fn managed_tui_connection_includes_socket_and_launch_cwd() {
        assert_eq!(
            managed_tui_connection_args(
                std::path::Path::new("/tmp/codex.sock"),
                std::path::Path::new("/tmp/project"),
            ),
            ["--remote", "unix:///tmp/codex.sock", "--cd", "/tmp/project",].map(OsString::from)
        );
    }

    #[test]
    fn thread_started_filters_subagents() {
        let message = Message::Text(
            json!({
                "method": "thread/started",
                "params": { "thread": {
                    "id": "thread-1",
                    "sessionId": "session-1",
                    "path": "/tmp/rollout.jsonl",
                    "source": "cli",
                    "parentThreadId": "parent",
                    "agentRole": "worker",
                    "name": null
                }}
            })
            .to_string()
            .into(),
        );

        let Some(SessionEvent::ThreadStarted(thread)) = session_event(message) else {
            panic!("expected thread event");
        };
        assert!(!thread.is_top_level());
    }

    #[test]
    fn thread_started_accepts_top_level_remote_tui_sessions() {
        let message = Message::Text(
            json!({
                "method": "thread/started",
                "params": { "thread": {
                    "id": "thread-1",
                    "sessionId": "session-1",
                    "path": "/tmp/rollout.jsonl",
                    "source": "vscode",
                    "parentThreadId": null,
                    "agentRole": null,
                    "name": null
                }}
            })
            .to_string()
            .into(),
        );

        let Some(SessionEvent::ThreadStarted(thread)) = session_event(message) else {
            panic!("expected thread event");
        };
        assert!(thread.is_top_level());
        assert_eq!(thread.id, "thread-1");
    }

    #[test]
    fn thread_name_updated_parses_optional_name() {
        let message = Message::Text(
            json!({
                "method": "thread/name/updated",
                "params": { "threadId": "thread-1", "threadName": "Live name" }
            })
            .to_string()
            .into(),
        );

        let Some(SessionEvent::ThreadNameUpdated { thread_id, name }) = session_event(message)
        else {
            panic!("expected thread name event");
        };
        assert_eq!(thread_id, "thread-1");
        assert_eq!(name.as_deref(), Some("Live name"));
    }

    #[tokio::test]
    async fn thread_name_set_uses_initialized_websocket_connection() {
        let dir = tempdir().unwrap();
        let socket_path = dir.path().join("control.sock");
        let listener = UnixListener::bind(&socket_path).unwrap();
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut socket = accept_async(stream).await.unwrap();
            let initialize = next_json(&mut socket).await;
            assert_eq!(initialize["method"], "initialize");
            socket
                .send(Message::Text(
                    json!({"id": 1, "result": {}}).to_string().into(),
                ))
                .await
                .unwrap();
            let initialized = next_json(&mut socket).await;
            assert_eq!(initialized, json!({"method": "initialized"}));
            let rename = next_json(&mut socket).await;
            assert_eq!(rename["method"], "thread/name/set");
            assert_eq!(rename["params"]["threadId"], "thread-1");
            assert_eq!(rename["params"]["name"], "Live name");
            socket
                .send(Message::Text(
                    json!({"id": 2, "result": {}}).to_string().into(),
                ))
                .await
                .unwrap();
        });

        set_thread_name_async(&socket_path, "thread-1", "Live name")
            .await
            .unwrap();
        server.await.unwrap();
    }

    #[tokio::test]
    async fn thread_name_set_surfaces_protocol_errors() {
        let dir = tempdir().unwrap();
        let socket_path = dir.path().join("control.sock");
        let listener = UnixListener::bind(&socket_path).unwrap();
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut socket = accept_async(stream).await.unwrap();
            let _ = next_json(&mut socket).await;
            socket
                .send(Message::Text(
                    json!({"id": 1, "result": {}}).to_string().into(),
                ))
                .await
                .unwrap();
            let _ = next_json(&mut socket).await;
            let _ = next_json(&mut socket).await;
            socket
                .send(Message::Text(
                    json!({
                        "id": 2,
                        "error": {"code": -32602, "message": "thread not found"}
                    })
                    .to_string()
                    .into(),
                ))
                .await
                .unwrap();
        });

        let error = set_thread_name_async(&socket_path, "missing", "Live name")
            .await
            .unwrap_err();
        assert!(error.to_string().contains("thread not found"));
        server.await.unwrap();
    }

    #[tokio::test]
    async fn current_loaded_thread_prefers_persisted_root() {
        let dir = tempdir().unwrap();
        let socket_path = dir.path().join("control.sock");
        let listener = UnixListener::bind(&socket_path).unwrap();
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut socket = accept_async(stream).await.unwrap();
            let _ = next_json(&mut socket).await;
            socket
                .send(Message::Text(
                    json!({"id": 1, "result": {}}).to_string().into(),
                ))
                .await
                .unwrap();
            let _ = next_json(&mut socket).await;

            let loaded = next_json(&mut socket).await;
            assert_eq!(loaded["method"], "thread/loaded/list");
            socket
                .send(Message::Text(
                    json!({
                        "id": 2,
                        "result": {"data": ["thread-1", "thread-2", "run-1"]}
                    })
                    .to_string()
                    .into(),
                ))
                .await
                .unwrap();

            for (request_id, thread) in [
                (
                    3,
                    json!({
                        "id": "thread-1",
                        "sessionId": "thread-1",
                        "path": "/tmp/root-rollout.jsonl",
                        "parentThreadId": null,
                        "agentRole": null,
                        "name": "Root thread"
                    }),
                ),
                (
                    4,
                    json!({
                        "id": "thread-2",
                        "sessionId": "thread-1",
                        "path": "/tmp/child-rollout.jsonl",
                        "parentThreadId": "thread-1",
                        "agentRole": "worker",
                        "name": "Child thread"
                    }),
                ),
                (
                    5,
                    json!({
                        "id": "run-1",
                        "sessionId": "thread-1",
                        "path": null,
                        "parentThreadId": null,
                        "agentRole": null,
                        "name": null
                    }),
                ),
            ] {
                let read = next_json(&mut socket).await;
                assert_eq!(read["method"], "thread/read");
                socket
                    .send(Message::Text(
                        json!({"id": request_id, "result": {"thread": thread}})
                            .to_string()
                            .into(),
                    ))
                    .await
                    .unwrap();
            }
        });

        let thread = current_loaded_thread_async(&socket_path)
            .await
            .unwrap()
            .unwrap();

        assert_eq!(thread.id, "thread-1");
        assert_eq!(
            thread.rollout_path.as_deref(),
            Some(std::path::Path::new("/tmp/root-rollout.jsonl"))
        );
        assert_eq!(thread.name.as_deref(), Some("Root thread"));
        server.await.unwrap();
    }

    #[test]
    fn resume_monitor_resolves_stored_name_without_a_notification() {
        let dir = tempdir().unwrap();
        let profile_home = dir.path().join("profiles/a");
        let socket_path = dir.path().join("control.sock");
        let (server_ready_tx, server_ready_rx) = mpsc::sync_channel(1);
        let server_socket_path = socket_path.clone();
        let server = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async move {
                let listener = UnixListener::bind(&server_socket_path).unwrap();
                server_ready_tx.send(()).unwrap();

                let (stream, _) = listener.accept().await.unwrap();
                let mut monitor_socket = accept_async(stream).await.unwrap();
                let _ = next_json(&mut monitor_socket).await;
                monitor_socket
                    .send(Message::Text(
                        json!({"id": 1, "result": {}}).to_string().into(),
                    ))
                    .await
                    .unwrap();
                let _ = next_json(&mut monitor_socket).await;
                let (stream, _) = listener.accept().await.unwrap();
                let mut read_socket = accept_async(stream).await.unwrap();
                let _ = next_json(&mut read_socket).await;
                read_socket
                    .send(Message::Text(
                        json!({"id": 1, "result": {}}).to_string().into(),
                    ))
                    .await
                    .unwrap();
                let _ = next_json(&mut read_socket).await;
                let loaded = next_json(&mut read_socket).await;
                assert_eq!(loaded["method"], "thread/loaded/list");
                read_socket
                    .send(Message::Text(
                        json!({"id": 2, "result": {"data": ["thread-1"]}})
                            .to_string()
                            .into(),
                    ))
                    .await
                    .unwrap();
                let read = next_json(&mut read_socket).await;
                assert_eq!(read["method"], "thread/read");
                assert_eq!(read["params"]["threadId"], "thread-1");
                read_socket
                    .send(Message::Text(
                        json!({
                            "id": 3,
                            "result": {"thread": {
                                "id": "thread-1",
                                "path": "/tmp/rollout.jsonl",
                                "parentThreadId": null,
                                "agentRole": null,
                                "name": "Stored session name"
                            }}
                        })
                        .to_string()
                        .into(),
                    ))
                    .await
                    .unwrap();
                tokio::time::sleep(Duration::from_millis(300)).await;
            });
        });
        server_ready_rx.recv().unwrap();
        let marker = super::super::fs::write_session_marker(
            &profile_home,
            std::process::id(),
            dir.path(),
            None,
            SessionControl::Local {
                socket_path: socket_path.clone(),
            },
        )
        .unwrap();

        let monitor = SessionMonitor::start(
            socket_path,
            InitialThreadSync::ResolveLoadedThread,
            marker.clone(),
            None,
        )
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        let current_thread = loop {
            let saved =
                serde_json::from_slice::<SessionMarker>(&std::fs::read(marker.path()).unwrap())
                    .unwrap();
            if let Some(thread) = saved.current_thread {
                break thread;
            }
            assert!(Instant::now() < deadline, "monitor did not update marker");
            std::thread::sleep(Duration::from_millis(10));
        };

        assert_eq!(current_thread.id, "thread-1");
        assert_eq!(current_thread.name.as_deref(), Some("Stored session name"));
        monitor.stop();
        server.join().unwrap();
    }

    #[test]
    fn monitor_tracks_top_level_thread_and_name_notifications() {
        let dir = tempdir().unwrap();
        let profile_home = dir.path().join("profiles/a");
        let socket_path = dir.path().join("control.sock");
        let (server_ready_tx, server_ready_rx) = mpsc::sync_channel(1);
        // the rename is sent only once the root thread is tracked; sent any earlier, the
        // monitor may pick it before the resolver reply and look the thread up over a
        // connection this fake server never accepts
        let (tracked_tx, tracked_rx) = tokio::sync::oneshot::channel::<()>();
        let server_socket_path = socket_path.clone();
        let server = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async move {
                let listener = UnixListener::bind(&server_socket_path).unwrap();
                server_ready_tx.send(()).unwrap();
                let (stream, _) = listener.accept().await.unwrap();
                let mut socket = accept_async(stream).await.unwrap();
                let _ = next_json(&mut socket).await;
                socket
                    .send(Message::Text(
                        json!({"id": 1, "result": {}}).to_string().into(),
                    ))
                    .await
                    .unwrap();
                let _ = next_json(&mut socket).await;
                socket
                    .send(Message::Text(
                        json!({
                            "method": "thread/started",
                            "params": {"thread": {
                                "id": "run-1",
                                "sessionId": "run-1",
                                "path": null,
                                "source": "cli",
                                "parentThreadId": null,
                                "agentRole": null,
                                "name": null
                            }}
                        })
                        .to_string()
                        .into(),
                    ))
                    .await
                    .unwrap();

                let (stream, _) = listener.accept().await.unwrap();
                let mut early_resolver_socket = accept_async(stream).await.unwrap();
                let _ = next_json(&mut early_resolver_socket).await;
                early_resolver_socket
                    .send(Message::Text(
                        json!({"id": 1, "result": {}}).to_string().into(),
                    ))
                    .await
                    .unwrap();
                let _ = next_json(&mut early_resolver_socket).await;
                let loaded = next_json(&mut early_resolver_socket).await;
                assert_eq!(loaded["method"], "thread/loaded/list");
                early_resolver_socket
                    .send(Message::Text(
                        json!({"id": 2, "result": {"data": ["run-1"]}})
                            .to_string()
                            .into(),
                    ))
                    .await
                    .unwrap();
                let read = next_json(&mut early_resolver_socket).await;
                assert_eq!(read["method"], "thread/read");
                early_resolver_socket
                    .send(Message::Text(
                        json!({
                            "id": 3,
                            "result": {"thread": {
                                "id": "run-1",
                                "sessionId": "run-1",
                                "path": null,
                                "parentThreadId": null,
                                "agentRole": null,
                                "name": null
                            }}
                        })
                        .to_string()
                        .into(),
                    ))
                    .await
                    .unwrap();
                drop(early_resolver_socket);

                let (stream, _) = listener.accept().await.unwrap();
                let mut resolver_socket = accept_async(stream).await.unwrap();
                let _ = next_json(&mut resolver_socket).await;
                resolver_socket
                    .send(Message::Text(
                        json!({"id": 1, "result": {}}).to_string().into(),
                    ))
                    .await
                    .unwrap();
                let _ = next_json(&mut resolver_socket).await;
                let loaded = next_json(&mut resolver_socket).await;
                assert_eq!(loaded["method"], "thread/loaded/list");
                resolver_socket
                    .send(Message::Text(
                        json!({
                            "id": 2,
                            "result": {"data": ["session-1", "run-1"]}
                        })
                        .to_string()
                        .into(),
                    ))
                    .await
                    .unwrap();

                for (request_id, thread) in [
                    (
                        3,
                        json!({
                            "id": "session-1",
                            "sessionId": "session-1",
                            "path": "/tmp/root-rollout.jsonl",
                            "parentThreadId": null,
                            "agentRole": null,
                            "name": "Initial name"
                        }),
                    ),
                    (
                        4,
                        json!({
                            "id": "run-1",
                            "sessionId": "run-1",
                            "path": null,
                            "parentThreadId": null,
                            "agentRole": null,
                            "name": null
                        }),
                    ),
                ] {
                    let read = next_json(&mut resolver_socket).await;
                    assert_eq!(read["method"], "thread/read");
                    resolver_socket
                        .send(Message::Text(
                            json!({"id": request_id, "result": {"thread": thread}})
                                .to_string()
                                .into(),
                        ))
                        .await
                        .unwrap();
                }

                tracked_rx.await.unwrap();
                socket
                    .send(Message::Text(
                        json!({
                            "method": "thread/name/updated",
                            "params": {"threadId": "session-1", "threadName": "test"}
                        })
                        .to_string()
                        .into(),
                    ))
                    .await
                    .unwrap();
                tokio::time::sleep(Duration::from_millis(300)).await;
            });
        });
        server_ready_rx.recv().unwrap();
        let marker = super::super::fs::write_session_marker(
            &profile_home,
            std::process::id(),
            dir.path(),
            None,
            SessionControl::Local {
                socket_path: socket_path.clone(),
            },
        )
        .unwrap();

        let monitor = SessionMonitor::start(
            socket_path,
            InitialThreadSync::EventsOnly,
            marker.clone(),
            None,
        )
        .unwrap();
        // generous because the full suite runs many socket tests at once
        let deadline = Instant::now() + Duration::from_secs(10);
        let saved_thread = |name: &str| loop {
            let saved =
                serde_json::from_slice::<SessionMarker>(&std::fs::read(marker.path()).unwrap())
                    .unwrap();
            if let Some(thread) = saved
                .current_thread
                .filter(|thread| thread.name.as_deref() == Some(name))
            {
                break thread;
            }
            assert!(Instant::now() < deadline, "monitor did not save {name:?}");
            std::thread::sleep(Duration::from_millis(10));
        };

        assert_eq!(saved_thread("Initial name").id, "session-1");
        tracked_tx.send(()).unwrap();
        let current_thread = saved_thread("test");

        assert_eq!(current_thread.id, "session-1");
        assert_eq!(
            current_thread.rollout_path.as_deref(),
            Some(std::path::Path::new("/tmp/root-rollout.jsonl"))
        );
        monitor.stop();
        server.join().unwrap();
    }

    async fn next_json(
        socket: &mut tokio_tungstenite::WebSocketStream<tokio::net::UnixStream>,
    ) -> Value {
        let Message::Text(text) = socket.next().await.unwrap().unwrap() else {
            panic!("expected text websocket message");
        };
        serde_json::from_str(&text).unwrap()
    }
}
