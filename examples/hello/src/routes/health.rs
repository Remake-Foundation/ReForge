use reforge::prelude::*;

pub async fn check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "service": "hello",
        "version": env!("CARGO_PKG_VERSION")
    }))
}
