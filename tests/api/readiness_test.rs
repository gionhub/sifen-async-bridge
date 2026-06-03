use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::Value;
use sifen_async_bridge::{
    app::{build_router, AppState},
    config::AppConfig,
    infrastructure::db::pool::create_lazy_pg_pool,
};
use tower::ServiceExt;

#[tokio::test]
async fn ready_returns_503_when_postgresql_is_unavailable() {
    let config = AppConfig::for_tests(
        "postgres://postgres:postgres@127.0.0.1:1/sifen-async-bridge-test?connect_timeout=1",
    );
    let pool = create_lazy_pg_pool(&config.database_url).expect("pool lazy valido");
    let app = build_router(AppState::new(pool, config));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/ready")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json["error"]["code"], "DATABASE_UNAVAILABLE");
    assert!(json["error"]["traceId"]
        .as_str()
        .is_some_and(|value| !value.is_empty()));
    assert!(!String::from_utf8_lossy(&body).contains("postgres://"));
}
