// THIS FILE IS NOT AUTO GENERATED
//! InfoApi tests, mirroring client-api_python/generated/test/test_info_api.py.

mod common;

use sirius_client::Api;

#[tokio::test]
async fn get_connection_check() {
    let api = common::connect().await;
    api.info_api().get_connection_check().await.expect("connection check");
}

#[tokio::test]
async fn get_info() {
    let api = common::connect().await;
    let info = api.info_api().get_info(None, None).await.expect("info");
    assert!(info.sirius_version.flatten().is_some_and(|v| !v.is_empty()), "info without SIRIUS version");
}
