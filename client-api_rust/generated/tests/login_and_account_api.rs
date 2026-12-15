// THIS FILE IS NOT AUTO GENERATED
//! LoginAndAccountApi tests, mirroring client-api_python/generated/test/test_login_and_account_api.py.
//! `logout` is not tested because the other tests need the login; `open_portal` and `sign_up` open a browser.

mod common;

use sirius_client::models::AccountCredentials;
use sirius_client::Api;

fn credentials() -> Option<AccountCredentials> {
    let (Ok(username), Ok(password)) = (std::env::var("SIRIUS_USER"), std::env::var("SIRIUS_PW")) else {
        return None;
    };
    let mut credentials = AccountCredentials::new();
    credentials.username = Some(Some(username));
    credentials.password = Some(Some(password));
    Some(credentials)
}

#[tokio::test]
async fn get_account_info() {
    let api = common::connect().await;
    api.login_and_account_api().get_account_info(None).await.expect("account info");
}

#[tokio::test]
async fn get_sign_up_url() {
    let api = common::connect().await;
    let url = api.login_and_account_api().get_sign_up_url().await.expect("sign up URL");
    assert!(url.starts_with("https://"), "unexpected sign up URL {url}");
}

#[tokio::test]
async fn get_subscriptions() {
    let api = common::connect().await;
    api.login_and_account_api().get_subscriptions().await.expect("subscriptions");
}

#[tokio::test]
async fn is_logged_in() {
    let api = common::connect().await;
    let logged_in = api.login_and_account_api().is_logged_in().await.expect("is logged in");
    if credentials().is_some() {
        assert!(logged_in, "not logged in although SIRIUS_USER and SIRIUS_PW are set");
    }
}

#[tokio::test]
async fn login() {
    let Some(credentials) = credentials() else {
        eprintln!("SIRIUS_USER/SIRIUS_PW not set, skipping");
        return;
    };
    let api = common::connect().await;
    // Logging in again while logged in refreshes the session instead of failing.
    let account = api
        .login_and_account_api()
        .login(true, credentials, Some(false), None)
        .await
        .expect("login");
    assert!(account.username.flatten().is_some_and(|name| !name.is_empty()), "account without username");
}

#[tokio::test]
async fn select_subscription() {
    let api = common::connect().await;
    let account = api.login_and_account_api().get_account_info(Some(true)).await.expect("account info");
    let Some(subscription_id) = account.active_subscription_id.flatten() else {
        eprintln!("no active subscription, skipping");
        return;
    };
    // Selecting the subscription that is already active changes nothing.
    api.login_and_account_api()
        .select_subscription(&subscription_id)
        .await
        .expect("select subscription");
    // the response of select_subscription does not repeat the active subscription, so read it back
    let account = api.login_and_account_api().get_account_info(Some(true)).await.expect("account info");
    assert_eq!(account.active_subscription_id.flatten().as_deref(), Some(subscription_id.as_str()));
}
