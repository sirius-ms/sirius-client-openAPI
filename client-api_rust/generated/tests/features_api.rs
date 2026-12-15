// THIS FILE IS NOT AUTO GENERATED
//! FeaturesApi tests, mirroring client-api_python/generated/test/test_features_api.py.
//!
//! The read-only tests run on a copy of the tomato example project, which has precomputed results.

mod common;

use common::{connect, data, discard_project, guarded, path_str, tomato};
use serde_json::json;
use sirius_client::models::FeatureImport;
use sirius_client::{Api, SiriusApi};

const PROJECT_ID: &str = "test_features_api";
/// The one feature of the tomato project with MSNovelist and spectral library search results.
const FEATURE_ID: &str = "586487310566638367";

/// Ids handed to the read-only tests.
struct Tomato<'a> {
    api: &'a SiriusApi,
    project_id: &'a str,
    feature_id: &'a str,
    /// the top formula candidate of `feature_id`
    formula_id: &'a str,
}

/// Runs `test` with the tomato example project opened as `PROJECT_ID`.
async fn with_tomato(test: impl AsyncFnOnce(Tomato<'_>)) {
    let api = connect().await;
    let _ = api.projects_api().close_project(PROJECT_ID, None, None).await;
    api.projects_api()
        .open_project(PROJECT_ID, Some(path_str(tomato())), None)
        .await
        .expect("open tomato project");
    guarded(
        async {
            let candidates = api
                .features_api()
                .get_formula_candidates(PROJECT_ID, FEATURE_ID, None, None)
                .await
                .expect("formula candidates");
            let formula_id = candidates.first().and_then(|c| c.formula_id.clone()).expect("formula candidate id");
            test(Tomato { api: &api, project_id: PROJECT_ID, feature_id: FEATURE_ID, formula_id: &formula_id }).await;
        },
        discard_project(&api, PROJECT_ID, None),
    )
    .await;
}

/// Runs `test` with a fresh empty project `project_id` that is closed and deleted afterwards.
async fn with_new_project(project_id: &str, test: impl AsyncFnOnce(&SiriusApi, &str)) {
    let api = connect().await;
    let location = common::create_project(&api, project_id).await;
    guarded(test(&api, project_id), discard_project(&api, project_id, Some(&location))).await;
}

/// Imports Kaempferol and laudanosine and returns the ids of the new features.
async fn import_two_features(api: &SiriusApi, project_id: &str) -> Vec<String> {
    let result = api
        .projects_api()
        .import_preprocessed_data(project_id, vec![data("Kaempferol.ms"), data("laudanosine.mgf")], None, None)
        .await
        .expect("import preprocessed data");
    assert_eq!(result.affected_aligned_feature_ids.len(), 2);
    result.affected_aligned_feature_ids
}

async fn feature_count(api: &SiriusApi, project_id: &str) -> usize {
    api.features_api().get_aligned_features(project_id, None, None).await.expect("features").len()
}

#[tokio::test]
async fn add_aligned_features() {
    with_new_project("delete-project", async |api, project_id| {
        let spectrum = json!({"precursorMz": 1.23, "cosineQuery": false, "peaks": [{"mz": 1.23, "intensity": 1.23}]});
        let feature: FeatureImport = serde_json::from_value(json!({
            "name": "testfeature",
            "externalFeatureId": "testfeature",
            "ionMass": 1.23,
            "charge": 1,
            "detectedAdducts": ["[M+?]+"],
            "ms1Spectra": [spectrum],
            "ms2Spectra": [spectrum]
        }))
        .expect("valid FeatureImport");
        let added = api
            .features_api()
            .add_aligned_features(project_id, vec![feature], None, None)
            .await
            .expect("add aligned features");
        assert_eq!(added.len(), 1);
        let feature_id = added[0].aligned_feature_id.as_deref().expect("feature without id");
        api.features_api().delete_aligned_feature(project_id, feature_id).await.expect("delete feature");
    })
    .await;
}

#[tokio::test]
async fn delete_aligned_feature() {
    with_new_project("delete-feature-project", async |api, project_id| {
        let feature_ids = import_two_features(api, project_id).await;
        assert_eq!(feature_count(api, project_id).await, 2);
        for feature_id in &feature_ids {
            api.features_api().delete_aligned_feature(project_id, feature_id).await.expect("delete feature");
        }
        assert_eq!(feature_count(api, project_id).await, 0);
    })
    .await;
}

#[tokio::test]
async fn delete_aligned_features() {
    with_new_project("delete-features-project", async |api, project_id| {
        let feature_ids = import_two_features(api, project_id).await;
        assert_eq!(feature_count(api, project_id).await, 2);
        api.features_api().delete_aligned_features(project_id, feature_ids).await.expect("delete features");
        assert_eq!(feature_count(api, project_id).await, 0);
    })
    .await;
}

#[tokio::test]
async fn get_aligned_feature() {
    with_tomato(async |t| {
        let feature = t.api.features_api().get_aligned_feature(t.project_id, t.feature_id, None, None).await.expect("feature");
        assert_eq!(feature.aligned_feature_id.as_deref(), Some(t.feature_id));
    })
    .await;
}

#[tokio::test]
async fn get_aligned_features() {
    with_tomato(async |t| {
        let features = t.api.features_api().get_aligned_features(t.project_id, None, None).await.expect("features");
        assert!(features.iter().any(|f| f.aligned_feature_id.as_deref() == Some(t.feature_id)));
    })
    .await;
}

#[tokio::test]
async fn get_aligned_features_page() {
    with_tomato(async |t| {
        let page = t
            .api
            .features_api()
            .get_aligned_features_page(t.project_id, None, None, None, None, None, None)
            .await
            .expect("features page");
        assert!(page.content.is_some_and(|c| !c.is_empty()));
    })
    .await;
}

#[tokio::test]
async fn get_best_matching_compound_classes() {
    with_tomato(async |t| {
        t.api
            .features_api()
            .get_best_matching_compound_classes(t.project_id, t.feature_id, t.formula_id)
            .await
            .expect("best matching compound classes");
    })
    .await;
}

#[tokio::test]
async fn get_canopus_prediction() {
    with_tomato(async |t| {
        t.api
            .features_api()
            .get_canopus_prediction(t.project_id, t.feature_id, t.formula_id)
            .await
            .expect("CANOPUS prediction");
    })
    .await;
}

#[tokio::test]
async fn get_de_novo_structure_candidates_by_formula() {
    with_tomato(async |t| {
        let candidates = t
            .api
            .features_api()
            .get_de_novo_structure_candidates_by_formula(t.project_id, t.feature_id, t.formula_id, None)
            .await
            .expect("de novo structure candidates");
        assert!(!candidates.is_empty());
    })
    .await;
}

#[tokio::test]
async fn get_de_novo_structure_candidates_by_formula_page() {
    with_tomato(async |t| {
        t.api
            .features_api()
            .get_de_novo_structure_candidates_by_formula_page(t.project_id, t.feature_id, t.formula_id, None, None, None, None)
            .await
            .expect("de novo structure candidates page");
    })
    .await;
}

#[tokio::test]
async fn get_de_novo_structure_candidates_page() {
    with_tomato(async |t| {
        t.api
            .features_api()
            .get_de_novo_structure_candidates_page(t.project_id, t.feature_id, None, None, None, None)
            .await
            .expect("de novo structure candidates page");
    })
    .await;
}

#[tokio::test]
async fn get_fingerprint_prediction() {
    with_tomato(async |t| {
        let fingerprint = t
            .api
            .features_api()
            .get_fingerprint_prediction(t.project_id, t.feature_id, t.formula_id)
            .await
            .expect("fingerprint prediction");
        assert!(!fingerprint.is_empty());
    })
    .await;
}

#[tokio::test]
async fn get_formula_annotated_ms_ms_data() {
    with_tomato(async |t| {
        t.api
            .features_api()
            .get_formula_annotated_ms_ms_data(t.project_id, t.feature_id, t.formula_id, None)
            .await
            .expect("annotated MS/MS data");
    })
    .await;
}

#[tokio::test]
async fn get_formula_annotated_spectrum() {
    with_tomato(async |t| {
        t.api
            .features_api()
            .get_formula_annotated_spectrum(t.project_id, t.feature_id, t.formula_id, None, None)
            .await
            .expect("annotated spectrum");
    })
    .await;
}

#[tokio::test]
async fn get_formula_candidate() {
    with_tomato(async |t| {
        let candidate = t
            .api
            .features_api()
            .get_formula_candidate(t.project_id, t.feature_id, t.formula_id, None, None)
            .await
            .expect("formula candidate");
        assert_eq!(candidate.formula_id.as_deref(), Some(t.formula_id));
    })
    .await;
}

#[tokio::test]
async fn get_formula_candidates() {
    with_tomato(async |t| {
        let candidates = t
            .api
            .features_api()
            .get_formula_candidates(t.project_id, t.feature_id, None, None)
            .await
            .expect("formula candidates");
        assert_eq!(candidates[0].formula_id.as_deref(), Some(t.formula_id));
    })
    .await;
}

#[tokio::test]
async fn get_formula_candidates_page() {
    with_tomato(async |t| {
        let page = t
            .api
            .features_api()
            .get_formula_candidates_page(t.project_id, t.feature_id, None, None, None, None, None)
            .await
            .expect("formula candidates page");
        assert!(page.content.is_some_and(|c| !c.is_empty()));
    })
    .await;
}

#[tokio::test]
async fn get_frag_tree() {
    with_tomato(async |t| {
        t.api
            .features_api()
            .get_frag_tree(t.project_id, t.feature_id, t.formula_id)
            .await
            .expect("fragmentation tree");
    })
    .await;
}

#[tokio::test]
async fn get_isotope_pattern_annotation() {
    with_tomato(async |t| {
        t.api
            .features_api()
            .get_isotope_pattern_annotation(t.project_id, t.feature_id, t.formula_id)
            .await
            .expect("isotope pattern annotation");
    })
    .await;
}

#[tokio::test]
async fn get_lipid_annotation() {
    with_tomato(async |t| {
        t.api
            .features_api()
            .get_lipid_annotation(t.project_id, t.feature_id, t.formula_id)
            .await
            .expect("lipid annotation");
    })
    .await;
}

#[tokio::test]
async fn get_ms_data() {
    with_tomato(async |t| {
        t.api.features_api().get_ms_data(t.project_id, t.feature_id, None).await.expect("MS data");
    })
    .await;
}

#[tokio::test]
async fn get_spectral_library_match() {
    with_tomato(async |t| {
        let matches = t
            .api
            .features_api()
            .get_spectral_library_matches(t.project_id, t.feature_id, None, None, None, None)
            .await
            .expect("spectral library matches");
        let match_id = matches.first().and_then(|m| m.spec_match_id.clone()).expect("match id");
        let found = t
            .api
            .features_api()
            .get_spectral_library_match(t.project_id, t.feature_id, &match_id, None)
            .await
            .expect("spectral library match");
        assert_eq!(found.spec_match_id.as_deref(), Some(match_id.as_str()));
    })
    .await;
}

#[tokio::test]
async fn get_spectral_library_matches() {
    with_tomato(async |t| {
        let matches = t
            .api
            .features_api()
            .get_spectral_library_matches(t.project_id, t.feature_id, None, None, None, None)
            .await
            .expect("spectral library matches");
        assert!(!matches.is_empty());
    })
    .await;
}

#[tokio::test]
async fn get_spectral_library_matches_page() {
    with_tomato(async |t| {
        let page = t
            .api
            .features_api()
            .get_spectral_library_matches_page(t.project_id, t.feature_id, None, None, None, None, None, None, None)
            .await
            .expect("spectral library matches page");
        assert!(page.content.is_some_and(|c| !c.is_empty()));
    })
    .await;
}

#[tokio::test]
async fn get_spectral_library_matches_summary() {
    with_tomato(async |t| {
        t.api
            .features_api()
            .get_spectral_library_matches_summary(t.project_id, t.feature_id, None, None, None)
            .await
            .expect("spectral library matches summary");
    })
    .await;
}

#[tokio::test]
async fn get_structure_candidates() {
    with_tomato(async |t| {
        let candidates = t
            .api
            .features_api()
            .get_structure_candidates(t.project_id, t.feature_id, None)
            .await
            .expect("structure candidates");
        assert!(!candidates.is_empty());
    })
    .await;
}

#[tokio::test]
async fn get_structure_candidates_by_formula() {
    with_tomato(async |t| {
        let candidates = t
            .api
            .features_api()
            .get_structure_candidates_by_formula(t.project_id, t.feature_id, t.formula_id, None)
            .await
            .expect("structure candidates by formula");
        assert!(!candidates.is_empty());
    })
    .await;
}

#[tokio::test]
async fn get_structure_candidates_by_formula_page() {
    with_tomato(async |t| {
        t.api
            .features_api()
            .get_structure_candidates_by_formula_page(t.project_id, t.feature_id, t.formula_id, None, None, None, None)
            .await
            .expect("structure candidates by formula page");
    })
    .await;
}

#[tokio::test]
async fn get_structure_candidates_page() {
    with_tomato(async |t| {
        t.api
            .features_api()
            .get_structure_candidates_page(t.project_id, t.feature_id, None, None, None, None)
            .await
            .expect("structure candidates page");
    })
    .await;
}
