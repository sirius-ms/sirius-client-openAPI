// THIS FILE IS NOT AUTO GENERATED
//! End-to-end tests against a real SIRIUS.
//!
//! Requires `SIRIUS_USER` and `SIRIUS_PW`. Attaches to `localhost:$SIRIUS_PORT` if set (CI),
//! otherwise starts SIRIUS from `SIRIUS_EXE`/PATH and shuts it down afterwards.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use sirius_client::models::{
    AccountCredentials, BioTransformerParameters, BioTransformerSequenceStep, JobOptField, JobState,
    LcmsSubmissionParameters, MetabolicTransformation, SearchableDatabaseParameters,
};
use sirius_client::{Api, SiriusApi, SiriusSDK, StartOptions};

const JOB_TIMEOUT: Duration = Duration::from_secs(300);

fn data(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.updater/clientTests/Data").join(file)
}

fn scratch(stem: &str, extension: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("{stem}-{}.{extension}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir_all(&path);
    path
}

async fn login(api: &SiriusApi) {
    let mut credentials = AccountCredentials::new();
    credentials.username = Some(Some(std::env::var("SIRIUS_USER").expect("SIRIUS_USER must be set")));
    credentials.password = Some(Some(std::env::var("SIRIUS_PW").expect("SIRIUS_PW must be set")));
    api.login_and_account_api()
        .login(true, credentials, Some(false), None)
        .await
        .expect("login with SIRIUS_USER/SIRIUS_PW");
}

#[tokio::test(flavor = "multi_thread")]
async fn sirius_end_to_end() {
    let mut sdk = SiriusSDK::new();
    let attached_port = std::env::var("SIRIUS_PORT").ok().map(|p| p.parse::<u16>().expect("SIRIUS_PORT"));
    let api = match attached_port {
        Some(port) => sdk.connect(&format!("http://localhost:{port}")),
        None => sdk
            .start(StartOptions { headless: Some(true), ..StartOptions::default() })
            .await
            .expect("start SIRIUS"),
    };

    // Run the steps in their own task so SIRIUS is shut down even when an assertion panics.
    let configuration = Arc::new(api.configuration().clone());
    let outcome = tokio::spawn(run(SiriusApi::new(configuration))).await;

    if attached_port.is_none() {
        sdk.shutdown().await.expect("shut down SIRIUS");
        assert!(sdk.reconnect().is_err(), "SDK still reports a live process after shutdown");
    }
    if let Err(e) = outcome {
        std::panic::resume_unwind(e.into_panic());
    }
}

async fn run(api: SiriusApi) {
    let health = api.actuator_api().health().await.expect("health");
    assert_eq!(health["status"], "UP");

    login(&api).await;
    api.login_and_account_api().get_account_info(None).await.expect("account info after login");
    let info = api.info_api().get_info(None, None).await.expect("info");
    assert!(info.sirius_version.flatten().is_some_and(|v| !v.is_empty()));

    projects(&api).await;
    databases(&api).await;
}

async fn projects(api: &SiriusApi) {
    let projects = api.projects_api();
    let features = api.features_api();
    let project_id = "rust_integration";
    let location = scratch("rust_integration", "sirius");

    let project = projects
        .create_project(project_id, location.to_str(), None)
        .await
        .expect("create project");
    assert_eq!(project.project_id.as_deref(), Some(project_id));

    // Multipart: several files under one field name.
    let imported = projects
        .import_preprocessed_data(project_id, vec![data("Kaempferol.ms"), data("laudanosine.mgf")], None, None)
        .await
        .expect("import preprocessed data");
    assert!(!imported.affected_aligned_feature_ids.is_empty());

    // Multipart: file plus required JSON part.
    let mut lcms = LcmsSubmissionParameters::new();
    lcms.align_lcms_runs = Some(false);
    projects
        .import_ms_run_data(project_id, vec![data("SPF4_Eso3_GH6_01_22643.mzXML")], lcms.clone())
        .await
        .expect("import MS run data");

    let job = projects
        .import_ms_run_data_as_job(
            project_id,
            vec![data("SPF4_Eso3_GH6_01_22643.mzXML")],
            lcms,
            Some(vec![JobOptField::Progress]),
        )
        .await
        .expect("import MS run data as job");
    let job_id = job.id.expect("job id");
    let finished = api
        .wait_for_job_completion(project_id, &job_id, Some(JOB_TIMEOUT))
        .await
        .expect("poll job");
    let state = finished.progress.flatten().and_then(|p| p.state);
    assert_eq!(state, Some(JobState::Done), "import job did not finish successfully");

    let aligned = features.get_aligned_features(project_id, None, None).await.expect("aligned features");
    assert!(aligned.len() > imported.affected_aligned_feature_ids.len());

    projects.close_project(project_id, None, None).await.expect("close project");
    let _ = std::fs::remove_file(&location);
}

async fn databases(api: &SiriusApi) {
    let databases = api.searchable_databases_api();
    let database_id = "rust_integration_db";
    let location = scratch("rust_integration", "siriusdb");

    let mut parameters = SearchableDatabaseParameters::new();
    parameters.display_name = Some(Some("rust_test_db".to_owned()));
    parameters.location = Some(location.to_str().map(str::to_owned));
    databases
        .create_database(database_id, Some(parameters))
        .await
        .expect("create database");

    // Multipart: file plus optional JSON part.
    let mut step = BioTransformerSequenceStep::new();
    step.metabolic_transformation = Some(MetabolicTransformation::Abiotic);
    step.iterations = Some(1);
    let mut bio = BioTransformerParameters::new(None, None, vec![step]);
    bio.use_db = Some(false);
    let imported = databases
        .import_into_database(database_id, vec![data("Kaempferol.ms")], None, Some(bio))
        .await;
    let removed = databases.remove_database(database_id, Some(true)).await;
    let _ = std::fs::remove_file(&location);
    let _ = std::fs::remove_dir_all(&location);

    let database = imported.expect("import into database");
    assert_eq!(database.database_id, database_id);
    removed.expect("remove database");
}
