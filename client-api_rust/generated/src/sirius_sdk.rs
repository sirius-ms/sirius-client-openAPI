// THIS FILE IS NOT AUTO GENERATED AND MIGHT NEED TO BE CHANGED WHEN API ENDPOINTS CHANGE
//! Lifecycle management of a local SIRIUS REST service: start, attach, restart and shut down.
//!
//! Every successful call returns a [`SiriusApi`] giving access to all endpoints,
//! e.g. `api.projects_api().get_projects().await` with `sirius_client::Api` in scope.

use core::fmt;
use core::time::Duration;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;

use crate::apis::actuator_api::ActuatorApi;
use crate::apis::configuration::Configuration;
use crate::apis::Api;
use crate::sirius_api::SiriusApi;

/// Attempts (one per second) to find the port file written by a starting SIRIUS.
const PORT_FILE_ATTEMPTS: u32 = 60;
/// Attempts (one per second) to reach the health endpoint after the port is known.
const STARTUP_ATTEMPTS: u32 = 30;
/// Time a process gets to exit after each shutdown request.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(3);

#[derive(Debug)]
pub enum SdkError {
    /// `start` was called while this SDK already owns a process; use `force_start` to override.
    AlreadyStarted(u32),
    /// No executable given, `SIRIUS_EXE` unset and `sirius` not found in PATH.
    SiriusNotFound,
    /// A path given in [`StartOptions`] does not exist.
    InvalidPath { what: &'static str, path: PathBuf },
    /// No `~/.sirius/sirius-*.port` file appeared while waiting for SIRIUS.
    PortFileNotFound,
    /// The SIRIUS process exited before its API became reachable.
    ExitedDuringStartup(Option<i32>),
    /// SIRIUS is running but its API did not report `UP` in time; call `shutdown` to stop it.
    StartupTimeout,
    /// Neither graceful shutdown, SIGTERM nor SIGKILL stopped the process with this PID.
    ShutdownFailed(u32),
    /// There is no known API or process to shut down.
    NoProcess,
    /// No live SIRIUS started by this SDK to reconnect to or restart.
    NotStarted,
    Io(std::io::Error),
}

impl fmt::Display for SdkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SdkError::AlreadyStarted(pid) => write!(
                f,
                "SIRIUS has already been started with PID {pid}; use reconnect(), restart(), \
                 shutdown() then start(), or StartOptions::force_start"
            ),
            SdkError::SiriusNotFound => f.write_str(
                "SIRIUS executable not found; pass StartOptions::sirius_path, set SIRIUS_EXE or add sirius to PATH",
            ),
            SdkError::InvalidPath { what, path } => write!(f, "{what} does not exist: {}", path.display()),
            SdkError::PortFileNotFound => f.write_str(
                "no SIRIUS port file found in ~/.sirius; terminate SIRIUS if needed and specify a port",
            ),
            SdkError::ExitedDuringStartup(Some(code)) => write!(f, "SIRIUS exited during startup with code {code}"),
            SdkError::ExitedDuringStartup(None) => f.write_str("SIRIUS was terminated by a signal during startup"),
            SdkError::StartupTimeout => f.write_str("SIRIUS API did not become reachable; call shutdown() to stop it"),
            SdkError::ShutdownFailed(pid) => write!(f, "unable to stop SIRIUS; terminate PID {pid} manually"),
            SdkError::NoProcess => f.write_str("there is no SIRIUS API or process to shut down"),
            SdkError::NotStarted => f.write_str("no live SIRIUS process was started by this SDK"),
            SdkError::Io(e) => write!(f, "I/O error: {e}"),
        }
    }
}

impl std::error::Error for SdkError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SdkError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for SdkError {
    fn from(e: std::io::Error) -> Self {
        SdkError::Io(e)
    }
}

pub type Result<T, E = SdkError> = core::result::Result<T, E>;

/// Options for [`SiriusSDK::start`]. `Default` starts `sirius` from `SIRIUS_EXE` or PATH on a port chosen by SIRIUS.
#[derive(Debug, Clone, Default)]
pub struct StartOptions {
    /// SIRIUS executable; falls back to `SIRIUS_EXE`, then `sirius` in PATH.
    pub sirius_path: Option<PathBuf>,
    /// Fixed REST port; otherwise read from `~/.sirius/sirius-*.port` once SIRIUS writes it.
    pub port: Option<u16>,
    /// Project space to open on startup (`--output`).
    pub project_space: Option<PathBuf>,
    /// Workspace override (`--workspace`). Not recommended.
    pub workspace: Option<PathBuf>,
    /// `Some(true)` passes `--headless`, `Some(false)` passes `--no-headless`.
    pub headless: Option<bool>,
    /// Start a second instance even though this SDK already owns one. Not recommended.
    pub force_start: bool,
}

/// Starts, attaches to and shuts down a local SIRIUS REST service.
#[derive(Debug, Default)]
pub struct SiriusSDK {
    port: Option<u16>,
    process: Option<Child>,
    process_id: Option<u32>,
    run_command: Option<Vec<OsString>>,
    /// Port passed to the last `start`, reused by `restart`.
    start_port: Option<u16>,
    configuration: Option<Arc<Configuration>>,
}

/// Old name of [`SiriusSDK`], kept so existing code still compiles.
#[deprecated(note = "renamed to SiriusSDK")]
pub type SiriusSdk = SiriusSDK;

impl SiriusSDK {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn port(&self) -> Option<u16> {
        self.port
    }

    pub fn process_id(&self) -> Option<u32> {
        self.process_id
    }

    pub fn configuration(&self) -> Option<&Configuration> {
        self.configuration.as_deref()
    }

    /// Forgets all state. Does not stop a running process.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Forgets the process. Use when it is known to have exited.
    pub fn reset_process(&mut self) {
        self.process = None;
        self.process_id = None;
    }

    /// Connects to a (remote or local) running SIRIUS, e.g. `http://localhost:8080`.
    pub fn connect(&mut self, url: &str) -> SiriusApi {
        let configuration = Arc::new(Configuration {
            base_path: url.trim_end_matches('/').to_owned(),
            ..Configuration::default()
        });
        self.configuration = Some(configuration.clone());
        SiriusApi::new(configuration)
    }

    /// Attaches to a running local SIRIUS if available, otherwise starts a new one.
    pub async fn attach_or_start(&mut self, headless: Option<bool>) -> Result<SiriusApi> {
        match self.attach(None, None).await? {
            Some(api) => Ok(api),
            None => self.start(StartOptions { headless, ..StartOptions::default() }).await,
        }
    }

    /// Attaches to a running local SIRIUS, by `port` or by the port file of `major_version` (e.g. `"6"`),
    /// else the newest port file. `Ok(None)` means no reachable SIRIUS was found.
    pub async fn attach(&mut self, major_version: Option<&str>, port: Option<u16>) -> Result<Option<SiriusApi>> {
        if let Some(configuration) = &self.configuration {
            let api = SiriusApi::new(configuration.clone());
            if is_up(&api).await {
                return Ok(Some(api));
            }
        }
        if let Some(known_port) = self.port {
            let api = self.connect(&localhost(known_port));
            if is_up(&api).await {
                return Ok(Some(api));
            }
        }
        // Not reachable: stop a lingering process we own before looking for another instance.
        if let Some(child) = self.process.as_mut() {
            if child.try_wait()?.is_none() {
                self.shutdown().await?;
            }
        }
        self.reset();

        match port {
            Some(port) => self.port = Some(port),
            None => {
                if !self.find_pid_and_port(major_version)? {
                    return Ok(None);
                }
            }
        }
        let api = self.connect(&localhost(self.port.expect("port set above")));
        if is_up(&api).await {
            return Ok(Some(api));
        }

        // Port files exist but belong to no live API: remove them so a new start is not confused.
        if port.is_none() {
            if let Some((pid_file, port_file)) = pid_and_port_files(major_version) {
                remove_if_exists(&pid_file)?;
                remove_if_exists(&port_file)?;
            }
        }
        self.reset();
        Ok(None)
    }

    /// Starts the SIRIUS REST service and waits until its API reports `UP`.
    pub async fn start(&mut self, options: StartOptions) -> Result<SiriusApi> {
        if let Some(child) = &self.process {
            if !options.force_start {
                return Err(SdkError::AlreadyStarted(child.id()));
            }
        }

        let executable = match options.sirius_path {
            Some(path) => existing_absolute(path, "SIRIUS executable")?,
            None => match std::env::var_os("SIRIUS_EXE") {
                Some(path) => std::path::absolute(PathBuf::from(path))?,
                None => PathBuf::from("sirius"),
            },
        };

        let mut command: Vec<OsString> = vec![executable.into_os_string()];
        if let Some(workspace) = options.workspace {
            let workspace = existing_absolute(workspace, "workspace")?;
            eprintln!("[WARNING] Overwriting workspace location [NOT RECOMMENDED]");
            command.extend(["--workspace".into(), workspace.into_os_string()]);
        }
        if let Some(project_space) = options.project_space {
            let project_space = existing_absolute(project_space, "project space")?;
            command.extend(["--output".into(), project_space.into_os_string()]);
        }
        command.extend(["REST".into(), "-s".into()]);
        if let Some(port) = options.port {
            command.extend(["-p".into(), port.to_string().into()]);
        }
        match options.headless {
            Some(true) => command.push("--headless".into()),
            Some(false) => command.push("--no-headless".into()),
            None => {}
        }

        self.spawn(command)?;
        self.start_port = options.port;
        self.await_startup().await
    }

    /// Shuts down and starts SIRIUS again with the command of the last `start`.
    pub async fn restart(&mut self) -> Result<SiriusApi> {
        let command = match (&self.run_command, &self.process, &self.configuration) {
            (Some(command), Some(_), Some(_)) => command.clone(),
            _ => return Err(SdkError::NotStarted),
        };
        self.shutdown().await?;
        self.spawn(command)?;
        self.await_startup().await
    }

    /// Returns the connection to the SIRIUS started by this SDK if its process is still alive.
    pub fn reconnect(&mut self) -> Result<SiriusApi> {
        let (Some(configuration), Some(child)) = (&self.configuration, self.process.as_mut()) else {
            return Err(SdkError::NotStarted);
        };
        if child.try_wait()?.is_some() {
            return Err(SdkError::NotStarted);
        }
        Ok(SiriusApi::new(configuration.clone()))
    }

    /// Shuts SIRIUS down via the API, falling back to SIGTERM and then SIGKILL.
    pub async fn shutdown(&mut self) -> Result<()> {
        if let Some(configuration) = &self.configuration {
            match SiriusApi::new(configuration.clone()).actuator_api().shutdown().await {
                Ok(()) => {
                    if let Some(child) = self.process.as_mut() {
                        wait_for_exit(child).await?;
                    } else {
                        tokio::time::sleep(SHUTDOWN_GRACE).await;
                    }
                    self.reset_process();
                    return Ok(());
                }
                Err(e) => eprintln!("Graceful SIRIUS shutdown failed: {e}"),
            }
        }

        if let Some(child) = self.process.as_mut() {
            let pid = child.id();
            terminate(pid)?;
            if !wait_for_exit(child).await? {
                child.kill()?;
                if !wait_for_exit(child).await? {
                    return Err(SdkError::ShutdownFailed(pid));
                }
            }
        } else if let Some(pid) = self.process_id {
            terminate(pid)?;
            tokio::time::sleep(SHUTDOWN_GRACE).await;
            if is_alive(pid)? {
                force_kill(pid)?;
                tokio::time::sleep(SHUTDOWN_GRACE).await;
                if is_alive(pid)? {
                    return Err(SdkError::ShutdownFailed(pid));
                }
            }
        } else {
            return Err(SdkError::NoProcess);
        }
        self.reset_process();
        Ok(())
    }

    fn spawn(&mut self, command: Vec<OsString>) -> Result<()> {
        let child = Command::new(&command[0]).args(&command[1..]).spawn().map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => SdkError::SiriusNotFound,
            _ => SdkError::Io(e),
        })?;
        self.process_id = Some(child.id());
        self.process = Some(child);
        self.run_command = Some(command);
        Ok(())
    }

    /// Resolves the port of the freshly spawned process and waits for its API to report `UP`.
    async fn await_startup(&mut self) -> Result<SiriusApi> {
        match self.start_port {
            Some(port) => self.port = Some(port),
            None => {
                if !self.wait_for_pid_and_port().await? {
                    return Err(SdkError::PortFileNotFound);
                }
            }
        }
        let api = self.connect(&localhost(self.port.expect("port set above")));
        for _ in 0..STARTUP_ATTEMPTS {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let child = self.process.as_mut().expect("process spawned before startup");
            if let Some(status) = child.try_wait()? {
                self.reset();
                return Err(SdkError::ExitedDuringStartup(status.code()));
            }
            if is_up(&api).await {
                return Ok(api);
            }
        }
        Err(SdkError::StartupTimeout)
    }

    /// Reads PID and port from the newest matching `~/.sirius/sirius-<version>.{pid,port}` files.
    fn find_pid_and_port(&mut self, major_version: Option<&str>) -> Result<bool> {
        let Some((pid_file, port_file)) = pid_and_port_files(major_version) else {
            return Ok(false);
        };
        self.port = Some(read_number(&port_file)?);
        self.process_id = Some(read_number(&pid_file)?);
        Ok(true)
    }

    async fn wait_for_pid_and_port(&mut self) -> Result<bool> {
        for _ in 0..PORT_FILE_ATTEMPTS {
            tokio::time::sleep(Duration::from_secs(1)).await;
            if self.find_pid_and_port(None)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

fn localhost(port: u16) -> String {
    format!("http://localhost:{port}")
}

async fn is_up(api: &SiriusApi) -> bool {
    matches!(
        api.actuator_api().health().await,
        Ok(health) if health.get("status").and_then(|s| s.as_str()) == Some("UP")
    )
}

fn existing_absolute(path: PathBuf, what: &'static str) -> Result<PathBuf> {
    if !path.exists() {
        return Err(SdkError::InvalidPath { what, path });
    }
    Ok(std::path::absolute(path)?)
}

fn sirius_home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|home| PathBuf::from(home).join(".sirius"))
}

/// Newest `sirius-<major_version>.port` (any version starting with a digit if `None`) and its `.pid` sibling.
fn pid_and_port_files(major_version: Option<&str>) -> Option<(PathBuf, PathBuf)> {
    let mut port_files: Vec<PathBuf> = std::fs::read_dir(sirius_home()?)
        .ok()?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                return false;
            };
            let Some(version) = name.strip_prefix("sirius-").and_then(|n| n.strip_suffix(".port")) else {
                return false;
            };
            match major_version {
                Some(wanted) => version == wanted,
                None => version.starts_with(|c: char| c.is_ascii_digit()),
            }
        })
        .collect();
    port_files.sort();
    let port_file = port_files.pop()?;
    Some((port_file.with_extension("pid"), port_file))
}

fn read_number<T: core::str::FromStr>(path: &Path) -> Result<T> {
    let content = std::fs::read_to_string(path)?;
    content.trim().parse().map_err(|_| {
        SdkError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{} does not contain a number", path.display()),
        ))
    })
}

fn remove_if_exists(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

/// Polls an owned child for up to [`SHUTDOWN_GRACE`]; reaps it if it exited.
async fn wait_for_exit(child: &mut Child) -> Result<bool> {
    let step = Duration::from_millis(100);
    let mut waited = Duration::ZERO;
    while waited < SHUTDOWN_GRACE {
        if child.try_wait()?.is_some() {
            return Ok(true);
        }
        tokio::time::sleep(step).await;
        waited += step;
    }
    Ok(child.try_wait()?.is_some())
}

fn run_quiet(program: &str, args: &[&str]) -> std::io::Result<std::process::Output> {
    Command::new(program).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output()
}

#[cfg(unix)]
fn terminate(pid: u32) -> Result<()> {
    run_quiet("kill", &["-TERM", &pid.to_string()])?;
    Ok(())
}

#[cfg(unix)]
fn force_kill(pid: u32) -> Result<()> {
    run_quiet("kill", &["-KILL", &pid.to_string()])?;
    Ok(())
}

#[cfg(unix)]
fn is_alive(pid: u32) -> Result<bool> {
    Ok(run_quiet("kill", &["-0", &pid.to_string()])?.status.success())
}

#[cfg(windows)]
fn terminate(pid: u32) -> Result<()> {
    run_quiet("taskkill", &["/PID", &pid.to_string()])?;
    Ok(())
}

#[cfg(windows)]
fn force_kill(pid: u32) -> Result<()> {
    run_quiet("taskkill", &["/F", "/PID", &pid.to_string()])?;
    Ok(())
}

#[cfg(windows)]
fn is_alive(pid: u32) -> Result<bool> {
    let output = run_quiet("tasklist", &["/FI", &format!("PID eq {pid}"), "/NH"])?;
    let pid = pid.to_string();
    Ok(String::from_utf8_lossy(&output.stdout).split_whitespace().any(|token| token == pid))
}
