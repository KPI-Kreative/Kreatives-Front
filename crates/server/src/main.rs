use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde_json::json;
use serde_json::Value;
use std::sync::Arc;
use std::path::PathBuf;
use tower_http::services::ServeDir;
use tracing::info;

use kreatives_app::data_loader;

#[derive(Clone)]
pub struct AppState {
    pub root: PathBuf,
}

fn get_project_root() -> PathBuf {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    // Go up from crates/server to the project root
    PathBuf::from(manifest_dir)
        .parent()
        .expect("Failed to get parent directory")
        .parent()
        .expect("Failed to get project root")
        .to_path_buf()
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    info!("Starting Kreatives server");

    let root = get_project_root();
    info!("Project root: {:?}", root);

    let state = AppState {
        root: root.clone(),
    };

    let images_dir = ServeDir::new(root.join("public/images"));
    let js_dir = ServeDir::new(root.join("public/js"));
    let fonts_dir = ServeDir::new(root.join("public/fonts"));
    let style_dir = ServeDir::new(root.join("style"));
    let data_dir = ServeDir::new(root.join("data"));

    let app = Router::new()
        .route("/", get(index))
        .route("/:lang", get(index_with_lang))
        .route("/products", get(products))
        .route("/:lang/products", get(products_with_lang))
        .route("/demo", get(demo))
        .route("/:lang/demo", get(demo_with_lang))
        .route("/blog", get(blog))
        .route("/blog/:slug", get(blog_post))
        .route("/:lang/blog", get(blog_with_lang))
        .route("/:lang/blog/:slug", get(blog_post_with_lang))
        .route("/about", get(about))
        .route("/:lang/about", get(about_with_lang))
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
        .route("/favicon.ico", get(favicon))
        .route("/health", get(health_check))
        .route("/api/blog-posts", get(get_blog_posts))
        .route("/api/data/:path", get(get_data))
        .nest_service("/images", images_dir)
        .nest_service("/js", js_dir)
        .nest_service("/fonts", fonts_dir)
        .nest_service("/style", style_dir)
        .nest_service("/data", data_dir)
        .nest_service("/assets", ServeDir::new(root.join("public")))
        .with_state(Arc::new(state));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind to port 3000");

    info!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .expect("Server error");
}

async fn index(state: axum::extract::State<Arc<AppState>>) -> impl IntoResponse {
    serve_html(&state.root, "frontend/dist/index.html", "index.html")
}

async fn index_with_lang(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    axum::extract::Path(lang): axum::extract::Path<String>,
) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/index.html", lang);
    serve_html(&state.root, &path, "index.html")
}

async fn products(state: axum::extract::State<Arc<AppState>>) -> impl IntoResponse {
    serve_html(&state.root, "frontend/dist/products.html", "products.html")
}

async fn products_with_lang(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    axum::extract::Path(lang): axum::extract::Path<String>,
) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/products.html", lang);
    serve_html(&state.root, &path, "products.html")
}

async fn demo(state: axum::extract::State<Arc<AppState>>) -> impl IntoResponse {
    serve_html(&state.root, "frontend/dist/demo.html", "demo.html")
}

async fn demo_with_lang(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    axum::extract::Path(lang): axum::extract::Path<String>,
) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/demo.html", lang);
    serve_html(&state.root, &path, "demo.html")
}

async fn blog(state: axum::extract::State<Arc<AppState>>) -> impl IntoResponse {
    serve_html(&state.root, "frontend/dist/blog.html", "blog.html")
}

async fn blog_post(state: axum::extract::State<Arc<AppState>>) -> impl IntoResponse {
    serve_html(&state.root, "frontend/dist/blog.html", "blog.html")
}

async fn blog_with_lang(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    axum::extract::Path(lang): axum::extract::Path<String>,
) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/blog.html", lang);
    serve_html(&state.root, &path, "blog.html")
}

async fn blog_post_with_lang(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    axum::extract::Path((lang, _slug)): axum::extract::Path<(String, String)>,
) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/blog.html", lang);
    serve_html(&state.root, &path, "blog.html")
}

async fn about(state: axum::extract::State<Arc<AppState>>) -> impl IntoResponse {
    serve_html(&state.root, "frontend/dist/about.html", "about.html")
}

async fn about_with_lang(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    axum::extract::Path(lang): axum::extract::Path<String>,
) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/about.html", lang);
    serve_html(&state.root, &path, "about.html")
}

async fn extensions(state: axum::extract::State<Arc<AppState>>) -> impl IntoResponse {
    serve_html(&state.root, "frontend/dist/extensions.html", "extensions.html")
}

async fn extensions_with_lang(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    axum::extract::Path(lang): axum::extract::Path<String>,
) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/extensions.html", lang);
    serve_html(&state.root, &path, "extensions.html")
}

async fn mobile_apps(state: axum::extract::State<Arc<AppState>>) -> impl IntoResponse {
    serve_html(&state.root, "frontend/dist/mobile-apps.html", "mobile-apps.html")
}

async fn mobile_apps_with_lang(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    axum::extract::Path(lang): axum::extract::Path<String>,
) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/mobile-apps.html", lang);
    serve_html(&state.root, &path, "mobile-apps.html")
}

async fn data_analytics(state: axum::extract::State<Arc<AppState>>) -> impl IntoResponse {
    serve_html(&state.root, "frontend/dist/data-analytics.html", "data-analytics.html")
}

async fn data_analytics_with_lang(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    axum::extract::Path(lang): axum::extract::Path<String>,
) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/data-analytics.html", lang);
    serve_html(&state.root, &path, "data-analytics.html")
}

async fn sample_contract(state: axum::extract::State<Arc<AppState>>) -> impl IntoResponse {
    serve_html(&state.root, "frontend/dist/sample-contract.html", "sample-contract.html")
}

async fn sample_contract_with_lang(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    axum::extract::Path(lang): axum::extract::Path<String>,
) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/sample-contract.html", lang);
    serve_html(&state.root, &path, "sample-contract.html")
}

async fn sample_contract_pdf(state: axum::extract::State<Arc<AppState>>) -> impl IntoResponse {
    serve_html(&state.root, "frontend/dist/sample-contract-pdf.html", "sample-contract-pdf.html")
}

async fn sample_contract_pdf_with_lang(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    axum::extract::Path(lang): axum::extract::Path<String>,
) -> impl IntoResponse {
    let path = format!("frontend/dist/{}/sample-contract-pdf.html", lang);
    serve_html(&state.root, &path, "sample-contract-pdf.html")
}

async fn favicon(state: axum::extract::State<Arc<AppState>>) -> impl IntoResponse {
    let full_path = state.root.join("public").join("images").join("logo3.png");
    match std::fs::read(&full_path) {
        Ok(bytes) => (
            StatusCode::OK,
            [(axum::http::header::CONTENT_TYPE, "image/png")],
            bytes,
        )
            .into_response(),
        Err(e) => {
            info!("Error loading favicon: {}", e);
            (StatusCode::NOT_FOUND, "favicon not found").into_response()
        }
    }
}

fn serve_html(root: &PathBuf, path: &str, name: &str) -> Response {
    // Convert forward slashes to backslashes on Windows for proper path joining
    let normalized_path = path.replace("/", std::path::MAIN_SEPARATOR_STR);
    let full_path = root.join(&normalized_path);
    info!("Attempting to load: {:?}", full_path);
    
    match std::fs::read(&full_path) {
        Ok(bytes) => {
            // Decode UTF-8, replacing invalid sequences
            let mut content = String::from_utf8_lossy(&bytes).into_owned();
            let favicon_link =
                r#"<link rel="icon" type="image/png" href="/assets/logo3.png" />"#;
            content = content
                .replace("� 2026", "&copy; 2026")
                .replace("Â© 2026", "&copy; 2026")
                .replace("© 2026", "&copy; 2026");
            if !content.contains("rel=\"icon\"") {
                if content.contains("</head>") {
                    content = content.replace(
                        "</head>",
                        &format!("    {favicon_link}\n</head>"),
                    );
                } else {
                    content.push_str(favicon_link);
                }
            }
            (
                StatusCode::OK,
                [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
                content,
            )
                .into_response()
        }
        Err(e) => {
            info!("Error loading {}: {}", name, e);
            (
                StatusCode::NOT_FOUND,
                format!("{name} not found"),
            )
            .into_response()
        }
            .into_response(),
    }
}

async fn get_blog_posts(state: axum::extract::State<Arc<AppState>>) -> Result<Json<Value>, ApiError> {
    let data_path = state.root.join("data/json/blog-posts.json");
    match data_loader::load_data(data_path.to_str().unwrap()) {
        Ok(data) => Ok(Json(data)),
        Err(e) => {
            eprintln!("Error loading blog posts: {}", e);
            Err(ApiError::NotFound)
        }
    }
}

async fn get_data(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    axum::extract::Path(path): axum::extract::Path<String>,
) -> Result<Json<Value>, ApiError> {
    let data_path = state.root.join("data").join(&path);
    
    match data_loader::load_data(data_path.to_str().unwrap()) {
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
