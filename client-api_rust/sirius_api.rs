// THIS FILE IS NOT AUTO GENERATED AND MIGHT NEED TO BE CHANGED WHEN API ENDPOINTS CHANGE
//! Central access point to all endpoints of one SIRIUS connection.
//!
//! [`SiriusApi`] dereferences to the generated [`ApiClient`], so every endpoint group is reachable
//! through the [`Api`](crate::Api) trait: `api.projects_api().get_projects().await`.

use core::ops::Deref;
use core::time::Duration;
use std::sync::Arc;
use std::time::Instant;

use crate::apis::configuration::Configuration;
use crate::apis::jobs_api::{GetJobError, JobsApi};
use crate::apis::{Api, ApiClient, Error};
use crate::models::{Job, JobOptField, JobState};

const JOB_POLL_INTERVAL: Duration = Duration::from_secs(1);

pub struct SiriusApi {
    configuration: Arc<Configuration>,
    client: ApiClient,
}

impl SiriusApi {
    pub fn new(configuration: Arc<Configuration>) -> Self {
        Self {
            client: ApiClient::new(configuration.clone()),
            configuration,
        }
    }

    pub fn configuration(&self) -> &Configuration {
        &self.configuration
    }

    /// Polls the job every second until it is `DONE`, `FAILED` or `CANCELED`, or until `timeout` elapses.
    /// Returns the last fetched job; check its progress state to tell completion from timeout.
    #[allow(clippy::result_large_err, reason = "returns the generated endpoint error unchanged")]
    pub async fn wait_for_job_completion(
        &self,
        project_id: &str,
        job_id: &str,
        timeout: Option<Duration>,
    ) -> Result<Job, Error<GetJobError>> {
        let started = Instant::now();
        loop {
            let job = self
                .jobs_api()
                .get_job(project_id, job_id, Some(vec![JobOptField::Progress]))
                .await?;
            if is_finished(&job) || timeout.is_some_and(|t| started.elapsed() >= t) {
                return Ok(job);
            }
            tokio::time::sleep(JOB_POLL_INTERVAL).await;
        }
    }
}

impl Deref for SiriusApi {
    type Target = ApiClient;

    fn deref(&self) -> &ApiClient {
        &self.client
    }
}

fn is_finished(job: &Job) -> bool {
    let state = job.progress.as_ref().and_then(|p| p.as_ref()).and_then(|p| p.state);
    matches!(state, Some(JobState::Done | JobState::Failed | JobState::Canceled))
}
