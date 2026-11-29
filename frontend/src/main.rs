use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde_json::json;
use serde_json::Value;
use std::sync::Arc;
use tower_http::compression::CompressionLayer;
use tower_http::services::ServeDir;
use tracing::info;

use kreatives_frontend::data_loader;

#[derive(Clone)]
pub struct AppState {
    // Add any shared state here
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    info!("Starting Kreatives server");

    let state = AppState {};

    let serve_dir = ServeDir::new("frontend/dist/assets");
    let data_dir = ServeDir::new("data");

    let app = Router::new()
        .route("/", get(index))
        .route("/:lang", get(index_with_lang))
        .route("/about", get(about))
        .route("/:lang/about", get(about_with_lang))
        .route("/products", get(products))
        .route("/:lang/products", get(products_with_lang))
        .route("/demo", get(demo))
        .route("/:lang/demo", get(demo_with_lang))
        .route("/blog", get(blog))
        .route("/:lang/blog", get(blog_with_lang))
        .route("/extensions", get(extensions))
        .route("/:lang/extensions", get(extensions_with_lang))
        .route("/mobile-apps", get(mobile_apps))
        .route("/:lang/mobile-apps", get(mobile_apps_with_lang))
        .route("/data-analytics", get(data_analytics))
        .route("/:lang/data-analytics", get(data_analytics_with_lang))
        .route("/sample-contract", get(sample_contract))
        .route("/:lang/sample-contract", get(sample_contract_with_lang))
        .route("/sample-contract-pdf", get(sample_contract_pdf))
        .route("/:lang/sample-contract-pdf", get(sample_contract_pdf_with_lang))
        .route("/health", get(health_check))
        .route("/api/data/:path", get(get_data))
        .nest_service("/assets", serve_dir)
        .nest_service("/data", data_dir)
        .layer(CompressionLayer::new())
        .with_state(Arc::new(state));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind to port 3000");

    info!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .expect("Server error");
}

async fn index() -> impl IntoResponse {
    serve_html("frontend/dist/index.html", "index.html")
}

async fn index_with_lang(axum::extract::Path(lang): axum::extract::Path<String>) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/index.html", lang);
    serve_html(&path, "index.html")
}

async fn about() -> impl IntoResponse {
    serve_html("frontend/dist/about.html", "about.html")
}

async fn about_with_lang(axum::extract::Path(lang): axum::extract::Path<String>) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/about.html", lang);
    serve_html(&path, "about.html")
}

async fn products() -> impl IntoResponse {
    serve_html("frontend/dist/products.html", "products.html")
}

async fn products_with_lang(axum::extract::Path(lang): axum::extract::Path<String>) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/products.html", lang);
    serve_html(&path, "products.html")
}

async fn demo() -> impl IntoResponse {
    serve_html("frontend/dist/demo.html", "demo.html")
}

async fn demo_with_lang(axum::extract::Path(lang): axum::extract::Path<String>) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/demo.html", lang);
    serve_html(&path, "demo.html")
}

async fn blog() -> impl IntoResponse {
    serve_html("frontend/dist/blog.html", "blog.html")
}

async fn blog_with_lang(axum::extract::Path(lang): axum::extract::Path<String>) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/blog.html", lang);
    serve_html(&path, "blog.html")
}

async fn extensions() -> impl IntoResponse {
    serve_html("frontend/dist/extensions.html", "extensions.html")
}

async fn extensions_with_lang(axum::extract::Path(lang): axum::extract::Path<String>) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/extensions.html", lang);
    serve_html(&path, "extensions.html")
}

async fn mobile_apps() -> impl IntoResponse {
    serve_html("frontend/dist/mobile-apps.html", "mobile-apps.html")
}

async fn mobile_apps_with_lang(axum::extract::Path(lang): axum::extract::Path<String>) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/mobile-apps.html", lang);
    serve_html(&path, "mobile-apps.html")
}

async fn data_analytics() -> impl IntoResponse {
    serve_html("frontend/dist/data-analytics.html", "data-analytics.html")
}

async fn data_analytics_with_lang(axum::extract::Path(lang): axum::extract::Path<String>) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/data-analytics.html", lang);
    serve_html(&path, "data-analytics.html")
}

async fn sample_contract() -> impl IntoResponse {
    serve_html("frontend/dist/sample-contract.html", "sample-contract.html")
}

async fn sample_contract_with_lang(axum::extract::Path(lang): axum::extract::Path<String>) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/sample-contract.html", lang);
    serve_html(&path, "sample-contract.html")
}

async fn sample_contract_pdf() -> impl IntoResponse {
    serve_html("frontend/dist/sample-contract-pdf.html", "sample-contract-pdf.html")
}

async fn sample_contract_pdf_with_lang(axum::extract::Path(lang): axum::extract::Path<String>) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/sample-contract-pdf.html", lang);
    serve_html(&path, "sample-contract-pdf.html")
}

fn serve_html(path: &str, name: &str) -> Response {
    match std::fs::read_to_string(path) {
        Ok(content) => (
            StatusCode::OK,
            [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
            content,
        )
            .into_response(),
        Err(_) => (
            StatusCode::NOT_FOUND,
            format!("{name} not found"),
        )
            .into_response(),
    }
}

async fn get_data(
    axum::extract::Path(path): axum::extract::Path<String>,
) -> Result<Json<Value>, ApiError> {
    let data_path = format!("./data/{}", path);
    
    match data_loader::load_data(&data_path) {
        Ok(data) => Ok(Json(data)),
        Err(e) => {
            eprintln!("Error loading data: {}", e);
            Err(ApiError::NotFound)
        }
    }
}

async fn health_check() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

pub enum ApiError {
    NotFound,
    InternalError,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::NotFound => (StatusCode::NOT_FOUND, "Data not found").into_response(),
            ApiError::InternalError => {
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error").into_response()
            }
        }
    }
}
