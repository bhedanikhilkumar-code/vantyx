mod catalog;

use askama::Template;
use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::get,
    Json, Router,
};
use catalog::{CatalogItem, CatalogPage, CatalogQuery, CatalogStats, CatalogStore};
use serde_json::json;
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::compression::CompressionLayer;

const CATALOG_JSON: &str = include_str!("../data/catalog.json");
const STYLES_CSS: &str = include_str!("../static/styles.css");
const APP_JS: &str = include_str!("../static/app.js");

#[derive(Clone)]
struct AppState {
    store: Arc<CatalogStore>,
}

#[derive(Template)]
#[template(path = "home.html")]
struct HomeTemplate {
    page_title: String,
    active_nav: &'static str,
    stats: CatalogStats,
    page_data: CatalogPage,
    explore_links: Vec<String>,
    mosaic_urls: Vec<String>,
    q_value: String,
    base_path: &'static str,
}

#[derive(Template)]
#[template(path = "library.html")]
struct LibraryTemplate {
    page_title: String,
    active_nav: &'static str,
    stats: CatalogStats,
    page_data: CatalogPage,
    explore_links: Vec<String>,
    q_value: String,
    base_path: &'static str,
}

#[derive(Template)]
#[template(path = "liked.html")]
struct LikedTemplate {
    page_title: String,
    active_nav: &'static str,
    stats: CatalogStats,
    explore_links: Vec<String>,
    q_value: String,
}

#[derive(Template)]
#[template(path = "detail.html")]
struct DetailTemplate {
    page_title: String,
    active_nav: &'static str,
    item: CatalogItem,
    related: Vec<CatalogItem>,
    explore_links: Vec<String>,
    return_to: String,
    q_value: String,
}

#[derive(Template)]
#[template(path = "not_found.html")]
struct NotFoundTemplate {
    page_title: String,
    active_nav: &'static str,
    total: usize,
    explore_links: Vec<String>,
    q_value: String,
}

fn render_template<T: Template>(tmpl: T) -> Response {
    match tmpl.render() {
        Ok(html) => Html(html).into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Template render error: {err}"),
        )
            .into_response(),
    }
}

async fn home_handler(State(state): State<AppState>, Query(query): Query<CatalogQuery>) -> Response {
    let page_data = state.store.query(&query, true);
    let mosaic_urls: Vec<String> = state
        .store
        .items
        .iter()
        .filter_map(|i| i.image_url().map(ToString::to_string))
        .take(12)
        .collect();
    let q_value = page_data.state.q.clone();
    render_template(HomeTemplate {
        page_title: "Vantyx | A better place to start".to_string(),
        active_nav: "home",
        stats: state.store.stats(),
        page_data,
        explore_links: state.store.explore_links(),
        mosaic_urls,
        q_value,
        base_path: "/",
    })
}

async fn library_handler(
    State(state): State<AppState>,
    Query(query): Query<CatalogQuery>,
) -> Response {
    let page_data = state.store.query(&query, false);
    let q_value = page_data.state.q.clone();
    render_template(LibraryTemplate {
        page_title: "Library | Vantyx".to_string(),
        active_nav: "library",
        stats: state.store.stats(),
        page_data,
        explore_links: state.store.explore_links(),
        q_value,
        base_path: "/library",
    })
}

async fn liked_handler(State(state): State<AppState>) -> Response {
    render_template(LikedTemplate {
        page_title: "Liked designs | Vantyx".to_string(),
        active_nav: "liked",
        stats: state.store.stats(),
        explore_links: state.store.explore_links(),
        q_value: String::new(),
    })
}

async fn detail_handler(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(query): Query<CatalogQuery>,
) -> Response {
    let Some(item) = state.store.get_by_slug(&slug) else {
        return (
            StatusCode::NOT_FOUND,
            render_template(NotFoundTemplate {
                page_title: "Not found | Vantyx".to_string(),
                active_nav: "library",
                total: state.store.items.len(),
                explore_links: state.store.explore_links(),
                q_value: String::new(),
            }),
        )
            .into_response();
    };
    let related = state.store.related(item, 10);
    let return_to = query
        .q
        .as_deref()
        .filter(|s| s.starts_with('/') && !s.starts_with("//"))
        .unwrap_or("/library")
        .to_string();

    render_template(DetailTemplate {
        page_title: format!("{} | Vantyx", item.title),
        active_nav: "library",
        item: item.clone(),
        related,
        explore_links: state.store.explore_links(),
        return_to,
        q_value: String::new(),
    })
}

async fn api_catalog(State(state): State<AppState>, Query(query): Query<CatalogQuery>) -> Response {
    let home = query.home.unwrap_or(0) == 1;
    let page_data = state.store.query(&query, home);
    Json(page_data).into_response()
}

async fn api_prompt(State(state): State<AppState>, Path(slug): Path<String>) -> Response {
    let Some(item) = state.store.get_by_slug(&slug) else {
        return (StatusCode::NOT_FOUND, Json(json!({ "error": "not_found" }))).into_response();
    };
    Json(json!({
        "id": item.id,
        "title": item.title,
        "type": item.item_type,
        "category": item.category,
        "access": item.access,
        "prompt": item.prompt,
        "promptScore": item.prompt_score,
        "promptVerified": item.prompt_verified,
        "promptHash": item.prompt_hash,
    }))
    .into_response()
}

async fn api_download(State(state): State<AppState>, Path(slug): Path<String>) -> Response {
    let Some(item) = state.store.get_by_slug(&slug) else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };
    let doc = state.store.format_download_document(item);
    let filename = format!("{}-prompt.txt", item.id);
    (
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{filename}\""),
            ),
        ],
        doc,
    )
        .into_response()
}

async fn styles_handler() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        STYLES_CSS,
    )
        .into_response()
}

async fn script_handler() -> Response {
    (
        [
            (
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            ),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        APP_JS,
    )
        .into_response()
}

async fn health_handler(State(state): State<AppState>) -> Response {
    let stats = state.store.stats();
    Json(json!({
        "status": "ok",
        "name": state.store.name,
        "version": state.store.version,
        "items": stats.total,
        "verifiedPrompts": stats.verified,
    }))
    .into_response()
}

fn build_app(store: Arc<CatalogStore>) -> Router {
    let state = AppState { store };
    Router::new()
        .route("/", get(home_handler))
        .route("/library", get(library_handler))
        .route("/liked", get(liked_handler))
        .route("/templates/:slug", get(detail_handler))
        .route("/api/catalog", get(api_catalog))
        .route("/api/items/:slug/prompt", get(api_prompt))
        .route("/api/items/:slug/download", get(api_download))
        .route("/static/styles.css", get(styles_handler))
        .route("/static/app.js", get(script_handler))
        .route("/health", get(health_handler))
        .layer(CompressionLayer::new())
        .with_state(state)
}

#[tokio::main]
async fn main() {
    let store = Arc::new(
        CatalogStore::from_json_str(CATALOG_JSON).expect("failed to load embedded catalog.json"),
    );
    let stats = store.stats();
    let app = build_app(store);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4188);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    println!(
        "Vantyx Rust SSR running at http://{addr} ({} designs, {}/{} verified prompts)",
        stats.total, stats.verified, stats.total
    );

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");
    axum::serve(listener, app)
        .await
        .expect("server exited unexpectedly");
}

#[cfg(test)]
mod route_tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn test_app() -> Router {
        let store = Arc::new(CatalogStore::from_json_str(CATALOG_JSON).unwrap());
        build_app(store)
    }

    #[tokio::test]
    async fn home_library_detail_and_api_return_200() {
        let app = test_app();

        for path in [
            "/",
            "/library",
            "/liked",
            "/templates/midway-mall",
            "/templates/liquid-button",
            "/api/catalog?page=1",
            "/api/items/midway-mall/prompt",
            "/api/items/midway-mall/download",
            "/static/styles.css",
            "/static/app.js",
            "/health",
        ] {
            let res = app
                .clone()
                .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK, "route failed: {path}");
            let body = res.into_body().collect().await.unwrap().to_bytes();
            assert!(!body.is_empty(), "empty body for {path}");
        }
    }

    #[tokio::test]
    async fn unknown_template_returns_404() {
        let app = test_app();
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/templates/does-not-exist-xyz")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn prompt_download_has_attachment_header() {
        let app = test_app();
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/api/items/drone-ax-724/download")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let disp = res
            .headers()
            .get(header::CONTENT_DISPOSITION)
            .unwrap()
            .to_str()
            .unwrap();
        assert!(disp.contains("drone-ax-724-prompt.txt"));
    }
}
