mod catalog;
mod client;
mod export;
mod mcp;
mod studio;
mod styles;
mod tools;
mod views;

use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use catalog::{CatalogQuery, CatalogStore};
use serde::Deserialize;
use serde_json::json;
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::compression::CompressionLayer;

const CATALOG_JSON: &str = include_str!("../data/catalog.json");

#[derive(Clone)]
struct AppState {
    store: Arc<CatalogStore>,
}

fn resolve_lang(q: &CatalogQuery) -> &'static str {
    if q.lang.as_deref() == Some("pt") {
        "pt"
    } else {
        "en"
    }
}

fn sanitize_return_to(raw: Option<&str>) -> String {
    match raw {
        Some(s)
            if s.len() <= 2000
                && s.starts_with('/')
                && !s.starts_with("//")
                && !s.contains('\\')
                && !s.chars().any(char::is_control) =>
        {
            s.to_string()
        }
        _ => "/library".to_string(),
    }
}

fn valid_email(email: &str) -> bool {
    let e = email.trim().to_lowercase();
    if e.is_empty() || e.len() > 254 || e.contains("..") || e.contains(".@") || e.starts_with('.') {
        return false;
    }
    let Some((local, domain)) = e.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && local.len() <= 64
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains('@')
        && !e.chars().any(char::is_whitespace)
}

#[derive(Debug, Deserialize)]
struct ContactPayload {
    name: String,
    email: String,
    topic: String,
    message: String,
}

async fn home_handler(State(state): State<AppState>, Query(query): Query<CatalogQuery>) -> Response {
    let lang = resolve_lang(&query);
    let rocks_hero = query.hero.as_deref() == Some("rocks");
    let page_data = state.store.query(&query, true);
    let mosaic_urls: Vec<String> = state
        .store
        .items
        .iter()
        .filter_map(|i| i.image_url().map(ToString::to_string))
        .take(12)
        .collect();
    let html = views::render_home(
        &state.store.stats(),
        &page_data,
        &state.store.explore_links(),
        &mosaic_urls,
        lang,
        rocks_hero,
    );
    Html(html).into_response()
}

async fn library_handler(
    State(state): State<AppState>,
    Query(query): Query<CatalogQuery>,
) -> Response {
    let lang = resolve_lang(&query);
    let page_data = state.store.query(&query, false);
    let html = views::render_library(
        &state.store.stats(),
        &page_data,
        &state.store.explore_links(),
        lang,
    );
    Html(html).into_response()
}

async fn liked_handler(State(state): State<AppState>, Query(query): Query<CatalogQuery>) -> Response {
    let lang = resolve_lang(&query);
    let html = views::render_liked(&state.store.stats(), &state.store.explore_links(), lang);
    Html(html).into_response()
}

async fn pricing_handler(
    State(state): State<AppState>,
    Query(query): Query<CatalogQuery>,
) -> Response {
    let lang = resolve_lang(&query);
    let html = views::render_pricing(&state.store.stats(), &state.store.explore_links(), lang);
    Html(html).into_response()
}

async fn contact_handler(
    State(state): State<AppState>,
    Query(query): Query<CatalogQuery>,
) -> Response {
    let lang = resolve_lang(&query);
    let html = views::render_contact(&state.store.explore_links(), lang);
    Html(html).into_response()
}

async fn terms_handler(State(state): State<AppState>, Query(query): Query<CatalogQuery>) -> Response {
    let lang = resolve_lang(&query);
    let html = views::render_legal("terms", &state.store.explore_links(), lang);
    Html(html).into_response()
}

async fn privacy_handler(
    State(state): State<AppState>,
    Query(query): Query<CatalogQuery>,
) -> Response {
    let lang = resolve_lang(&query);
    let html = views::render_legal("privacy", &state.store.explore_links(), lang);
    Html(html).into_response()
}

async fn detail_handler(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(query): Query<CatalogQuery>,
) -> Response {
    let lang = resolve_lang(&query);
    let Some(item) = state.store.get_by_slug(&slug) else {
        let html = views::render_not_found(state.store.items.len(), &state.store.explore_links(), lang);
        return (StatusCode::NOT_FOUND, Html(html)).into_response();
    };
    let related = state.store.related(item, 8);
    let return_to = sanitize_return_to(query.from.as_deref());

    let html = views::render_detail(item, &related, &state.store.explore_links(), &return_to, lang);
    Html(html).into_response()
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
        "description": item.description,
        "type": item.item_type,
        "category": item.category,
        "access": item.access,
        "accent": item.accent,
        "bgTone": item.bg_tone,
        "surfaceTone": item.surface_tone,
        "headingFont": item.heading_font,
        "bodyFont": item.body_font,
        "prompt": item.prompt,
        "promptScore": item.prompt_score,
        "promptVerified": item.prompt_verified,
        "promptHash": item.prompt_hash,
        "visualVerified": item.visual_verified,
        "visualScore": item.visual_score,
        "visualNotes": item.visual_notes,
    }))
    .into_response()
}

#[derive(Deserialize)]
struct RestyleQuery {
    slug: Option<String>,
    lang: Option<String>,
}

async fn restyle_handler(State(state): State<AppState>, Query(q): Query<RestyleQuery>) -> Response {
    let lang = if q.lang.as_deref() == Some("pt") { "pt" } else { "en" };
    Html(studio::render_restyle(&state.store, q.slug.as_deref(), &state.store.explore_links(), lang)).into_response()
}

async fn backgrounds_handler(State(state): State<AppState>, Query(q): Query<CatalogQuery>) -> Response {
    Html(studio::render_backgrounds(&state.store.explore_links(), resolve_lang(&q))).into_response()
}

async fn mcp_hub_handler(State(state): State<AppState>, Query(q): Query<CatalogQuery>) -> Response {
    Html(studio::render_mcp_hub(&state.store.stats(), &state.store.explore_links(), resolve_lang(&q))).into_response()
}

async fn studio_3d_handler(State(state): State<AppState>, Query(q): Query<CatalogQuery>) -> Response {
    Html(studio::render_3d_studio(&state.store.explore_links(), resolve_lang(&q))).into_response()
}

async fn tools_handler(State(state): State<AppState>, Query(q): Query<CatalogQuery>) -> Response {
    Html(tools::render_tools_hub(&state.store.explore_links(), resolve_lang(&q))).into_response()
}

async fn tools_script_handler() -> Response {
    (
        [
            (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        tools::TOOLS_JS,
    )
        .into_response()
}

async fn api_design_md(State(state): State<AppState>, Path(slug): Path<String>) -> Response {
    let Some(item) = state.store.get_by_slug(&slug) else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };
    let doc = studio::render_design_md(item);
    let filename = format!("{}-DESIGN.md", item.id);
    (
        [
            (header::CONTENT_TYPE, "text/markdown; charset=utf-8".to_string()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{filename}\"")),
        ],
        doc,
    )
        .into_response()
}

async fn studio_script_handler() -> Response {
    (
        [
            (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        studio::STUDIO_JS,
    )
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

async fn api_contact(Json(payload): Json<ContactPayload>) -> Response {
    let name = payload.name.trim();
    let email = payload.email.trim();
    let topic = payload.topic.trim();
    let message = payload.message.trim();
    let allowed_topics = [
        "account",
        "billing",
        "library",
        "technical",
        "partnership",
        "feedback",
        "other",
    ];

    if name.is_empty() || name.chars().count() > 100 {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "field": "name", "error": "Please enter a name (1–100 chars)." })),
        )
            .into_response();
    }
    if !valid_email(email) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "field": "email", "error": "Please enter a valid email address." })),
        )
            .into_response();
    }
    if !allowed_topics.contains(&topic) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "field": "topic", "error": "Please select a valid topic." })),
        )
            .into_response();
    }
    if message.is_empty() || message.chars().count() > 4000 {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "field": "message", "error": "Please enter a message (1–4000 chars)." })),
        )
            .into_response();
    }

    Json(json!({
        "ok": true,
        "topic": topic,
        "message": "Message validated and received locally. Thank you for reaching out!"
    }))
    .into_response()
}

async fn styles_handler() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        styles::STYLES_CSS,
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
            (header::CACHE_CONTROL, "no-cache"),
        ],
        client::APP_JS,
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
        "verifiedPrompts": state.store.all_verified_count(),
        "visuallyVerifiedPrompts": state.store.all_visual_verified_count(),
        "mcpSupported": true,
    }))
    .into_response()
}

fn build_app(store: Arc<CatalogStore>) -> Router {
    let state = AppState { store };
    Router::new()
        .route("/", get(home_handler))
        .route("/library", get(library_handler))
        .route("/liked", get(liked_handler))
        .route("/pricing", get(pricing_handler))
        .route("/contact", get(contact_handler))
        .route("/terms", get(terms_handler))
        .route("/privacy", get(privacy_handler))
        .route("/restyle", get(restyle_handler))
        .route("/tools", get(tools_handler))
        .route("/backgrounds", get(backgrounds_handler))
        .route("/mcp", get(mcp_hub_handler))
        .route("/3d-studio", get(studio_3d_handler))
        .route("/templates/:slug", get(detail_handler))
        .route("/api/catalog", get(api_catalog))
        .route("/api/items/:slug/prompt", get(api_prompt))
        .route("/api/items/:slug/design-md", get(api_design_md))
        .route("/api/items/:slug/download", get(api_download))
        .route("/api/contact", post(api_contact))
        .route("/static/styles.css", get(styles_handler))
        .route("/static/app.js", get(script_handler))
        .route("/static/studio.js", get(studio_script_handler))
        .route("/static/tools.js", get(tools_script_handler))
        .route("/health", get(health_handler))
        .layer(CompressionLayer::new())
        .with_state(state)
}

#[tokio::main]
async fn main() {
    let store = Arc::new(
        CatalogStore::from_json_str(CATALOG_JSON).expect("failed to load embedded catalog.json"),
    );

    let args: Vec<String> = std::env::args().collect();

    // Built-in stdio MCP server mode: `vantyx --mcp`
    if args.iter().any(|arg| arg == "--mcp") {
        if let Err(err) = mcp::run_stdio_server(&store) {
            eprintln!("MCP server error: {err}");
            std::process::exit(1);
        }
        return;
    }

    // Static site export mode for GitHub Pages / CDN: `vantyx --export-static <out_dir>`
    if let Some(pos) = args.iter().position(|arg| arg == "--export-static") {
        let out_dir = args
            .get(pos + 1)
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("_site"));
        let base_path = std::env::var("BASE_PATH").unwrap_or_default();
        if let Err(err) = export::export_static_site(&store, &out_dir, &base_path) {
            eprintln!("Static export error: {err}");
            std::process::exit(1);
        }
        println!(
            "Exported static Vantyx site ({} designs, base='{}') to {}",
            store.items.len(),
            export::normalize_base_path(&base_path),
            out_dir.display()
        );
        return;
    }

    let stats = store.stats();
    let app = build_app(store);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4188);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    println!(
        "Vantyx 100% Rust server running at http://{addr} ({} designs, {}/{} verified prompts, MCP: --mcp)",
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
            "/?hero=rocks",
            "/?lang=pt",
            "/library",
            "/library?lang=pt&type=Component",
            "/liked",
            "/pricing",
            "/contact",
            "/terms",
            "/privacy",
            "/templates/midway-mall",
            "/templates/midway-mall?from=%2Flibrary%3Faccess%3DPremium",
            "/templates/liquid-button",
            "/api/catalog?page=1",
            "/api/items/midway-mall/prompt",
            "/api/items/midway-mall/download",
            "/static/styles.css",
            "/static/app.js",
            "/static/studio.js",
            "/static/tools.js",
            "/tools",
            "/restyle",
            "/backgrounds",
            "/mcp",
            "/3d-studio",
            "/api/items/midway-mall/design-md",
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

    #[tokio::test]
    async fn contact_api_validates_payload() {
        let app = test_app();
        let bad = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/contact")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        r#"{"name":"","email":"bad","topic":"library","message":"hi"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad.status(), StatusCode::BAD_REQUEST);

        let ok = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/contact")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        r#"{"name":"Alex","email":"alex@example.com","topic":"feedback","message":"Love this library!"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok.status(), StatusCode::OK);
    }
}
