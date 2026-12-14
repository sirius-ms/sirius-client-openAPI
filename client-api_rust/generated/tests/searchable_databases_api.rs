// THIS FILE IS NOT AUTO GENERATED
//! SearchableDatabasesApi tests, mirroring client-api_python/generated/test/test_searchable_databases_api.py.
//! `update_database` is not tested, as in Python and R.

mod common;

use std::path::Path;

use common::{connect, data, guarded, path_str, remove, scratch};
use sirius_client::models::SearchableDatabaseParameters;
use sirius_client::{Api, SiriusApi};

const DATABASE_ID: &str = "create_database";

fn parameters(display_name: &str, location: &Path) -> SearchableDatabaseParameters {
    let mut parameters = SearchableDatabaseParameters::new();
    parameters.display_name = Some(Some(display_name.to_owned()));
    parameters.location = Some(Some(path_str(location).to_owned()));
    parameters
}

async fn drop_database(api: &SiriusApi, database_id: &str, location: &Path) {
    if let Err(e) = api.searchable_databases_api().remove_database(database_id, Some(true)).await {
        eprintln!("could not remove database {database_id}: {e}");
    }
    remove(location);
}

/// Runs `test` with a fresh empty database `DATABASE_ID` that is removed and deleted afterwards.
async fn with_database(test: impl AsyncFnOnce(&SiriusApi, &str)) {
    let api = connect().await;
    let location = scratch("test_db.siriusdb");
    let _ = api.searchable_databases_api().remove_database(DATABASE_ID, Some(false)).await;
    let created = api
        .searchable_databases_api()
        .create_database(DATABASE_ID, Some(parameters("test_db", &location)))
        .await
        .expect("create database");
    assert_eq!(created.database_id, DATABASE_ID);
    guarded(test(&api, DATABASE_ID), drop_database(&api, DATABASE_ID, &location)).await;
}

#[tokio::test]
async fn create_database() {
    with_database(async |api, database_id| {
        let database = api.searchable_databases_api().get_database(database_id, None).await.expect("database");
        assert_eq!(database.display_name.flatten().as_deref(), Some("test_db"));
    })
    .await;
}

#[tokio::test]
async fn get_custom_databases() {
    with_database(async |api, database_id| {
        let databases = api.searchable_databases_api().get_custom_databases(None, None).await.expect("custom databases");
        assert!(databases.iter().any(|d| d.database_id == database_id), "own database not listed");
    })
    .await;
}

#[tokio::test]
async fn get_database() {
    with_database(async |api, database_id| {
        let database = api.searchable_databases_api().get_database(database_id, None).await.expect("database");
        assert_eq!(database.database_id, database_id);
    })
    .await;
}

#[tokio::test]
async fn get_databases() {
    with_database(async |api, database_id| {
        let databases = api.searchable_databases_api().get_databases(None, None).await.expect("databases");
        assert!(databases.iter().any(|d| d.database_id == database_id), "own database not listed");
    })
    .await;
}

#[tokio::test]
async fn get_included_databases() {
    with_database(async |api, _| {
        let databases = api.searchable_databases_api().get_included_databases(None).await.expect("included databases");
        assert!(!databases.is_empty(), "no included databases");
    })
    .await;
}

#[tokio::test]
async fn import_into_database() {
    with_database(async |api, database_id| {
        let database = api
            .searchable_databases_api()
            .import_into_database(database_id, vec![data("Kaempferol.ms")], None, None)
            .await
            .expect("import into database");
        assert_eq!(database.database_id, database_id);
    })
    .await;
}

#[tokio::test]
async fn remove_database() {
    with_database(async |api, _| {
        let database_id = "remove_database";
        let location = scratch("test_remove_db.siriusdb");
        guarded(
            async {
                api.searchable_databases_api()
                    .create_database(database_id, Some(parameters("test_remove_db", &location)))
                    .await
                    .expect("create database");
                let before = api.searchable_databases_api().get_databases(None, None).await.expect("databases").len();
                api.searchable_databases_api()
                    .remove_database(database_id, Some(true))
                    .await
                    .expect("remove database");
                let after = api.searchable_databases_api().get_databases(None, None).await.expect("databases").len();
                assert_eq!(before, after + 1);
            },
            async { remove(&location) },
        )
        .await;
    })
    .await;
}
