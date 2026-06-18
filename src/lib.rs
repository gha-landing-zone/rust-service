use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

/// Builds the application router. Kept separate from `main` so integration
/// tests (and the shared composite action) can spin this up directly
/// without depending on a fixed port or process lifecycle.
pub fn app() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .fallback(not_found)
}

async fn root() -> &'static str {
    "Hello, World!"
}

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

async fn not_found() -> (axum::http::StatusCode, &'static str) {
    (axum::http::StatusCode::NOT_FOUND, "Not found")
}
