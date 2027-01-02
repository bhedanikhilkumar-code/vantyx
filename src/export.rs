use crate::catalog::{CatalogQuery, CatalogStore};
use crate::{client, studio, styles, tools, views};
use serde_json::{json, Value};
use std::fs;
use std::io;
use std::path::Path;

/// Normalizes a deployment base path (e.g. `"/vantyx/"` -> `"/vantyx"`, `"/"` -> `""`).
pub fn normalize_base_path(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        String::new()
    } else if trimmed.starts_with('/') {
        trimmed.to_string()
    } else {
        format!("/{trimmed}")
    }
}

/// Maps a dynamic route path (without base prefix) to a clean static GitHub Pages URL.
fn static_route_target(raw_path: &str) -> String {
    let (path_and_query, hash) = match raw_path.split_once('#') {
        Some((pq, h)) => (pq, format!("#{h}")),
        None => (raw_path, String::new()),
    };
    let (path, query) = match path_and_query.split_once('?') {
        Some((p, q)) => (p, format!("?{q}")),
        None => (path_and_query, String::new()),
    };

    if path == "/" && query == "?hero=rocks" {
        return format!("/rocks/{hash}");
    }
    if path == "/health" {
        return format!("/health.json{query}{hash}");
    }
    if let Some(rest) = path.strip_prefix("/api/items/") {
        if let Some(slug) = rest.strip_suffix("/download") {
            return format!("/api/items/{slug}/download.txt{hash}");
        }
        if let Some(slug) = rest.strip_suffix("/design-md") {
            return format!("/api/items/{slug}/design-md.md{hash}");
        }
        if let Some(slug) = rest.strip_suffix("/prompt") {
            return format!("/api/items/{slug}/prompt.json{hash}");
        }
    }

    let is_dir_route = matches!(
        path,
        "/library"
            | "/liked"
            | "/pricing"
            | "/contact"
            | "/terms"
            | "/privacy"
            | "/restyle"
            | "/tools"
            | "/backgrounds"
            | "/mcp"
            | "/3d-studio"
    ) || (path.starts_with("/templates/") && !path.ends_with('/'));

    if is_dir_route {
        format!("{path}/{query}{hash}")
    } else {
        format!("{path}{query}{hash}")
    }
}

/// Rewrites root-relative HTML attributes (`href`, `src`, `action`, `data-base-path`)
/// for static hosting under `base_path` (e.g. `"/vantyx"`).
pub fn rewrite_html_for_static(html: &str, base_path: &str) -> String {
    let base = normalize_base_path(base_path);
    let mut out = String::with_capacity(html.len() + 512);
    let bytes = html.as_bytes();
    let attrs = [
        "href=\"/",
        "src=\"/",
        "action=\"/",
        "data-base-path=\"/",
    ];

    let mut i = 0;
    while i < bytes.len() {
        let mut matched_attr = None;
        for attr in attrs {
            if html[i..].starts_with(attr) {
                matched_attr = Some(attr);
                break;
            }
        }
        if let Some(attr) = matched_attr {
            let val_start = i + attr.len() - 1; // points to leading '/'
            // Leave protocol-relative URLs (//...) untouched.
            if val_start + 1 < bytes.len() && bytes[val_start + 1] == b'/' {
                out.push_str(attr);
                i = val_start + 1;
                continue;
            }
            if let Some(rel_end) = html[val_start..].find('"') {
                let raw_val = &html[val_start..val_start + rel_end];
                let mapped = static_route_target(raw_val);
                let attr_prefix = &attr[..attr.len() - 1]; // without leading '/'
                out.push_str(attr_prefix);
                out.push_str(&base);
                out.push_str(&mapped);
                out.push('"');
                i = val_start + rel_end + 1;
                continue;
            }
        }
        if let Some(ch) = html[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn write_file(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)
}

fn static_client_shim(base: &str) -> String {
    let base_json = serde_json::to_string(base).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r####"(() => {{
  const VX_BASE = {base_json};
  window.__VANTYX_BASE__ = VX_BASE;
  window.__VANTYX_STATIC__ = true;

  const PAGE_SIZE = 20;
  let indexPromise = null;

  function foldText(s) {{
    return String(s || "")
      .normalize("NFD")
      .replace(/[\u0300-\u036f]/g, "")
      .toLowerCase();
  }}

  function loadIndex() {{
    if (!indexPromise) {{
      indexPromise = fetch(VX_BASE + "/api/catalog-index.json", {{ cache: "force-cache" }})
        .then((r) => {{
          if (!r.ok) throw new Error("catalog index unavailable");
          return r.json();
        }});
    }}
    return indexPromise;
  }}

  window.__VANTYX_FETCH_CATALOG__ = async (qs, isHome) => {{
    const idx = await loadIndex();
    const params = new URLSearchParams(qs || "");
    const rawQ = String(params.get("q") || "").normalize("NFC").replace(/[\u0000-\u001f\u007f]/g, " ").replace(/\s+/g, " ").trim().slice(0, 120);
    const tRaw = params.get("type");
    const itemType = tRaw === "Template" || tRaw === "Component" ? tRaw : "All";
    const aRaw = params.get("access");
    const access = aRaw === "Free" || aRaw === "Premium" ? aRaw : "All";
    const sRaw = params.get("sort");
    const sort = sRaw === "Recent" || sRaw === "Popular" ? sRaw : "Featured";
    const cRaw = params.get("category");
    const category = cRaw && cRaw.length <= 60 && !/[<>\x00-\x1f\x7f]/.test(cRaw) ? cRaw : "All designs";
    const pageRaw = Number(params.get("page") || "1");
    const reqPage = Number.isFinite(pageRaw) && pageRaw >= 1 ? Math.floor(pageRaw) : 1;
    const idsCsv = params.get("ids");
    const idSet = idsCsv
      ? new Set(idsCsv.split(",").map((x) => x.trim()).filter(Boolean))
      : null;

    const pool = idSet
      ? idx.items.filter((i) => idSet.has(i.id) || idSet.has(i.itemId))
      : idx.items;

    const tokens = foldText(rawQ).split(/\s+/).filter(Boolean);
    const counts = new Map();
    for (const c of idx.baseCategories) counts.set(c, 0);

    const matchedNoCat = [];
    for (const item of pool) {{
      if (itemType !== "All" && item.type !== itemType) continue;
      if (access !== "All" && item.access !== access) continue;
      if (tokens.length) {{
        const hay = item._hay || foldText([item.title, (item.categories || []).join(" "), item.type, item.description, (item.tags || []).join(" ")].join(" "));
        item._hay = hay;
        if (!tokens.every((t) => hay.includes(t))) continue;
      }}
      matchedNoCat.push(item);
    }}

    counts.set("All designs", matchedNoCat.length);
    for (const item of matchedNoCat) {{
      for (const cat of item.categories || []) {{
        counts.set(cat, (counts.get(cat) || 0) + 1);
      }}
    }}

    const filtered = matchedNoCat.filter((i) => category === "All designs" || (i.categories || []).includes(category));
    const rankKey = sort === "Recent" ? "rR" : sort === "Popular" ? "rP" : "rF";
    filtered.sort((a, b) => (a[rankKey] ?? 99999) - (b[rankKey] ?? 99999));

    const total = filtered.length;
    const pages = Math.max(1, Math.ceil(total / PAGE_SIZE));
    const page = isHome ? 1 : Math.min(reqPage, pages);
    const items = filtered.slice(0, page * PAGE_SIZE);
    const hasMore = !isHome && items.length < total;

    const seen = new Set();
    const ordered = [];
    for (const c of idx.baseCategories) {{
      if (!seen.has(c)) {{
        seen.add(c);
        ordered.push(c);
      }}
    }}
    const extras = [...counts.keys()].filter((k) => !seen.has(k)).sort();
    for (const k of extras) ordered.push(k);

    const category_list = ordered
      .filter((name) => name === "All designs" || (counts.get(name) || 0) > 0 || name === category)
      .map((name) => ({{
        name,
        label: name,
        count: counts.get(name) || 0,
        selected: name === category,
      }}));

    return {{
      items,
      total,
      page,
      pages,
      hasMore,
      category_list,
      state: {{ q: rawQ, type: itemType, category, access, sort, page }},
    }};
  }};
}})();
"####
    )
}

fn build_catalog_index_json(store: &CatalogStore) -> Value {
    let mut items = Vec::with_capacity(store.items.len());
    for item in &store.items {
        let rf = store.sort_rank("Featured", &item.id);
        let rr = store.sort_rank("Recent", &item.id);
        let rp = store.sort_rank("Popular", &item.id);
        items.push(json!({
            "id": item.id,
            "itemId": item.item_id,
            "title": item.title,
            "description": item.description,
            "type": item.item_type,
            "category": item.category,
            "categories": item.categories,
            "access": item.access,
            "isNew": item.is_new,
            "tags": item.tags,
            "editorialOrder": item.editorial_order,
            "media": item.media,
            "likes": item.likes,
            "accent": item.accent,
            "bgTone": item.bg_tone,
            "surfaceTone": item.surface_tone,
            "headingFont": item.heading_font,
            "bodyFont": item.body_font,
            "promptScore": item.prompt_score,
            "promptVerified": item.prompt_verified,
            "promptHash": item.prompt_hash,
            "visualVerified": item.visual_verified,
            "visualScore": item.visual_score,
            "rF": rf,
            "rR": rr,
            "rP": rp,
        }));
    }
    json!({
        "name": store.name,
        "version": store.version,
        "baseCategories": store.base_categories,
        "items": items,
    })
}

pub fn export_static_site(store: &CatalogStore, out_dir: &Path, base_path: &str) -> io::Result<()> {
    let base = normalize_base_path(base_path);
    if out_dir.exists() {
        fs::remove_dir_all(out_dir)?;
    }
    fs::create_dir_all(out_dir)?;

    let stats = store.stats();
    let explore = store.explore_links();
    let mosaic_urls: Vec<String> = store
        .items
        .iter()
        .filter_map(|i| i.image_url().map(ToString::to_string))
        .take(12)
        .collect();

    // Marker so GitHub Pages skips Jekyll processing
    write_file(&out_dir.join(".nojekyll"), "")?;

    // Static assets (CSS + JS with static catalog adapter shim)
    write_file(&out_dir.join("static/styles.css"), styles::STYLES_CSS)?;
    let static_app_js = format!("{}\n{}", static_client_shim(&base), client::APP_JS);
    write_file(&out_dir.join("static/app.js"), &static_app_js)?;
    write_file(&out_dir.join("static/studio.js"), studio::STUDIO_JS)?;
    write_file(&out_dir.join("static/tools.js"), tools::TOOLS_JS)?;

    // Health JSON
    let health = json!({
        "status": "ok",
        "name": store.name,
        "version": store.version,
        "items": stats.total,
        "verifiedPrompts": store.all_verified_count(),
        "visuallyVerifiedPrompts": store.all_visual_verified_count(),
        "mcpSupported": true,
        "mode": "static-pages",
    });
    write_file(
        &out_dir.join("health.json"),
        &serde_json::to_string_pretty(&health).expect("serialize health"),
    )?;

    // Lightweight searchable catalog index
    let idx_json = build_catalog_index_json(store);
    write_file(
        &out_dir.join("api/catalog-index.json"),
        &serde_json::to_string(&idx_json).expect("serialize catalog index"),
    )?;

    let write_page = |rel_path: &str, html: String| -> io::Result<()> {
        write_file(&out_dir.join(rel_path), &rewrite_html_for_static(&html, &base))
    };

    // Core pages
    let default_query = CatalogQuery::default();
    let home_page = store.query(&default_query, true);
    let lib_page = store.query(&default_query, false);

    write_page(
        "index.html",
        views::render_home(&stats, &home_page, &explore, &mosaic_urls, "en", false),
    )?;
    write_page(
        "rocks/index.html",
        views::render_home(&stats, &home_page, &explore, &mosaic_urls, "en", true),
    )?;
    write_page(
        "library/index.html",
        views::render_library(&stats, &lib_page, &explore, "en"),
    )?;
    write_page(
        "liked/index.html",
        views::render_liked(&stats, &explore, "en"),
    )?;
    write_page(
        "pricing/index.html",
        views::render_pricing(&stats, &explore, "en"),
    )?;
    write_page(
        "contact/index.html",
        views::render_contact(&explore, "en"),
    )?;
    write_page(
        "terms/index.html",
        views::render_legal("terms", &explore, "en"),
    )?;
    write_page(
        "privacy/index.html",
        views::render_legal("privacy", &explore, "en"),
    )?;
    write_page(
        "restyle/index.html",
        studio::render_restyle(store, None, &explore, "en"),
    )?;
    write_page(
        "tools/index.html",
        tools::render_tools_hub(&explore, "en"),
    )?;
    write_page(
        "backgrounds/index.html",
        studio::render_backgrounds(&explore, "en"),
    )?;
    write_page(
        "mcp/index.html",
        studio::render_mcp_hub(&stats, &explore, "en"),
    )?;
    write_page(
        "3d-studio/index.html",
        studio::render_3d_studio(&explore, "en"),
    )?;
    write_page(
        "404.html",
        views::render_not_found(store.items.len(), &explore, "en"),
    )?;

    // All template detail pages + prompt JSON + .txt download + DESIGN.md
    for item in &store.items {
        let related = store.related(item, 8);
        let detail_html =
            views::render_detail(item, &related, &explore, "/library", "en");
        write_page(
            &format!("templates/{}/index.html", item.id),
            detail_html,
        )?;

        let prompt_json = json!({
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
        });
        write_file(
            &out_dir.join(format!("api/items/{}/prompt.json", item.id)),
            &serde_json::to_string(&prompt_json).expect("serialize prompt"),
        )?;
        write_file(
            &out_dir.join(format!("api/items/{}/download.txt", item.id)),
            &store.format_download_document(item),
        )?;
        write_file(
            &out_dir.join(format!("api/items/{}/design-md.md", item.id)),
            &studio::render_design_md(item),
        )?;
    }

    // SEO: robots.txt + sitemap.xml
    let site_origin = std::env::var("SITE_ORIGIN")
        .unwrap_or_else(|_| "https://bhedanikhilkumar-code.github.io".to_string());
    let origin = site_origin.trim_end_matches('/');
    let mut sitemap = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for route in [
        "/",
        "/library/",
        "/tools/",
        "/restyle/",
        "/3d-studio/",
        "/backgrounds/",
        "/mcp/",
        "/pricing/",
        "/liked/",
        "/contact/",
        "/rocks/",
        "/terms/",
        "/privacy/",
    ] {
        sitemap.push_str(&format!("  <url><loc>{origin}{base}{route}</loc></url>\n"));
    }
    for item in &store.items {
        sitemap.push_str(&format!(
            "  <url><loc>{origin}{base}/templates/{}/</loc></url>\n",
            item.id
        ));
    }
    sitemap.push_str("</urlset>\n");
    write_file(&out_dir.join("sitemap.xml"), &sitemap)?;
    write_file(
        &out_dir.join("robots.txt"),
        &format!("User-agent: *\nAllow: /\nSitemap: {origin}{base}/sitemap.xml\n"),
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_root_relative_attrs_for_subpath() {
        let html = r#"<a href="/library">Lib</a><a href="/templates/midway-mall?from=%2Flibrary">M</a><link rel="stylesheet" href="/static/styles.css?v=7"/><a href="https://example.com/a">Ext</a><a href="//cdn.test/x">PR</a><a href="/api/items/foo/download">DL</a><a href="/?hero=rocks">Rocks</a>"#;
        let out = rewrite_html_for_static(html, "/vantyx");
        assert!(out.contains(r#"href="/vantyx/library/""#));
        assert!(out.contains(r#"href="/vantyx/templates/midway-mall/?from=%2Flibrary""#));
        assert!(out.contains(r#"href="/vantyx/static/styles.css?v=7""#));
        assert!(out.contains(r#"href="https://example.com/a""#));
        assert!(out.contains(r#"href="//cdn.test/x""#));
        assert!(out.contains(r#"href="/vantyx/api/items/foo/download.txt""#));
        assert!(out.contains(r#"href="/vantyx/rocks/""#));
    }

    #[test]
    fn normalizes_base_paths() {
        assert_eq!(normalize_base_path(""), "");
        assert_eq!(normalize_base_path("/"), "");
        assert_eq!(normalize_base_path("/vantyx/"), "/vantyx");
        assert_eq!(normalize_base_path("vantyx"), "/vantyx");
    }
}
