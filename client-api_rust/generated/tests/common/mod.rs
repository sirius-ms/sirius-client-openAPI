// THIS FILE IS NOT AUTO GENERATED
//! Shared setup for the per-API tests, the Rust counterpart of the setUp/tearDown methods of the
//! Python tests in client-api_python/generated/test.
//!
//! The tests attach to a running SIRIUS on `localhost:$SIRIUS_PORT` (default 8080) and log in with
//! `SIRIUS_USER`/`SIRIUS_PW` if SIRIUS is not logged in yet. All tests share that one SIRIUS, so
//! [`connect`] serializes the tests of a test binary; cargo runs the binaries one after another.
#![allow(dead_code)] // every test binary uses a different subset

use std::future::Future;
use std::ops::Deref;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::OnceLock;
use std::task::{Context, Poll};
use std::time::Duration;

use sirius_client::models::{AccountCredentials, Job, JobState};
use sirius_client::{Api, SiriusApi, SiriusSdk};
use tokio::sync::{Mutex, MutexGuard};

/// Upper bound for jobs the tests wait for.
pub const JOB_TIMEOUT: Duration = Duration::from_secs(600);

static SERIAL: Mutex<()> = Mutex::const_new(());

/// A connection to the test SIRIUS. Holding it keeps the other tests of this binary waiting.
pub struct Session {
    pub api: SiriusApi,
    _serial: MutexGuard<'static, ()>,
}

impl Deref for Session {
    type Target = SiriusApi;

    fn deref(&self) -> &SiriusApi {
        &self.api
    }
}

pub fn port() -> u16 {
    std::env::var("SIRIUS_PORT").map_or(8080, |p| p.parse().expect("SIRIUS_PORT must be a port number"))
}

/// Waits for the other tests of this binary, then attaches to SIRIUS and makes sure it is logged in.
pub async fn connect() -> Session {
    let serial = SERIAL.lock().await;
    let api = SiriusSdk::new().connect(&format!("http://localhost:{}", port()));
    let account = api.login_and_account_api();
    if !account.is_logged_in().await.expect("SIRIUS is not reachable") {
        if let (Ok(username), Ok(password)) = (std::env::var("SIRIUS_USER"), std::env::var("SIRIUS_PW")) {
            let mut credentials = AccountCredentials::new();
            credentials.username = Some(Some(username));
            credentials.password = Some(Some(password));
            account.login(true, credentials, Some(false), None).await.expect("login with SIRIUS_USER/SIRIUS_PW");
        }
    }
    Session { api, _serial: serial }
}

/// A file of .updater/clientTests/Data.
pub fn data(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.updater/clientTests/Data").join(file)
}

/// A path in the tests' scratch directory; anything left at that path is removed first.
/// The directory is shared by all runs, so a run reuses (and overwrites) what an earlier one left.
pub fn scratch(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join("sirius-rust-tests");
    std::fs::create_dir_all(&directory).expect("create scratch directory");
    let path = directory.join(name);
    remove(&path);
    path
}

/// Removes a file or directory if it exists.
pub fn remove(path: &Path) {
    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_dir_all(path);
}

pub fn path_str(path: &Path) -> &str {
    path.to_str().expect("test paths are UTF-8")
}

/// A copy of the tomato_small example project, made once per test binary from
/// `$TOMATO_SMALL_SIRIUS` if set, otherwise from .updater/clientTests/Data/tomato_small.sirius.
/// SIRIUS rewrites a project when it opens it, so the tests never open the original.
pub fn tomato() -> &'static Path {
    static COPY: OnceLock<PathBuf> = OnceLock::new();
    COPY.get_or_init(|| {
        let original = std::env::var_os("TOMATO_SMALL_SIRIUS").map_or_else(|| data("tomato_small.sirius"), PathBuf::from);
        let size = std::fs::metadata(&original).map(|m| m.len()).unwrap_or(0);
        assert!(
            size > 4096,
            "{} is missing or only a Git LFS pointer; run `git lfs pull` or download it from the \
             tomato_small_projectspace release of this repository",
            original.display()
        );
        let copy = scratch("tomato_small.sirius");
        std::fs::copy(&original, &copy).expect("copy tomato_small.sirius");
        copy
    })
}

/// Creates (or recreates) the project `project_id` in the scratch directory and returns its location.
pub async fn create_project(api: &SiriusApi, project_id: &str) -> PathBuf {
    let _ = api.projects_api().close_project(project_id, None, None).await;
    let location = scratch(&format!("{project_id}.sirius"));
    let info = api
        .projects_api()
        .create_project(project_id, Some(path_str(&location)), None)
        .await
        .expect("create project");
    assert_eq!(info.project_id.as_deref(), Some(project_id));
    location
}

/// Closes a project and, if given, deletes its file. Never fails, it only cleans up.
pub async fn discard_project(api: &SiriusApi, project_id: &str, location: Option<&Path>) {
    if let Err(e) = api.projects_api().close_project(project_id, None, None).await {
        eprintln!("could not close project {project_id}: {e}");
    }
    if let Some(location) = location {
        remove(location);
    }
}

/// The id of a job, which SIRIUS always sets.
pub fn job_id(job: &Job) -> &str {
    job.id.as_deref().expect("job without id")
}

/// Waits for a job and asserts that it finished successfully.
pub async fn await_job(api: &SiriusApi, project_id: &str, job: &Job) {
    let finished = api
        .wait_for_job_completion(project_id, job_id(job), Some(JOB_TIMEOUT))
        .await
        .expect("poll job");
    let state = finished.progress.flatten().and_then(|p| p.state);
    assert_eq!(state, Some(JobState::Done), "job {} did not finish successfully", job_id(job));
}

/// Runs `body`, then `cleanup` even if `body` panicked, then re-raises the panic.
/// The async counterpart of try/finally and of the tearDown of the Python tests.
pub async fn guarded<T>(body: impl Future<Output = T>, cleanup: impl Future<Output = ()>) -> T {
    let outcome = CatchUnwind(Box::pin(body)).await;
    cleanup.await;
    match outcome {
        Ok(value) => value,
        Err(payload) => panic::resume_unwind(payload),
    }
}

struct CatchUnwind<F>(Pin<Box<F>>);

impl<F: Future> Future for CatchUnwind<F> {
    type Output = std::thread::Result<F::Output>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let inner = self.0.as_mut();
        match panic::catch_unwind(AssertUnwindSafe(|| inner.poll(cx))) {
            Ok(Poll::Pending) => Poll::Pending,
            Ok(Poll::Ready(value)) => Poll::Ready(Ok(value)),
            Err(payload) => Poll::Ready(Err(payload)),
        }
    }
}
