// THIS FILE IS NOT AUTO GENERATED
//! CompoundsApi tests, mirroring client-api_python/generated/test/test_compounds_api.py.

mod common;

use common::{connect, discard_project, guarded};
use serde_json::json;
use sirius_client::models::{Compound, CompoundImport};
use sirius_client::{Api, SiriusApi};

const PROJECT_ID: &str = "test_compounds_api";

/// Runs `test` with a fresh project containing the one compound of [`compound_import`].
async fn with_compound(test: impl AsyncFnOnce(&SiriusApi, &str, Vec<Compound>)) {
    let api = connect().await;
    let location = common::create_project(&api, PROJECT_ID).await;
    guarded(
        async {
            let added = api
                .compounds_api()
                .add_compounds(PROJECT_ID, vec![compound_import()], None, None, None)
                .await
                .expect("add compounds");
            test(&api, PROJECT_ID, added).await;
        },
        discard_project(&api, PROJECT_ID, Some(&location)),
    )
    .await;
}

fn compound_import() -> CompoundImport {
    let spectrum = json!({"precursorMz": 1.23, "cosineQuery": false, "peaks": [{"mz": 1.23, "intensity": 1.23}]});
    serde_json::from_value(json!({
        "features": [{"ionMass": 1.23, "charge": 1, "ms1Spectra": [spectrum], "ms2Spectra": [spectrum]}]
    }))
    .expect("valid CompoundImport")
}

fn compound_id(compound: &Compound) -> &str {
    compound.compound_id.as_deref().expect("compound without id")
}

#[tokio::test]
async fn add_compounds() {
    with_compound(async |_, _, added| {
        assert_eq!(added.len(), 1);
        assert!(added[0].compound_id.is_some());
    })
    .await;
}

#[tokio::test]
async fn delete_compound() {
    with_compound(async |api, project_id, added| {
        let before = api.compounds_api().get_compounds(project_id, None, None, None).await.expect("compounds");
        assert_eq!(before.len(), 1);
        api.compounds_api().delete_compound(project_id, compound_id(&added[0])).await.expect("delete compound");
        let after = api.compounds_api().get_compounds(project_id, None, None, None).await.expect("compounds");
        assert!(after.is_empty());
    })
    .await;
}

#[tokio::test]
async fn get_compound() {
    with_compound(async |api, project_id, added| {
        let compound = api
            .compounds_api()
            .get_compound(project_id, compound_id(&added[0]), None, None, None)
            .await
            .expect("compound");
        assert_eq!(compound.compound_id, added[0].compound_id);
    })
    .await;
}

#[tokio::test]
async fn get_compounds() {
    with_compound(async |api, project_id, _| {
        let compounds = api.compounds_api().get_compounds(project_id, None, None, None).await.expect("compounds");
        assert_eq!(compounds.len(), 1);
    })
    .await;
}

#[tokio::test]
async fn get_compounds_page() {
    with_compound(async |api, project_id, _| {
        let page = api
            .compounds_api()
            .get_compounds_page(project_id, None, None, None, None, None, None, None)
            .await
            .expect("compounds page");
        assert_eq!(page.content.map(|c| c.len()), Some(1));
    })
    .await;
}
