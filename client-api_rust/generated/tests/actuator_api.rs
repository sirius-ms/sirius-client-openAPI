// THIS FILE IS NOT AUTO GENERATED
//! ActuatorApi tests, mirroring client-api_python/generated/test/test_actuator_api.py.
//! `shutdown` is not tested: it would stop the SIRIUS all other tests run against.

mod common;

use sirius_client::Api;

#[tokio::test]
async fn health() {
    let api = common::connect().await;
    let response = api.actuator_api().health().await.expect("health");
    assert!(response.is_object(), "unexpected health response {response}");
    assert_eq!(response["status"], "UP");
}
