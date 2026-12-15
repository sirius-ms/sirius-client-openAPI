// THIS FILE IS NOT AUTO GENERATED
//! JobsApi tests, mirroring client-api_python/generated/test/test_jobs_api.py.

mod common;

use std::time::Duration;

use common::{await_job, connect, data, discard_project, guarded, job_id};
use serde_json::json;
use sirius_client::models::{Job, JobSubmission};
use sirius_client::{Api, SiriusApi};

const PROJECT_ID: &str = "test_jobs_api";

/// Runs `test` with a fresh project into which Kaempferol and laudanosine were imported by one job.
async fn with_imported_project(test: impl AsyncFnOnce(&SiriusApi, &str, Job)) {
    let api = connect().await;
    let location = common::create_project(&api, PROJECT_ID).await;
    guarded(
        async {
            let import = api
                .projects_api()
                .import_preprocessed_data_as_job(
                    PROJECT_ID,
                    vec![data("Kaempferol.ms"), data("laudanosine.mgf")],
                    None,
                    None,
                    None,
                )
                .await
                .expect("import preprocessed data as job");
            await_job(&api, PROJECT_ID, &import).await;
            test(&api, PROJECT_ID, import).await;
        },
        discard_project(&api, PROJECT_ID, Some(&location)),
    )
    .await;
}

/// Saves the default configuration as `name`, runs `test` and deletes the configuration again.
async fn with_saved_config(api: &SiriusApi, name: &str, test: impl AsyncFnOnce()) {
    let config = api.jobs_api().get_default_job_config(None, None, None).await.expect("default config");
    api.jobs_api().save_job_config(name, config, Some(true), None).await.expect("save config");
    guarded(test(), async {
        let _ = api.jobs_api().delete_job_config(name).await;
    })
    .await;
}

/// Formula identification with the QTOF profile on the first feature of the project.
async fn formula_submission(api: &SiriusApi, project_id: &str) -> (JobSubmission, String) {
    let features = api.features_api().get_aligned_features(project_id, None, None).await.expect("features");
    let feature_id = features[0].aligned_feature_id.clone().expect("feature without id");
    let submission = serde_json::from_value(json!({
        "alignedFeatureIds": [feature_id],
        "formulaIdParams": {"enabled": true, "profile": "QTOF"}
    }))
    .expect("valid JobSubmission");
    (submission, feature_id)
}

#[tokio::test]
async fn delete_job() {
    with_imported_project(async |api, project_id, import| {
        let before = api.jobs_api().get_jobs(project_id, None).await.expect("jobs");
        assert_eq!(before.len(), 1);
        api.jobs_api()
            .delete_job(project_id, job_id(&import), Some(true), Some(true))
            .await
            .expect("delete job");
        let mut after = before;
        for _ in 0..100 {
            after = api.jobs_api().get_jobs(project_id, None).await.expect("jobs");
            if after.is_empty() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert!(after.is_empty(), "job still listed after deletion");
    })
    .await;
}

#[tokio::test]
async fn delete_job_config() {
    let api = connect().await;
    let name = "test_delete_job_config";
    let config = api.jobs_api().get_default_job_config(None, None, None).await.expect("default config");
    api.jobs_api().save_job_config(name, config, Some(true), None).await.expect("save config");
    let before = api.jobs_api().get_job_configs().await.expect("configs").len();
    api.jobs_api().delete_job_config(name).await.expect("delete config");
    let after = api.jobs_api().get_job_configs().await.expect("configs").len();
    assert_eq!(before, after + 1);
}

#[tokio::test]
async fn delete_jobs() {
    with_imported_project(async |api, project_id, _| {
        let before = api.jobs_api().get_jobs(project_id, None).await.expect("jobs");
        assert_eq!(before.len(), 1);
        api.jobs_api().delete_jobs(project_id, None, None).await.expect("delete jobs");
        let after = api.jobs_api().get_jobs(project_id, None).await.expect("jobs");
        assert!(after.is_empty(), "jobs still listed after deletion");
    })
    .await;
}

#[tokio::test]
async fn get_command() {
    let api = connect().await;
    let config = api.jobs_api().get_default_job_config(None, None, None).await.expect("default config");
    let command = api.jobs_api().get_command(config).await.expect("command");
    assert!(!command.is_empty() && !command[0].is_empty(), "empty command {command:?}");
}

#[tokio::test]
async fn get_default_job_config() {
    let api = connect().await;
    let config = api.jobs_api().get_default_job_config(None, None, None).await.expect("default config");
    assert!(config.formula_id_params.flatten().is_some(), "default config without formula identification");
}

#[tokio::test]
async fn get_job() {
    with_imported_project(async |api, project_id, import| {
        let job = api.jobs_api().get_job(project_id, job_id(&import), None).await.expect("job");
        assert_eq!(job.id, import.id);
    })
    .await;
}

#[tokio::test]
async fn get_job_config() {
    let api = connect().await;
    let name = "test_get_job_config";
    with_saved_config(&api, name, async || {
        let stored = api.jobs_api().get_job_config(name, None).await.expect("config");
        assert_eq!(stored.name, name);
    })
    .await;
}

#[tokio::test]
async fn get_job_configs() {
    let api = connect().await;
    let name = "test_get_job_configs";
    with_saved_config(&api, name, async || {
        let configs = api.jobs_api().get_job_configs().await.expect("configs");
        assert!(configs.iter().any(|c| c.name == name), "saved config not listed");
    })
    .await;
}

#[tokio::test]
async fn get_jobs() {
    with_imported_project(async |api, project_id, import| {
        let jobs = api.jobs_api().get_jobs(project_id, None).await.expect("jobs");
        assert!(jobs.iter().any(|j| j.id == import.id), "import job not listed");
    })
    .await;
}

#[tokio::test]
async fn get_jobs_page() {
    with_imported_project(async |api, project_id, _| {
        let page = api.jobs_api().get_jobs_page(project_id, None, None, None, None).await.expect("jobs page");
        assert_eq!(page.content.map(|c| c.len()), Some(1));
    })
    .await;
}

#[tokio::test]
async fn has_jobs() {
    with_imported_project(async |api, project_id, _| {
        // without includeFinished, like the Python and R tests: SIRIUS 6.5.4 answers
        // includeFinished=true with false for a project whose only job has finished
        let has_jobs = api.jobs_api().has_jobs(project_id, None).await.expect("has jobs");
        assert!(has_jobs);
    })
    .await;
}

#[tokio::test]
async fn save_job_config() {
    let api = connect().await;
    let name = "test_save_job_config";
    let config = api.jobs_api().get_default_job_config(None, None, None).await.expect("default config");
    let stored = api.jobs_api().save_job_config(name, config, Some(true), None).await.expect("save config");
    let _ = api.jobs_api().delete_job_config(name).await;
    assert_eq!(stored.name, name);
}

#[tokio::test]
async fn start_job() {
    with_imported_project(async |api, project_id, _| {
        let (submission, _) = formula_submission(api, project_id).await;
        let job = api.jobs_api().start_job(project_id, submission, None).await.expect("start job");
        await_job(api, project_id, &job).await;
    })
    .await;
}

#[tokio::test]
async fn start_job_from_config() {
    with_imported_project(async |api, project_id, _| {
        let name = "test_start_job_from_config";
        let (submission, feature_id) = formula_submission(api, project_id).await;
        api.jobs_api().save_job_config(name, submission, Some(true), None).await.expect("save config");
        guarded(
            async {
                let job = api
                    .jobs_api()
                    .start_job_from_config(project_id, name, vec![feature_id], None, None)
                    .await
                    .expect("start job from config");
                await_job(api, project_id, &job).await;
            },
            async {
                let _ = api.jobs_api().delete_job_config(name).await;
            },
        )
        .await;
    })
    .await;
}
