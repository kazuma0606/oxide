// tests/api_integration_test.rs
// API エンドポイントの結合テスト
// Phase 1.6.4

use axum::Router;
use dotenvy::dotenv;
use oxide_core::infrastructure::di::container::DIContainer;
use oxide_core::presentation::router::app_router::create_app_router;
use oxide_core::shared::config::DiscordConfig;
use reqwest::StatusCode;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

type TestAddr = std::net::SocketAddr;

async fn spawn_test_server(app: Router) -> TestAddr {
    use tokio::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app.into_make_service())
            .await
            .unwrap();
    });
    addr
}

fn init_env() {
    let _ = dotenv();
    unsafe {
        std::env::set_var("TEST_MODE", "1");
    }
}

fn dummy_discord_config() -> Arc<DiscordConfig> {
    Arc::new(DiscordConfig {
        webhook_url: String::new(),
        server_name: "test-server".to_string(),
        enabled: false,
        timeout: Duration::from_secs(1),
    })
}

async fn get_auth_token(addr: &TestAddr) -> String {
    let client = reqwest::Client::new();
    let res = client
        .post(&format!("http://{}/api/auth/login", addr))
        .json(&json!({"username": "auth_user", "password": "auth_password"}))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body: serde_json::Value = res.json().await.unwrap();
    body["access_token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn test_post_users() {
    init_env();
    let di = DIContainer::new();
    let user_controller = di.build_user_controller().unwrap();
    let app = create_app_router(user_controller, dummy_discord_config());
    let addr = spawn_test_server(app).await;
    let token = get_auth_token(&addr).await;
    let client = reqwest::Client::new();
    let res = client
        .post(&format!("http://{}/api/users", addr))
        .bearer_auth(&token)
        .json(&json!({
            "email": "api_test@example.com",
            "name": "API Test User",
            "password": "Password123!"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body: serde_json::Value = res.json().await.unwrap();
    assert!(body["data"]["id"].is_string());
}

#[tokio::test]
async fn test_get_user() {
    init_env();
    let di = DIContainer::new();
    let user_controller = di.build_user_controller().unwrap();
    let app = create_app_router(user_controller, dummy_discord_config());
    let addr = spawn_test_server(app).await;
    let token = get_auth_token(&addr).await;
    let client = reqwest::Client::new();

    // 1. ユーザー作成
    let create_res = client
        .post(&format!("http://{}/api/users", addr))
        .bearer_auth(&token)
        .json(&json!({
            "email": "get_test@example.com",
            "name": "Get Test User",
            "password": "Password123!"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let create_body: serde_json::Value = create_res.json().await.unwrap();
    let user_id = create_body["data"]["id"].as_str().unwrap();

    // 2. ユーザー取得（認証不要）
    let get_res = client
        .get(&format!("http://{}/api/users/{}", addr, user_id))
        .send()
        .await
        .unwrap();
    assert_eq!(get_res.status(), StatusCode::OK);
    let get_body: serde_json::Value = get_res.json().await.unwrap();
    assert_eq!(get_body["data"]["id"], user_id);
    assert_eq!(get_body["data"]["email"], "get_test@example.com");
}

#[tokio::test]
async fn test_put_user() {
    init_env();
    let di = DIContainer::new();
    let user_controller = di.build_user_controller().unwrap();
    let app = create_app_router(user_controller, dummy_discord_config());
    let addr = spawn_test_server(app).await;
    let token = get_auth_token(&addr).await;
    let client = reqwest::Client::new();

    // 1. ユーザー作成
    let create_res = client
        .post(&format!("http://{}/api/users", addr))
        .bearer_auth(&token)
        .json(&json!({
            "email": "put_test@example.com",
            "name": "Put Test User",
            "password": "Password123!"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let create_body: serde_json::Value = create_res.json().await.unwrap();
    let user_id = create_body["data"]["id"].as_str().unwrap();

    // 2. ユーザー更新（name, phone, birth_date のみ更新可能。email/password は変更不可）
    let put_res = client
        .put(&format!("http://{}/api/users/{}", addr, user_id))
        .bearer_auth(&token)
        .json(&json!({
            "name": "Updated Name",
            "phone": "+81-90-9999-8888",
            "birth_date": "1992-06-20"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(put_res.status(), StatusCode::OK);
    let put_body: serde_json::Value = put_res.json().await.unwrap();
    assert_eq!(put_body["data"]["email"], "put_test@example.com"); // email は変更されない
    assert_eq!(put_body["data"]["name"], "Updated Name");
    assert_eq!(put_body["data"]["phone"], "+81-90-9999-8888");
    assert_eq!(put_body["data"]["birth_date"], "1992-06-20");
}

#[tokio::test]
async fn test_delete_user() {
    init_env();
    let di = DIContainer::new();
    let user_controller = di.build_user_controller().unwrap();
    let app = create_app_router(user_controller, dummy_discord_config());
    let addr = spawn_test_server(app).await;
    let token = get_auth_token(&addr).await;
    let client = reqwest::Client::new();

    // 1. ユーザー作成
    let create_res = client
        .post(&format!("http://{}/api/users", addr))
        .bearer_auth(&token)
        .json(&json!({
            "email": "delete_test@example.com",
            "name": "Delete Test User",
            "password": "Password123!"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let create_body: serde_json::Value = create_res.json().await.unwrap();
    let user_id = create_body["data"]["id"].as_str().unwrap();

    // 2. ユーザー削除
    let delete_res = client
        .delete(&format!("http://{}/api/users/{}", addr, user_id))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(delete_res.status(), StatusCode::OK);

    // 3. 削除後は取得できない
    let get_res = client
        .get(&format!("http://{}/api/users/{}", addr, user_id))
        .send()
        .await
        .unwrap();
    assert_eq!(get_res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_post_auth_login() {
    init_env();
    let di = DIContainer::new();
    let user_controller = di.build_user_controller().unwrap();
    let app = create_app_router(user_controller, dummy_discord_config());
    let addr = spawn_test_server(app).await;
    let client = reqwest::Client::new();
    let res = client
        .post(&format!("http://{}/api/auth/login", addr))
        .json(&json!({"username": "auth_user", "password": "auth_password"}))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body: serde_json::Value = res.json().await.unwrap();
    assert!(body["access_token"].is_string());
}
