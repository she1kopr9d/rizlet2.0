use axum::{
    routing::get,
    Json,
    Router,
};
use serde::Serialize;

#[derive(Serialize)]
struct ApiResponse {
    message: String,
    status: String,
}

async fn health_check() -> Json<ApiResponse> {
    Json(ApiResponse {
        message: "Backend is running!".to_string(),
        status: "ok".to_string(),
    })
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(health_check));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000")
        .await
        .expect("Failed to bind address");

    println!("Backend running on port 8000");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}