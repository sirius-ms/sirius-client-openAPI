// THIS FILE IS NOT AUTO GENERATED
//! ProjectsApi tests, mirroring client-api_python/generated/test/test_projects_api.py.

mod common;

use common::{await_job, connect, data, discard_project, guarded, path_str, tomato};
use sirius_client::models::LcmsSubmissionParameters;
use sirius_client::{Api, SiriusApi};

const PROJECT_ID: &str = "test_projects_api";
const TOMATO_ID: &str = "tomato";

/// Runs `test` with a fresh empty project `PROJECT_ID` that is closed and deleted afterwards.
async fn with_project(test: impl AsyncFnOnce(&SiriusApi, &str)) {
    let api = connect().await;
    let location = common::create_project(&api, PROJECT_ID).await;
    guarded(test(&api, PROJECT_ID), discard_project(&api, PROJECT_ID, Some(&location))).await;
}

/// Runs `test` with the tomato example project opened as `TOMATO_ID`.
async fn with_tomato(test: impl AsyncFnOnce(&SiriusApi, &str)) {
    let api = connect().await;
    let _ = api.projects_api().close_project(TOMATO_ID, None, None).await;
    let info = api
        .projects_api()
        .open_project(TOMATO_ID, Some(path_str(tomato())), None)
        .await
        .expect("open tomato project");
    assert_eq!(info.project_id.as_deref(), Some(TOMATO_ID));
    guarded(test(&api, TOMATO_ID), discard_project(&api, TOMATO_ID, None)).await;
}

fn lcms_parameters() -> LcmsSubmissionParameters {
    let mut parameters = LcmsSubmissionParameters::new();
    parameters.align_lcms_runs = Some(false);
    parameters.noise_intensity = Some(0.05);
    parameters
}

#[tokio::test]
async fn close_project() {
    with_project(async |api, _| {
        let project_id = "test-close-project";
        let location = common::create_project(api, project_id).await;
        let closed = guarded(
            async {
                let before = api.projects_api().get_projects().await.expect("projects").len();
                api.projects_api().close_project(project_id, None, None).await.expect("close project");
                let after = api.projects_api().get_projects().await.expect("projects").len();
                assert_eq!(before, after + 1);
            },
            async { common::remove(&location) },
        );
        closed.await;
    })
    .await;
}

#[tokio::test]
async fn create_project() {
    with_project(async |api, project_id| {
        // with_project created it; the project has to be listed at the requested location
        let info = api.projects_api().get_project(project_id, None).await.expect("project");
        let location = info.location.expect("project without location");
        assert!(location.ends_with(&format!("{PROJECT_ID}.sirius")), "unexpected location {location}");
    })
    .await;
}

#[tokio::test]
async fn get_canopus_classy_fire_data() {
    with_tomato(async |api, project_id| {
        let data = api.projects_api().get_canopus_classy_fire_data(project_id, 1).await.expect("ClassyFire data");
        assert!(!data.trim().is_empty(), "empty ClassyFire data");
    })
    .await;
}

#[tokio::test]
async fn get_canopus_npc_data() {
    with_tomato(async |api, project_id| {
        let data = api.projects_api().get_canopus_npc_data(project_id, 1).await.expect("NPC data");
        assert!(!data.trim().is_empty(), "empty NPC data");
    })
    .await;
}

#[tokio::test]
async fn get_finger_id_data() {
    with_tomato(async |api, project_id| {
        let data = api.projects_api().get_finger_id_data(project_id, 1).await.expect("fingerprint definition");
        assert!(!data.trim().is_empty(), "empty fingerprint definition");
    })
    .await;
}

#[tokio::test]
async fn get_project() {
    with_project(async |api, project_id| {
        let info = api.projects_api().get_project(project_id, None).await.expect("project");
        assert_eq!(info.project_id.as_deref(), Some(project_id));
    })
    .await;
}

#[tokio::test]
async fn get_projects() {
    with_project(async |api, project_id| {
        let projects = api.projects_api().get_projects().await.expect("projects");
        assert!(projects.iter().any(|p| p.project_id.as_deref() == Some(project_id)), "own project not listed");
    })
    .await;
}

#[tokio::test]
async fn import_ms_run_data() {
    with_project(async |api, project_id| {
        let result = api
            .projects_api()
            .import_ms_run_data(project_id, vec![data("SPF4_Eso3_GH6_01_22643.mzXML")], lcms_parameters())
            .await
            .expect("import MS run data");
        assert!(!result.affected_aligned_feature_ids.is_empty(), "no features imported");
    })
    .await;
}

#[tokio::test]
async fn import_ms_run_data_as_job() {
    with_project(async |api, project_id| {
        let job = api
            .projects_api()
            .import_ms_run_data_as_job(project_id, vec![data("SPF4_Eso3_GH6_01_22643.mzXML")], lcms_parameters(), None)
            .await
            .expect("import MS run data as job");
        await_job(api, project_id, &job).await;
    })
    .await;
}

#[tokio::test]
async fn import_preprocessed_data() {
    with_project(async |api, project_id| {
        let result = api
            .projects_api()
            .import_preprocessed_data(project_id, vec![data("Kaempferol.ms"), data("laudanosine.mgf")], None, None)
            .await
            .expect("import preprocessed data");
        assert!(result.affected_aligned_feature_ids.len() >= 2, "expected a feature per input file");
    })
    .await;
}

#[tokio::test]
async fn import_preprocessed_data_as_job() {
    with_project(async |api, project_id| {
        let job = api
            .projects_api()
            .import_preprocessed_data_as_job(
                project_id,
                vec![data("Kaempferol.ms"), data("laudanosine.mgf")],
                None,
                None,
                None,
            )
            .await
            .expect("import preprocessed data as job");
        await_job(api, project_id, &job).await;
        let features = api.features_api().get_aligned_features(project_id, None, None).await.expect("features");
        assert!(features.len() >= 2, "expected a feature per input file");
    })
    .await;
}

#[tokio::test]
async fn open_project() {
    with_tomato(async |api, project_id| {
        let info = api.projects_api().get_project(project_id, None).await.expect("opened project");
        assert_eq!(info.project_id.as_deref(), Some(project_id));
        let features = api.features_api().get_aligned_features(project_id, None, None).await.expect("features");
        assert!(!features.is_empty(), "tomato project has no features");
    })
    .await;
}
