// THIS FILE IS NOT AUTO GENERATED
//! A general purpose acceptance test of basic package behaviour, mirroring
//! client-api_python/generated/test/test_acceptance.py. Can be used as a blueprint for testing
//! packages in CI/CD pipelines.

mod common;

use common::{await_job, connect, data, discard_project, guarded};
use sirius_client::models::AlignedFeatureOptField;
use sirius_client::Api;

const PROJECT_ID: &str = "testProject";

#[tokio::test]
async fn simple_computation() {
    let api = connect().await;
    let location = common::create_project(&api, PROJECT_ID).await;
    guarded(
        async {
            api.projects_api()
                .import_preprocessed_data(PROJECT_ID, vec![data("Kaempferol.ms")], Some(true), None)
                .await
                .expect("import Kaempferol");
            let features = api.features_api().get_aligned_features(PROJECT_ID, None, None).await.expect("features");
            let feature_id = features[0].aligned_feature_id.clone().expect("feature without id");

            // formula identification only
            let mut submission = api.jobs_api().get_default_job_config(None, None, None).await.expect("default config");
            if let Some(Some(p)) = submission.spectra_search_params.as_mut() {
                p.enabled = Some(false);
            }
            if let Some(Some(p)) = submission.formula_id_params.as_mut() {
                p.enabled = Some(true);
            }
            if let Some(Some(p)) = submission.fingerprint_prediction_params.as_mut() {
                p.enabled = Some(false);
            }
            if let Some(Some(p)) = submission.structure_db_search_params.as_mut() {
                p.enabled = Some(false);
            }
            if let Some(Some(p)) = submission.canopus_params.as_mut() {
                p.enabled = Some(false);
            }
            if let Some(Some(p)) = submission.ms_novelist_params.as_mut() {
                p.enabled = Some(false);
            }

            let job = api.jobs_api().start_job(PROJECT_ID, submission, None).await.expect("start job");
            await_job(&api, PROJECT_ID, &job).await;

            let feature = api
                .features_api()
                .get_aligned_feature(PROJECT_ID, &feature_id, None, Some(vec![AlignedFeatureOptField::TopAnnotations]))
                .await
                .expect("feature with top annotations");
            let formula_candidate = feature
                .top_annotations
                .flatten()
                .and_then(|a| a.formula_annotation.flatten())
                .expect("no formula annotation");
            let formula_id = formula_candidate.formula_id.as_deref().expect("formula candidate without id");
            api.features_api()
                .get_frag_tree(PROJECT_ID, &feature_id, formula_id)
                .await
                .expect("fragmentation tree");
            assert_eq!(formula_candidate.molecular_formula.as_deref(), Some("C15H10O6"));
        },
        discard_project(&api, PROJECT_ID, Some(&location)),
    )
    .await;
}
