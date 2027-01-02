use crate::catalog::{url_encode, CatalogItem, CatalogPage, CatalogStats};
use std::fmt::Write;

pub fn esc(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn say<'a>(lang: &str, en: &'a str, pt: &'a str) -> &'a str {
    if lang == "pt" { pt } else { en }
}

fn with_lang(path: &str, lang: &str) -> String {
    if lang == "pt" {
        if path.contains('?') {
            format!("{path}&lang=pt")
        } else {
            format!("{path}?lang=pt")
        }
    } else {
        path.to_string()
    }
}

const BRAND_GEM_SVG: &str = r###"<svg width="22" height="25" viewBox="0 0 32 36" fill="none"><path d="M16 1 30 10 26 29 16 35 3 26 2 10Z" fill="#f2f2f2"/><path d="m16 1-5 15 5 19 4-19Z" fill="#5c5c5c"/><path d="M2 10 11 16 16 1ZM20 16 30 10 26 29Z" fill="#a3a3a3"/></svg>"###;
const SEARCH_SVG_15: &str = r###"<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"###;
const SEARCH_SVG_18: &str = r###"<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"###;
const HEART_SVG_14: &str = r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/></svg>"###;
const HEART_SVG_16: &str = r###"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/></svg>"###;
const CROWN_SVG: &str = r###"<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M11.56 3.27a.5.5 0 0 1 .88 0l2.95 5.6a1 1 0 0 0 1.52.3L21.18 5.5a.5.5 0 0 1 .8.52l-2.83 10.25a1 1 0 0 1-.96.73H5.81a1 1 0 0 1-.96-.73L2.02 6.02a.5.5 0 0 1 .8-.52l4.27 3.67a1 1 0 0 0 1.52-.3Z"/><path d="M5 21h14"/></svg>"###;
const PLUS_SVG: &str = r###"<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 5v14M5 12h14"/></svg>"###;
const LINK_SVG: &str = r###"<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/></svg>"###;
const SPARKLE_SEP_SVG: &str = r###"<svg width="10" height="10" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" class="promo-sep"><path d="M12 2l2.4 7.6L22 12l-7.6 2.4L12 22l-2.4-7.6L2 12l7.6-2.4L12 2Z"/></svg>"###;
const CHECK_14_SVG: &str = r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>"###;
const LAYERS_24_SVG: &str = r###"<svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="m12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z"/><path d="m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65"/><path d="m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65"/></svg>"###;
const COPY_24_SVG: &str = r###"<svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>"###;
const CODE_XML_24_SVG: &str = r###"<svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="m18 16 4-4-4-4"/><path d="m6 8-4 4 4 4"/><path d="m14.5 4-5 16"/></svg>"###;
const MONITOR_24_SVG: &str = r###"<svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><rect width="20" height="14" x="2" y="3" rx="2"/><line x1="8" x2="16" y1="21" y2="21"/><line x1="12" x2="12" y1="17" y2="21"/></svg>"###;
const PAUSE_SVG: &str = r###"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><rect x="14" y="3" width="5" height="18" rx="1"/><rect x="5" y="3" width="5" height="18" rx="1"/></svg>"###;
const LAYERS_SVG: &str = r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="m12.8 2.2-1.6 0L2.6 6.1a1 1 0 0 0 0 1.8l8.6 3.9a2 2 0 0 0 1.6 0l8.6-3.9a1 1 0 0 0 0-1.8Z"/><path d="M2 12a1 1 0 0 0 .6.9l8.6 3.9a2 2 0 0 0 1.6 0l8.6-3.9A1 1 0 0 0 22 12"/><path d="M2 17a1 1 0 0 0 .6.9l8.6 3.9a2 2 0 0 0 1.6 0l8.6-3.9A1 1 0 0 0 22 17"/></svg>"###;
const GLOBE_SVG: &str = r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20M2 12h20"/></svg>"###;
const PUZZLE_SVG: &str = r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M19.4 14.9c.7-1.1 1.6-.9 1.6-2.9s-.9-1.8-1.6-2.9a2 2 0 0 1 0-2.6l-1.9-1.9a2 2 0 0 1-2.6 0c-1.1-.7-.9-1.6-2.9-1.6s-1.8.9-2.9 1.6a2 2 0 0 1-2.6 0L4.6 6.5a2 2 0 0 1 0 2.6C3.9 10.2 3 10 3 12s.9 1.8 1.6 2.9a2 2 0 0 1 0 2.6l1.9 1.9a2 2 0 0 1 2.6 0c1.1.7.9 1.6 2.9 1.6s1.8-.9 2.9-1.6a2 2 0 0 1 2.6 0l1.9-1.9a2 2 0 0 1 0-2.6Z"/></svg>"###;
const CHEVRON_SVG: &str = r###"<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" class="chev" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg>"###;
const CLEAR_SVG: &str = r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="10"/><path d="m15 9-6 6M9 9l6 6"/></svg>"###;
const STAR_SVG: &str = r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="m12 2 3.1 6.3 6.9 1-5 4.9 1.2 6.8L12 17.8 5.8 21 7 14.2 2 9.3l6.9-1Z"/></svg>"###;
const CLOCK_SVG: &str = r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="10"/><path d="M12 6v6l4 2"/></svg>"###;
const FLAME_SVG: &str = r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M12 3q1 4 4 6.5t3 5.5a1 1 0 0 1-14 0 5 5 0 0 1 1-3 1 1 0 0 0 5 0c0-2-1.5-3-1.5-5q0-2 2.5-4"/></svg>"###;
const SLIDERS_SVG: &str = r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M10 5H3M12 19H3M14 3v4M16 17v4M21 12h-9M21 19h-5M21 5h-7M8 10v4M8 12H3"/></svg>"###;
const GIFT_SVG: &str = r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><rect x="3" y="8" width="18" height="4" rx="1"/><path d="M12 8v13M19 12v7a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2v-7M7.5 8a2.5 2.5 0 0 1 0-5A4.8 8 0 0 1 12 8a4.8 8 0 0 1 4.5-5 2.5 2.5 0 0 1 0 5"/></svg>"###;

fn category_icon_svg(name: &str) -> &'static str {
    match name.trim().to_lowercase().as_str() {
        "all designs" => r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/></svg>"###,
        "saas" => r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18M9 21V9"/></svg>"###,
        "portfolio" => r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><rect x="2" y="7" width="20" height="14" rx="2"/><path d="M16 7V5a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v2"/></svg>"###,
        "creative" => r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="13.5" cy="6.5" r=".5"/><circle cx="17.5" cy="10.5" r=".5"/><circle cx="8.5" cy="7.5" r=".5"/><path d="M12 22a1 1 0 0 1 0-20 10 9 0 0 1 10 9 5 5 0 0 1-5 5h-2.3a1.75 1.75 0 0 0-1.4 2.8l.3.4a1.75 1.75 0 0 1-1.4 2.8Z"/></svg>"###,
        "agency" | "hospitality" => r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M6 22V4a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v18M6 12H4a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-2"/></svg>"###,
        "e-commerce" => r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4ZM3 6h18M16 10a4 4 0 0 1-8 0"/></svg>"###,
        "technology" => r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><rect x="4" y="4" width="16" height="16" rx="2"/><rect x="9" y="9" width="6" height="6"/><path d="M9 1v3M15 1v3M9 20v3M15 20v3M20 9h3M20 14h3M1 9h3M1 14h3"/></svg>"###,
        "3d" => r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M21 8a2 2 0 0 0-1-1.7l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.7l7 4a2 2 0 0 0 2 0l7-4a2 2 0 0 0 1-1.7Z"/><path d="m3.3 7 8.7 5 8.7-5M12 22V12"/></svg>"###,
        "buttons" => r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="m9 9 11 4.5-4.3 1-1 4.3Z"/></svg>"###,
        "navigation" => r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><polygon points="3 11 22 2 13 21 11 13 3 11"/></svg>"###,
        _ => r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M12.6 2.6A2 2 0 0 0 11.2 2H4a2 2 0 0 0-2 2v7.2a2 2 0 0 0 .6 1.4l8.7 8.7a2.4 2.4 0 0 0 3.4 0l6.6-6.6a2.4 2.4 0 0 0 0-3.4Z"/></svg>"###,
    }
}

fn tool_strip_html(variant: &str) -> String {
    let cls = if variant == "stack" {
        "tool-strip hero-tools"
    } else {
        "tool-strip"
    };
    format!(
        r###"<div class="{cls}" aria-label="AI workflow tools">
  <span class="tool-icon" tabindex="0" style="color:#d97757" aria-label="Claude"><span class="tool-tooltip" role="tooltip">Claude</span><svg width="18" height="18" viewBox="0 0 24 24"><path d="M12 2v4m0 12v4M4.93 4.93l2.83 2.83m8.48 8.48 2.83 2.83M2 12h4m12 0h4M4.93 19.07l2.83-2.83m8.48-8.48 2.83-2.83" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/></svg></span>
  <span class="tool-icon" tabindex="0" style="color:#f2f2f2" aria-label="Cursor"><span class="tool-tooltip" role="tooltip">Cursor</span><svg width="18" height="18" viewBox="0 0 24 24"><path d="M12 2.5 20.5 7.4v9.2L12 21.5 3.5 16.6V7.4L12 2.5Zm0 0v9.5m0 0 8.5-4.6M12 12 3.5 7.4" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" fill="none"/></svg></span>
  <span class="tool-icon" tabindex="0" style="color:#7dd3fc" aria-label="Codex"><span class="tool-tooltip" role="tooltip">Codex</span><svg width="18" height="18" viewBox="0 0 24 24"><path d="m8 8-4 4 4 4m8-8 4 4-4 4m-3-10-2 12" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/></svg></span>
  <span class="tool-icon" tabindex="0" style="color:#f472b6" aria-label="Lovable"><span class="tool-tooltip" role="tooltip">Lovable</span><svg width="18" height="18" viewBox="0 0 24 24"><path d="M12 20.5s-7-4.4-7-10a4.2 4.2 0 0 1 7-3.1A4.2 4.2 0 0 1 19 10.5c0 5.6-7 10-7 10Z" fill="currentColor"/></svg></span>
  <span class="tool-icon" tabindex="0" style="color:#9bff59" aria-label="Bolt"><span class="tool-tooltip" role="tooltip">Bolt</span><svg width="18" height="18" viewBox="0 0 24 24"><path d="M13 2 4.5 13H11l-1 9 8.5-11H12l1-9Z" fill="currentColor"/></svg></span>
  <span class="tool-icon" tabindex="0" style="color:#e5e5e5" aria-label="v0"><span class="tool-tooltip" role="tooltip">v0</span><svg width="18" height="18" viewBox="0 0 24 24"><text x="12" y="16.5" text-anchor="middle" fill="currentColor" font-size="11.5" font-weight="700">v0</text></svg></span>
</div>"###
    )
}

fn section_line() -> &'static str {
    r###"<div class="section-line" aria-hidden="true"><span class="divider-highlight"></span><span class="divider-light"></span></div>"###
}

fn brand_lockup() -> String {
    format!(
        r###"<span class="vx-brand-lockup"><span class="vx-brand-gem" aria-hidden="true">{BRAND_GEM_SVG}</span><span class="vx-brand-word">VANTYX</span></span>"###
    )
}

fn render_marquee(lang: &str) -> String {
    let group = if lang == "pt" {
        format!(
            r###"<div class="promo-banner-group"><span class="promo-banner-message">100% Gratuito · 2,188 prompts verificados</span>{SPARKLE_SEP_SVG}<span class="promo-banner-message">Servidor MCP integrado (<code>vantyx --mcp</code>)</span>{SPARKLE_SEP_SVG}<span class="promo-banner-message">Tools Lab (10) &amp; 3D Mesh Studio</span>{SPARKLE_SEP_SVG}<span class="promo-banner-message">Zero login · MIT · Rust</span>{SPARKLE_SEP_SVG}</div>"###
        )
    } else {
        format!(
            r###"<div class="promo-banner-group"><span class="promo-banner-message">100% Free &amp; Open-Source · 2,188 prompts · Honest 2-tier QA</span>{SPARKLE_SEP_SVG}<span class="promo-banner-message">Built-in MCP server (<code>vantyx --mcp</code>)</span>{SPARKLE_SEP_SVG}<span class="promo-banner-message">Tools Lab (10) &amp; 3D Mesh Studio</span>{SPARKLE_SEP_SVG}<span class="promo-banner-message">Zero sign-in · MIT · Pure Rust</span>{SPARKLE_SEP_SVG}</div>"###
        )
    };
    format!(
        r###"<div class="announcement-bar promo-banner" id="announcement-bar" role="region" aria-label="Announcement"><div class="promo-banner-viewport"><div class="announcement-track promo-banner-track">{group}{group}{group}{group}</div></div><button type="button" class="announcement-close" id="announcement-close" aria-label="Dismiss banner">×</button></div>"###
    )
}

fn render_collection_tabs(state_cat: &str, state_sort: &str, total: usize, lang: &str) -> String {
    let is_all = state_cat == "All designs" && state_sort != "Popular";
    let is_3d = state_cat == "3D";
    let is_motion = state_cat == "Hero Sections" || state_cat == "Backgrounds";
    let is_feat = state_cat == "All designs" && state_sort == "Featured";
    let tab = |href: &str, active: bool, lbl: &str| -> String {
        let cls = if active { "collection-tab is-active" } else { "collection-tab" };
        format!(r###"<a class="{cls}" href="{href}">{lbl}</a>"###)
    };
    let l_all = format!("{} ({total})", say(lang, "All", "Todos"));
    format!(
        r###"<nav class="collection-tabs" aria-label="Collections">{}{}{}{}</nav>"###,
        tab(&with_lang("/library", lang), is_all && !is_feat, &l_all),
        tab(&with_lang("/library?sort=Featured", lang), is_feat, say(lang, "Featured", "Destaques")),
        tab(&with_lang("/library?category=3D", lang), is_3d, "3D"),
        tab(&with_lang("/library?category=Hero+Sections", lang), is_motion, "Motion"),
    )
}

pub fn section_line_pub() -> &'static str {
    section_line()
}

fn render_layout(
    page_title: &str,
    active_nav: &str,
    q_value: &str,
    explore_links: &[String],
    lang: &str,
    liquid_glass: bool,
    body_html: &str,
) -> String {
    render_layout_ext(page_title, active_nav, q_value, explore_links, lang, liquid_glass, true, body_html)
}

#[allow(clippy::too_many_arguments)]
pub fn render_layout_ext(
    page_title: &str,
    active_nav: &str,
    q_value: &str,
    explore_links: &[String],
    lang: &str,
    liquid_glass: bool,
    include_studio_js: bool,
    body_html: &str,
) -> String {
    let html_lang = if lang == "pt" { "pt-BR" } else { "en" };
    let header_cls = format!(
        "site-header{}{}",
        if active_nav == "home" { " header-over-hero" } else { "" },
        if liquid_glass { " rocks-glass-header" } else { "" }
    );
    let lib_cls = if active_nav == "library" { "nav-current" } else { "" };
    let tools_cls = if active_nav == "tools" { "nav-current" } else { "" };
    let studio_cls = if active_nav == "studio" { "nav-current" } else { "" };
    let mcp_cls = if active_nav == "mcp" { "nav-current" } else { "" };
    let price_cls = if active_nav == "pricing" { "nav-current" } else { "" };
    let liked_cls = if active_nav == "liked" { " is-active" } else { "" };
    let studio_script = if include_studio_js {
        r###"<script src="/static/studio.js?v=6" defer></script>"###
    } else {
        ""
    };

    let mut explore_html = String::new();
    for cat in explore_links {
        let _ = write!(
            explore_html,
            r###"<li><a href="{}">{}</a></li>"###,
            with_lang(&format!("/library?category={}", url_encode(cat)), lang),
            esc(cat)
        );
    }
    let _ = write!(
        explore_html,
        r###"<li><a href="{}">{}</a></li>"###,
        with_lang("/library?access=All", lang),
        say(lang, "View all", "Ver todas")
    );

    let lockup = brand_lockup();
    let title_e = esc(page_title);
    let q_e = esc(q_value);
    let line = section_line();
    let marquee = render_marquee(lang);
    let lang_hidden = if lang == "pt" {
        r###"<input type="hidden" name="lang" value="pt" />"###
    } else {
        ""
    };
    let next_lang_href = if lang == "pt" { "?lang=en" } else { "?lang=pt" };
    let next_lang_label = if lang == "pt" { "EN" } else { "PT" };

    format!(
        r###"<!doctype html>
<html lang="{html_lang}" data-lang="{lang}">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>{title_e}</title>
  <meta name="description" content="Open-source Rust library of 2,188 website templates, 3D scenes, motion backgrounds, and UI component prompts — plus 10 browser-native creative tools. 100% free, zero sign-in." />
  <meta name="theme-color" content="#000000" />
  <link rel="icon" type="image/svg+xml" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 36'%3E%3Cpath d='M16 1 30 10 26 29 16 35 3 26 2 10Z' fill='%23f2f2f2'/%3E%3Cpath d='m16 1-5 15 5 19 4-19Z' fill='%235c5c5c'/%3E%3C/svg%3E" />
  <link rel="preconnect" href="https://fonts.googleapis.com" />
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
  <link href="https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:opsz,wght@12..96,400;12..96,500;12..96,600&family=Hanken+Grotesk:wght@400;500;600&display=swap" rel="stylesheet" />
  <link rel="stylesheet" href="/static/styles.css?v=7" />
</head>
<body>
  <a class="skip-link" href="#main">{skip}</a>
  {marquee}

  <header class="{header_cls}" id="site-header">
    <a class="brand" id="site-brand" href="{home_href}" aria-label="Vantyx Home">{lockup}</a>

    <nav class="nav-pill" id="main-nav" aria-label="{nav_aria}">
      <a href="{lib_href}" data-nav="library" class="{lib_cls}">{lbl_lib}</a>
      <a href="/tools" data-nav="tools" class="{tools_cls}">Tools</a>
      <a href="/restyle" data-nav="studio" class="{studio_cls}">Studio</a>
      <a href="/3d-studio" data-nav="3d">3D Lab</a>
      <a href="/mcp" data-nav="mcp" class="{mcp_cls}">MCP</a>
      <a href="{price_href}" data-nav="pricing" class="{price_cls}">{lbl_price}</a>
    </nav>

    <div class="header-actions">
      <form class="search-pill" role="search" action="/library" method="get" data-nav-search-form>
        {SEARCH_SVG_15}
        <input id="nav-search" type="search" name="q" maxlength="120" value="{q_e}" placeholder="{lbl_search}" aria-label="{lbl_search_aria}" />
        {lang_hidden}
        <kbd>⌘ K</kbd>
      </form>

      <a class="language-pill" href="{next_lang_href}" aria-label="Switch language">{next_lang_label}</a>

      <button type="button" class="mobile-search-trigger icon-button" id="mobile-search-btn" aria-label="{lbl_search_aria}">
        {SEARCH_SVG_18}
      </button>

      <a class="button white small header-liked{liked_cls}" href="{liked_href}" id="header-liked-link" aria-label="{lbl_liked}">
        {HEART_SVG_14}
        <span id="header-liked-label">{lbl_liked}</span>
      </a>

      <div class="mobile-menu-wrap">
        <button type="button" class="hamburger-trigger icon-button" id="mobile-menu-btn" aria-expanded="false" aria-controls="mobile-navigation" aria-label="Open menu">
          <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M4 5h16M4 12h16M4 19h16"/></svg>
        </button>
        <nav id="mobile-navigation" class="mobile-navigation" aria-label="Mobile navigation" hidden>
          <a href="{lib_href}">{lbl_lib}</a>
          <a href="/tools">Creative Tools Lab (10)</a>
          <a href="/restyle">Prompt Restyle Studio</a>
          <a href="/3d-studio">3D Mesh Studio</a>
          <a href="/backgrounds">Motion Backgrounds</a>
          <a href="/mcp">MCP &amp; Skills</a>
          <a href="{price_href}">{lbl_price}</a>
          <a href="{contact_href}">{lbl_contact}</a>
          <a href="{liked_href}">{lbl_liked}</a>
          <a href="{next_lang_href}">Language: {next_lang_label}</a>
        </nav>
      </div>
    </div>
  </header>

  <dialog id="search-dialog" class="notice-dialog search-dialog" aria-labelledby="search-dialog-title" closedby="any">
    <button type="button" class="icon-button close-dialog" id="search-dialog-close" aria-label="Close search">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M18 6 6 18M6 6l12 12"/></svg>
    </button>
    <h2 id="search-dialog-title">{dialog_title}</h2>
    <form action="/library" method="get">
      <label class="library-search">
        {SEARCH_SVG_18}
        <input type="search" name="q" value="{q_e}" maxlength="120" placeholder="{dialog_ph}" aria-label="Search prompts" autofocus />
      </label>
      {lang_hidden}
      <button type="submit" class="button white full">{dialog_btn}</button>
    </form>
  </dialog>

  <dialog id="privacy-dialog" class="notice-dialog privacy-dialog" aria-labelledby="privacy-dialog-title" closedby="any">
    <button type="button" class="icon-button close-dialog" id="privacy-dialog-close" aria-label="Close privacy choices">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M18 6 6 18M6 6l12 12"/></svg>
    </button>
    <h2 id="privacy-dialog-title">{priv_title}</h2>
    <p class="privacy-desc">{priv_desc}</p>
    <div class="privacy-actions">
      <button type="button" class="button white full" id="privacy-clear-likes">{priv_clear_likes}</button>
      <button type="button" class="button secondary full" id="privacy-reset-banner">{priv_reset_banner}</button>
    </div>
    <p class="detail-status" id="privacy-status" role="status" aria-live="polite"></p>
  </dialog>

  <dialog id="quick-preview-dialog" class="notice-dialog quick-preview-dialog" aria-labelledby="qv-title" closedby="any">
    <button type="button" class="icon-button close-dialog" id="qv-close" aria-label="Close preview">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M18 6 6 18M6 6l12 12"/></svg>
    </button>
    <div class="qv-media"><img id="qv-img" alt="Prompt preview" hidden /></div>
    <h2 id="qv-title">Preview</h2>
    <p class="qv-meta" id="qv-meta"></p>
    <p class="qv-desc" id="qv-desc"></p>
    <pre class="prompt-pre qv-prompt" id="qv-prompt"></pre>
    <div class="qv-actions">
      <button type="button" class="button white small" id="qv-copy-btn">Copy prompt</button>
      <a class="button secondary small" id="qv-restyle-link" href="/restyle">Restyle</a>
      <a class="button secondary small" id="qv-designmd-link" href="#">DESIGN.md</a>
      <a class="button subtle small" id="qv-open-link" href="/library">Open page</a>
    </div>
    <p class="detail-status" id="qv-status" role="status" aria-live="polite"></p>
  </dialog>

  {body_html}

  <div class="wordmark-stage" id="wordmark-stage" aria-hidden="true">
    <span class="wordmark-text wordmark-base">VANTYX</span>
    <span class="wordmark-text wordmark-shine">VANTYX</span>
    <span class="wordmark-text wordmark-outline">VANTYX</span>
  </div>

  {line}

  <footer class="site-footer">
    <div class="footer-main">
      <div class="footer-intro">
        <a href="{home_href}" aria-label="Vantyx">{lockup}</a>
        <p>{foot_desc}</p>
        <div class="social-links" aria-label="Project links">
          <a href="https://github.com/bhedanikhilkumar-code/vantyx" target="_blank" rel="noopener noreferrer" aria-label="GitHub repository">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 2a10 10 0 0 0-3.2 19.5c.5.1.7-.2.7-.5v-1.7c-2.8.6-3.4-1.3-3.4-1.3-.5-1.2-1.1-1.5-1.1-1.5-.9-.6.1-.6.1-.6 1 .1 1.5 1 1.5 1 .9 1.5 2.4 1.1 3 .8.1-.7.4-1.1.7-1.4-2.2-.3-4.6-1.1-4.6-5 0-1.1.4-2 1-2.7-.1-.3-.4-1.3.1-2.7 0 0 .8-.3 2.8 1a9.4 9.4 0 0 1 5 0c2-1.3 2.8-1 2.8-1 .5 1.4.2 2.4.1 2.7.6.7 1 1.6 1 2.7 0 3.9-2.4 4.7-4.6 5 .4.3.7 1 .7 1.9v2.8c0 .3.2.6.7.5A10 10 0 0 0 12 2Z"/></svg>
          </a>
          <a href="/health" aria-label="API health">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M22 12h-4l-3 9L9 3l-3 9H2"/></svg>
          </a>
          <a href="/pricing#single-prompt" aria-label="MCP Server info">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="m18 16 4-4-4-4M6 8l-4 4 4 4M14.5 4l-5 16"/></svg>
          </a>
          <a href="/terms" aria-label="MIT License">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8ZM14 2v6h6"/></svg>
          </a>
        </div>
      </div>

      <div class="footer-link-columns">
        <div>
          <h3>{lbl_lib}</h3>
          <ul>
            <li><a href="{all_href}">{foot_all}</a></li>
            <li><a href="{web_href}">{foot_web}</a></li>
            <li><a href="{cmp_href}">{foot_cmp}</a></li>
            <li><a href="{free_href}">{foot_free}</a></li>
            <li><a href="{prem_href}">{foot_prem}</a></li>
          </ul>
        </div>

        <div class="footer-explore">
          <h3>{foot_exp}</h3>
          <ul class="footer-category-list">{explore_html}</ul>
        </div>

        <div>
          <h3>{foot_links}</h3>
          <ul>
            <li><a href="/tools">Creative Tools Lab (10)</a></li>
            <li><a href="/restyle">Prompt Restyle Studio</a></li>
            <li><a href="/3d-studio">3D Mesh Studio</a></li>
            <li><a href="/backgrounds">Motion Backgrounds</a></li>
            <li><a href="/mcp">MCP &amp; Skills Setup</a></li>
            <li><a href="{how_href}">{lbl_how}</a></li>
            <li><a href="{faq_href}">{foot_faq}</a></li>
            <li><a href="{contact_href}">{lbl_contact}</a></li>
            <li><a href="/?hero=rocks">{foot_rocks}</a></li>
          </ul>
        </div>
      </div>
    </div>

    <div class="footer-bottom">
      <span>© 2026 Vantyx · MIT License</span>
      <div class="footer-legal">
        <a href="{terms_href}">{foot_terms}</a>
        <a href="{privacy_href}">{foot_privacy}</a>
        <button type="button" class="footer-privacy" id="privacy-open-btn">{foot_priv_choices}</button>
        <a href="{next_lang_href}">{next_lang_label}</a>
      </div>
    </div>
  </footer>

  <script src="/static/app.js?v=7" defer></script>
  {studio_script}
</body>
</html>"###,
        skip = say(lang, "Skip to content", "Pular para o conteúdo"),
        home_href = with_lang("/", lang),
        nav_aria = say(lang, "Main navigation", "Navegação principal"),
        lib_href = with_lang("/library", lang),
        how_href = format!("{}#how-it-works", with_lang("/", lang)),
        faq_href = format!("{}#faq", with_lang("/", lang)),
        price_href = with_lang("/pricing", lang),
        contact_href = with_lang("/contact", lang),
        liked_href = with_lang("/liked", lang),
        terms_href = with_lang("/terms", lang),
        privacy_href = with_lang("/privacy", lang),
        all_href = with_lang("/library?access=All", lang),
        web_href = with_lang("/library?type=Template", lang),
        cmp_href = with_lang("/library?type=Component", lang),
        free_href = with_lang("/library?access=Free", lang),
        prem_href = with_lang("/library?access=Premium", lang),
        lbl_lib = say(lang, "Library", "Biblioteca"),
        lbl_how = say(lang, "How it Works", "Como funciona"),
        lbl_price = say(lang, "Access", "Acesso"),
        lbl_contact = say(lang, "Contact", "Contato"),
        lbl_search = say(lang, "Search", "Buscar"),
        lbl_search_aria = say(lang, "Search library", "Buscar na biblioteca"),
        lbl_liked = say(lang, "Liked", "Curtidos"),
        dialog_title = say(lang, "Find your next prompt.", "Encontre seu próximo prompt."),
        dialog_ph = say(lang, "Search templates and components", "Buscar templates e componentes"),
        dialog_btn = say(lang, "Search library", "Buscar na biblioteca"),
        priv_title = say(lang, "Your privacy choices", "Preferências de privacidade"),
        priv_desc = say(lang, "Vantyx uses zero analytics, cookies, or third-party trackers. Only your liked designs and dismissed banner are stored locally in your browser.", "O Vantyx não usa cookies, analytics nem rastreadores. Apenas seus designs curtidos ficam salvos localmente."),
        priv_clear_likes = say(lang, "Clear saved liked designs", "Limpar designs curtidos"),
        priv_reset_banner = say(lang, "Restore announcement banner", "Mostrar banner novamente"),
        foot_desc = say(lang, "Website templates and components.<br/>Verified prompts for your AI workflow.<br/>100% open-source Rust · Zero sign-in.", "Templates e componentes de sites.<br/>Prompts verificados para seu fluxo com IA.<br/>100% Rust open-source · Zero login."),
        foot_all = say(lang, "All prompts", "Todos os prompts"),
        foot_web = say(lang, "Websites", "Sites"),
        foot_cmp = say(lang, "Components", "Componentes"),
        foot_free = say(lang, "Free tier", "Grátis"),
        foot_prem = say(lang, "Premium tier", "Premium"),
        foot_exp = say(lang, "Explore", "Explorar"),
        foot_links = say(lang, "Useful links", "Links úteis"),
        foot_faq = say(lang, "Questions &amp; answers", "Perguntas e respostas"),
        foot_rocks = say(lang, "Interactive rocks hero", "Hero interativo rocks"),
        foot_terms = say(lang, "Terms of use", "Termos de uso"),
        foot_privacy = say(lang, "Privacy policy", "Política de privacidade"),
        foot_priv_choices = say(lang, "Privacy choices", "Preferências de privacidade"),
    )
}

fn render_card(item: &CatalogItem, idx: usize, from_url: &str, lang: &str) -> String {
    let title = esc(&item.title);
    let cat = esc(&item.category);
    let id = esc(&item.id);
    let item_id = esc(&item.item_id);
    let loading = if idx < 4 { "eager" } else { "lazy" };
    let new_aria = if item.is_new { ", New" } else { "" };

    let mut href = format!("/templates/{id}?from={}", url_encode(from_url));
    if lang == "pt" {
        href.push_str("&lang=pt");
    }

    let img_html = match item.image_url() {
        Some(url) => format!(
            r###"<img class="catalog-media" src="{}" alt="{title} preview" loading="{loading}" width="1600" height="900" decoding="async" onerror="this.style.display='none'" />"###,
            esc(url)
        ),
        None => String::new(),
    };
    let vid_html = match item.video_url() {
        Some(url) => format!(
            r###"<video class="catalog-media catalog-media-video" muted playsinline loop preload="none" width="1600" height="900" data-src="{}" aria-hidden="true"></video>"###,
            esc(url)
        ),
        None => String::new(),
    };
    let new_badge = if item.is_new { r###"<span class="card-new-badge">New</span>"### } else { "" };
    let access_html = if item.is_premium() {
        format!(r###"<span class="access-badge premium">{CROWN_SVG}<span>Premium</span></span>"###)
    } else {
        format!(r###"<span class="access-badge free">{}</span>"###, say(lang, "Free", "Grátis"))
    };

    format!(
        r###"<article class="design-card card-shape-{shape}" data-item-id="{item_id}" data-slug="{id}">
  <a id="catalog-item-{id}" href="{href}" data-remember-card="{id}" aria-label="View {title}{new_aria}">
    <div class="thumbnail" style="--card-bg: {bg}; --card-accent: {accent};">
      {img_html}
      {vid_html}
      <div class="catalog-media-fallback" aria-hidden="true"><span>{title}</span><small>{cat}</small></div>
      {new_badge}
      <span class="thumbnail-hover" aria-hidden="true"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M7 7h10v10M7 17 17 7"/></svg></span>
    </div>
    <div class="card-info">
      <div class="card-meta"><h3>{title}</h3><span class="card-category">{cat}</span></div>
      {access_html}
    </div>
  </a>
  <button type="button" class="card-likes" data-like-btn data-item-id="{item_id}" data-base-likes="{likes}" aria-pressed="false" aria-label="Like {title}">
    {HEART_SVG_14}
    <span data-like-count>{likes}</span>
  </button>
  <button type="button" class="card-quick-view" data-quick-view data-slug="{id}" data-title="{title}" aria-label="Quick view {title}">Quick view</button>
</article>"###,
        shape = item.card_shape(&idx),
        bg = esc(&item.bg_tone),
        accent = esc(&item.accent),
        likes = item.likes
    )
}

fn render_toolbar(page_data: &CatalogPage, base_path: &str, lang: &str) -> String {
    let q_hidden = if page_data.state.q.is_empty() {
        String::new()
    } else {
        format!(r###"<input type="hidden" name="q" value="{}" />"###, esc(&page_data.state.q))
    };
    let lang_hidden = if lang == "pt" { r###"<input type="hidden" name="lang" value="pt" />"### } else { "" };

    let t = &page_data.state.item_type;
    let s = &page_data.state.sort;
    let a = &page_data.state.access;

    let sort_icon = match s.as_str() { "Recent" => CLOCK_SVG, "Popular" => FLAME_SVG, _ => STAR_SVG };
    let sort_label = match s.as_str() {
        "Recent" => say(lang, "Recent", "Recentes"),
        "Popular" => say(lang, "Popular", "Populares"),
        _ => say(lang, "Featured", "Destaques"),
    };
    let acc_icon = match a.as_str() { "Free" => GIFT_SVG, "Premium" => CROWN_SVG, _ => SLIDERS_SVG };
    let acc_label = match a.as_str() {
        "Free" => say(lang, "Free", "Grátis"),
        "Premium" => "Premium",
        _ => say(lang, "All access", "Todos os acessos"),
    };

    let mut cats_html = String::new();
    let mut mobile_opts = String::new();
    for c in &page_data.category_list {
        let lbl = if c.name == "All designs" { say(lang, "All", "Todas") } else { &c.label };
        let icon = category_icon_svg(&c.name);
        let _ = write!(
            cats_html,
            r###"<button type="submit" name="category" value="{}" data-filter-cat="{}" aria-pressed="{}">{icon}<span>{}</span><small class="category-count">{}</small></button>"###,
            esc(&c.name),
            esc(&c.name),
            c.selected,
            esc(lbl),
            c.count
        );
        let _ = write!(
            mobile_opts,
            r###"<button type="button" class="select-option" role="option" data-combo-value="{}" aria-selected="{}"><span class="select-option-icon">{icon}</span><span>{}</span><small class="category-count">{}</small></button>"###,
            esc(&c.name),
            c.selected,
            esc(lbl),
            c.count
        );
    }

    let cur_cat_icon = category_icon_svg(&page_data.state.category);
    let cur_cat_lbl = esc(if page_data.state.category == "All designs" {
        say(lang, "All", "Todas")
    } else {
        &page_data.state.category
    });

    format!(
        r###"<form class="catalog-toolbar" id="catalog-toolbar" action="{base_path}" method="get" data-base-path="{base_path}" data-live-catalog="true" data-home="{is_home}">
  {q_hidden}{lang_hidden}
  <div class="type-pills" role="group" aria-label="{aria_type}">
    <button type="submit" name="type" value="All" data-filter-type="All" aria-pressed="{t_all}">{LAYERS_SVG}<span>{lbl_all}</span></button>
    <button type="submit" name="type" value="Template" data-filter-type="Template" aria-pressed="{t_tpl}">{GLOBE_SVG}<span>{lbl_web}</span></button>
    <button type="submit" name="type" value="Component" data-filter-type="Component" aria-pressed="{t_cmp}">{PUZZLE_SVG}<span>{lbl_cmp}</span></button>
  </div>

  <div class="toolbar-center">
    <div class="select-control" data-combobox="sort">
      <button type="button" class="select-trigger" role="combobox" aria-label="{aria_sort}" aria-haspopup="listbox" aria-expanded="false" aria-controls="sort-listbox" id="sort-trigger">
        <span data-combo-icon>{sort_icon}</span><span data-combo-label>{sort_label}</span>{CHEVRON_SVG}
      </button>
      <div class="select-popover" id="sort-listbox" role="listbox" aria-label="{aria_sort}" hidden>
        <button type="button" class="select-option" role="option" data-combo-value="Featured" aria-selected="{s_feat}"><span class="select-option-icon">{STAR_SVG}</span><span>{lbl_feat}</span></button>
        <button type="button" class="select-option" role="option" data-combo-value="Recent" aria-selected="{s_rec}"><span class="select-option-icon">{CLOCK_SVG}</span><span>{lbl_rec}</span></button>
        <button type="button" class="select-option" role="option" data-combo-value="Popular" aria-selected="{s_pop}"><span class="select-option-icon">{FLAME_SVG}</span><span>{lbl_pop}</span></button>
      </div>
    </div>

    <div class="category-zone" id="category-zone">
      <div class="category-strip" role="group" aria-label="{aria_cat}" id="category-strip">{cats_html}</div>
      <div class="category-more-wrap" id="category-more-wrap" hidden>
        <button type="button" class="category-more-btn" id="category-more-btn" role="combobox" aria-haspopup="listbox" aria-expanded="false" aria-controls="category-overflow-menu" aria-label="{aria_more}">+</button>
        <div class="category-overflow-menu select-popover" id="category-overflow-menu" role="listbox" aria-label="{aria_more}" hidden></div>
      </div>
    </div>

    <div class="select-control category-mobile" data-combobox="category">
      <button type="button" class="select-trigger" role="combobox" aria-label="{aria_cat}" aria-haspopup="listbox" aria-expanded="false" aria-controls="mobile-cat-listbox" id="mobile-cat-trigger">
        <span data-combo-icon>{cur_cat_icon}</span><span data-combo-label>{cur_cat_lbl}</span>{CHEVRON_SVG}
      </button>
      <div class="select-popover" id="mobile-cat-listbox" role="listbox" aria-label="{aria_cat}" hidden>{mobile_opts}</div>
    </div>
  </div>

  <div class="access-actions">
    <div class="select-control" data-combobox="access">
      <button type="button" class="select-trigger" role="combobox" aria-label="{aria_access}" aria-haspopup="listbox" aria-expanded="false" aria-controls="access-listbox" id="access-trigger">
        <span data-combo-icon>{acc_icon}</span><span data-combo-label>{acc_label}</span>{CHEVRON_SVG}
      </button>
      <div class="select-popover" id="access-listbox" role="listbox" aria-label="{aria_access}" hidden>
        <button type="button" class="select-option" role="option" data-combo-value="All" aria-selected="{a_all}"><span class="select-option-icon">{SLIDERS_SVG}</span><span>{lbl_acc_all}</span></button>
        <button type="button" class="select-option" role="option" data-combo-value="Free" aria-selected="{a_free}"><span class="select-option-icon">{GIFT_SVG}</span><span>{lbl_free}</span></button>
        <button type="button" class="select-option" role="option" data-combo-value="Premium" aria-selected="{a_prem}"><span class="select-option-icon">{CROWN_SVG}</span><span>Premium</span></button>
      </div>
    </div>
    <button type="button" class="clear-filters" id="clear-filters-btn">{CLEAR_SVG}<span>{lbl_clear}</span></button>
  </div>
</form>
<div id="catalog-summary" class="sr-only" role="status" aria-live="polite" aria-atomic="true">{loaded} items loaded, {total} matching.</div>
<div id="catalog-error" class="empty-state" role="alert" hidden>
  <h2>{err_title}</h2>
  <p>{err_desc}</p>
  <button type="button" class="button secondary" id="catalog-retry-btn">{err_retry}</button>
</div>"###,
        is_home = if base_path == "/" { "1" } else { "0" },
        t_all = t == "All",
        t_tpl = t == "Template",
        t_cmp = t == "Component",
        s_feat = s == "Featured",
        s_rec = s == "Recent",
        s_pop = s == "Popular",
        a_all = a == "All",
        a_free = a == "Free",
        a_prem = a == "Premium",
        aria_type = say(lang, "Resource type", "Tipo de recurso"),
        aria_sort = say(lang, "Sort by", "Ordenar por"),
        aria_cat = say(lang, "Categories", "Categorias"),
        aria_more = say(lang, "More categories", "Mais categorias"),
        aria_access = say(lang, "Original tier", "Acesso"),
        lbl_all = say(lang, "All", "Todos"),
        lbl_web = say(lang, "Websites", "Sites"),
        lbl_cmp = say(lang, "Components", "Componentes"),
        lbl_feat = say(lang, "Featured", "Destaques"),
        lbl_rec = say(lang, "Recent", "Recentes"),
        lbl_pop = say(lang, "Popular", "Populares"),
        lbl_acc_all = say(lang, "All access", "Todos os acessos"),
        lbl_free = say(lang, "Free", "Grátis"),
        lbl_clear = say(lang, "Clear all", "Limpar tudo"),
        loaded = page_data.items.len(),
        total = page_data.total,
        err_title = say(lang, "Library unavailable", "Biblioteca indisponível"),
        err_desc = say(lang, "Please try again.", "Tente novamente."),
        err_retry = say(lang, "Try again", "Tentar novamente"),
    )
}

fn render_grid(items: &[CatalogItem], from_url: &str, lang: &str) -> String {
    let mut out = String::new();
    for (idx, item) in items.iter().enumerate() {
        out.push_str(&render_card(item, idx, from_url, lang));
    }
    out
}

pub fn render_home(
    stats: &CatalogStats,
    page_data: &CatalogPage,
    explore_links: &[String],
    mosaic_urls: &[String],
    lang: &str,
    rocks_hero: bool,
) -> String {
    let from_url = with_lang(&page_data.state.href("/"), lang);
    let toolbar = render_toolbar(page_data, "/", lang);
    let grid = render_grid(&page_data.items, &from_url, lang);
    let line = section_line();
    let tools = tool_strip_html("stack");
    let more = if page_data.total > page_data.items.len() {
        format!(
            r###"<div class="catalog-more" id="catalog-more"><a class="button secondary" href="{}">{}</a></div>"###,
            with_lang(&page_data.state.href("/library"), lang),
            say(lang, &format!("Explore all {} prompts", page_data.total), &format!("Explorar todos os {} prompts", page_data.total))
        )
    } else {
        r###"<div class="catalog-more" id="catalog-more" hidden></div>"###.to_string()
    };

    let mut mosaic_html = String::new();
    for url in mosaic_urls {
        let _ = write!(mosaic_html, r###"<img src="{}" alt="" loading="lazy" />"###, esc(url));
    }

    let hero_stage = if rocks_hero {
        r###"<div class="rocks-stage" aria-hidden="true"><canvas id="rocks-canvas"></canvas></div>"###
    } else {
        r###"<div class="chrome-stage" id="chrome-stage" aria-hidden="true"><div class="chrome-fallback">
      <span class="css-cube cube-0"><i></i><i></i><i></i><i></i><i></i><i></i></span>
      <span class="css-cube cube-1"><i></i><i></i><i></i><i></i><i></i><i></i></span>
      <span class="css-cube cube-2"><i></i><i></i><i></i><i></i><i></i><i></i></span>
      <span class="css-cube cube-3"><i></i><i></i><i></i><i></i><i></i><i></i></span>
      <span class="css-cube cube-4"><i></i><i></i><i></i><i></i><i></i><i></i></span>
      <span class="css-cube cube-5"><i></i><i></i><i></i><i></i><i></i><i></i></span>
      <span class="css-cube cube-6"><i></i><i></i><i></i><i></i><i></i><i></i></span>
      <span class="css-cube cube-7"><i></i><i></i><i></i><i></i><i></i><i></i></span>
      <span class="css-cube cube-8"><i></i><i></i><i></i><i></i><i></i><i></i></span>
      <span class="css-cube cube-9"><i></i><i></i><i></i><i></i><i></i><i></i></span>
      <span class="css-cube cube-10"><i></i><i></i><i></i><i></i><i></i><i></i></span>
      <span class="css-cube cube-11"><i></i><i></i><i></i><i></i><i></i><i></i></span>
    </div></div>"###
    };
    let rocks_toggle = if rocks_hero {
        format!(r###"<a class="rocks-exit" href="{}">{}</a>"###, with_lang("/", lang), say(lang, "Back to original", "Voltar ao original"))
    } else {
        format!(r###"<a class="rocks-exit" href="{}">{}</a>"###, with_lang("/?hero=rocks", lang), say(lang, "Rocks hero", "Hero rocks"))
    };

    let body = format!(
        r###"<main id="main" class="closing-cta-page">
  <div id="top"></div>
  <section class="{hero_cls}" id="hero">
    {hero_stage}
    <div class="hero-content">
      {tools}
      <h1>{hero_h1}</h1>
      <p>{hero_p}</p>
      <div class="hero-actions">
        <a class="button white" href="{lib_href}">{cta_lib}</a>
        <a class="button subtle" href="{free_href}">{cta_free} ({free})</a>
      </div>
    </div>
    {rocks_toggle}
  </section>

  {line}

  <section id="library" class="library-section" aria-label="Prompt library">
    {home_tabs}
    {toolbar}
    <div class="catalog-grid" id="catalog-grid">{grid}</div>
    <div class="empty-state" id="catalog-empty"{home_empty_hidden}><h2>No designs found.</h2><p>Try another search or clear your filters.</p><button type="button" class="button white" data-empty-clear>Clear all</button></div>
    {more}
  </section>

  {line}

  <section class="pricing-section section-inset" id="access">
    <div class="section-heading centered">
      <h2>{acc_h2}</h2>
      <p>{acc_p}</p>
    </div>
    <div class="pricing-grid">
      <article class="price-card">
        <div class="plan-heading"><h3>Free Tier</h3></div>
        <p class="plan-intro">Clean open components and templates ready to copy.</p>
        <div class="price">{free}</div>
        <p class="plan-period">prompts · $0 forever</p>
        <a class="button secondary full" href="{free_href}">Browse Free tier</a>
        <ul>
          <li><div><span class="chk">{CHECK_14_SVG}</span><span>Full 8-section structured prompt</span></div></li>
          <li><div><span class="chk">{CHECK_14_SVG}</span><span>Concrete hex palette &amp; font pairing</span></div></li>
          <li><div><span class="chk">{CHECK_14_SVG}</span><span>Instant copy &amp; .txt download</span></div></li>
          <li><div><span class="chk">{CHECK_14_SVG}</span><span>No account or cookies required</span></div></li>
        </ul>
      </article>
      <article class="price-card lifetime">
        <span class="lifetime-top-line" aria-hidden="true"></span>
        <div class="plan-heading"><h3>Full Open Library</h3><span class="lifetime-label">All Unlocked</span></div>
        <p class="plan-intro">Every single template and component unlocked locally.</p>
        <div class="price">{total}</div>
        <p class="plan-period">{vis_verified} visually tested · {verified} structural</p>
        <a class="button white full" href="{lib_href}">Explore all prompts</a>
        <ul>
          <li><div><span class="chk">{CHECK_14_SVG}</span><span>{templates} Website Templates</span></div></li>
          <li><div><span class="chk">{CHECK_14_SVG}</span><span>{components} Interactive UI Components</span></div></li>
          <li><div><span class="chk">{CHECK_14_SVG}</span><span>{categories} cross-filtered categories</span></div></li>
          <li><div><span class="chk">{CHECK_14_SVG}</span><span>Exact Featured / Recent / Popular sorts</span></div></li>
          <li><div><span class="chk">{CHECK_14_SVG}</span><span>Built-in MCP server (<code>vantyx --mcp</code>)</span></div></li>
          <li><div><span class="chk">{CHECK_14_SVG}</span><span>Zero daily copy limits · MIT License</span></div></li>
        </ul>
      </article>
      <article class="price-card">
        <div class="plan-heading"><h3>Premium Tier</h3></div>
        <p class="plan-intro">High-concept flagship layouts, unlocked with no sign-in.</p>
        <div class="price">{premium}</div>
        <p class="plan-period">prompts · $0 forever</p>
        <a class="button secondary full" href="{prem_href}">Browse Premium tier</a>
        <ul>
          <li><div><span class="chk">{CHECK_14_SVG}</span><span>Full 8-section architectural blueprint</span></div></li>
          <li><div><span class="chk">{CHECK_14_SVG}</span><span>Motion &amp; reduced-motion rules</span></div></li>
          <li><div><span class="chk">{CHECK_14_SVG}</span><span>Responsive 1440px → 390px specs</span></div></li>
          <li><div><span class="chk">{CHECK_14_SVG}</span><span>WCAG keyboard &amp; focus checks</span></div></li>
        </ul>
      </article>
    </div>
    <div class="catalog-more">
      <a class="button secondary small" href="{price_cmp_href}">{cmp_btn}</a>
    </div>
  </section>

  <section class="how-section section-inset" id="how-it-works">
    <div class="section-heading centered">
      <span class="section-kicker">{how_kicker}</span>
      <h2>{how_h2}</h2>
    </div>
    <div class="process-list">
      <article class="highlight-card-group"><div class="highlight-card"><div class="highlight-card-atmosphere"><div class="highlight-card-wash"></div><div class="highlight-card-orb highlight-card-orb-primary"></div><div class="highlight-card-orb highlight-card-orb-secondary"></div></div><div class="highlight-card-content"><div class="highlight-card-icon"><span class="highlight-card-icon-ring"></span><span class="highlight-card-icon-ring highlight-card-icon-ring-delayed"></span><span class="highlight-card-icon-core">{LAYERS_24_SVG}</span></div><h3>Find your starting point</h3><p>Browse full website directions or isolated interactive components by category, type, and tier.</p><ul><li>{CHECK_14_SVG}<span>Filter with live cross-counts</span></li><li>{CHECK_14_SVG}<span>Preview desktop &amp; mobile</span></li></ul><div class="highlight-card-divider"></div><div class="highlight-card-dots"><span></span><span></span><span></span></div></div></div></article>
      <article class="highlight-card-group"><div class="highlight-card"><div class="highlight-card-atmosphere"><div class="highlight-card-wash"></div><div class="highlight-card-orb highlight-card-orb-primary"></div><div class="highlight-card-orb highlight-card-orb-secondary"></div></div><div class="highlight-card-content"><div class="highlight-card-icon"><span class="highlight-card-icon-ring"></span><span class="highlight-card-icon-ring highlight-card-icon-ring-delayed"></span><span class="highlight-card-icon-core">{COPY_24_SVG}</span></div><h3>Get the full prompt</h3><p>Every entry ships with an 8-section verified prompt: layout, hex palette, typography, motion, and acceptance checks.</p><ul><li>{CHECK_14_SVG}<span>One-click copy to clipboard</span></li><li>{CHECK_14_SVG}<span>Download clean .txt spec</span></li></ul><div class="highlight-card-divider"></div><div class="highlight-card-dots"><span></span><span></span><span></span></div></div></div></article>
      <article class="highlight-card-group"><div class="highlight-card"><div class="highlight-card-atmosphere"><div class="highlight-card-wash"></div><div class="highlight-card-orb highlight-card-orb-primary"></div><div class="highlight-card-orb highlight-card-orb-secondary"></div></div><div class="highlight-card-content"><div class="highlight-card-icon"><span class="highlight-card-icon-ring"></span><span class="highlight-card-icon-ring highlight-card-icon-ring-delayed"></span><span class="highlight-card-icon-core">{CODE_XML_24_SVG}</span></div><h3>Bring it to your AI</h3><p>Paste directly into Claude, Cursor, Codex, Lovable, Bolt, or v0 — or connect via built-in MCP.</p><ul><li>{CHECK_14_SVG}<span>Structured 8-part instructions</span></li><li>{CHECK_14_SVG}<span>Built-in self-test checklist</span></li></ul><div class="highlight-card-divider"></div><div class="highlight-card-dots"><span></span><span></span><span></span></div></div></div></article>
      <article class="highlight-card-group"><div class="highlight-card"><div class="highlight-card-atmosphere"><div class="highlight-card-wash"></div><div class="highlight-card-orb highlight-card-orb-primary"></div><div class="highlight-card-orb highlight-card-orb-secondary"></div></div><div class="highlight-card-content"><div class="highlight-card-icon"><span class="highlight-card-icon-ring"></span><span class="highlight-card-icon-ring highlight-card-icon-ring-delayed"></span><span class="highlight-card-icon-core">{MONITOR_24_SVG}</span></div><h3>Make it yours</h3><p>Swap copy, imagery, brand colors, and interactive polish before shipping to production.</p><ul><li>{CHECK_14_SVG}<span>Your brand, your content</span></li><li>{CHECK_14_SVG}<span>Zero vendor lock-in</span></li></ul><div class="highlight-card-divider"></div><div class="highlight-card-dots"><span></span><span></span><span></span></div></div></div></article>
    </div>
  </section>

  {line}

  <section class="faq-section section-inset" id="faq">
    <div class="section-heading">
      <h2>{faq_h2}</h2>
      <p>The library, the Rust architecture, MCP support, and verification.</p>
    </div>
    <div class="faq-list">
      <details><summary>What is Vantyx?{PLUS_SVG}</summary><p>An open-source, 100% Rust prompt catalog built with Axum. It serves {total} website template and UI component blueprints with instant search, cross-filtered categories, and zero login walls.</p></details>
      <details><summary>Can I use Vantyx through MCP?{PLUS_SVG}</summary><p>Yes! Run <code>vantyx --mcp</code> to launch the built-in stdio MCP server so AI assistants can search prompts, list categories, inspect stats, and fetch full verified prompts directly.</p></details>
      <details><summary>How are the prompts verified?{PLUS_SVG}</summary><p>We use honest two-tier verification: <strong>Structural Checks</strong> run automatically on all {total} prompts via <code>cargo test</code> (8 sections, hex palette tokens, 1440px/390px breakpoints, reduced-motion, a11y, zero stubs, unique SHA-256 hash). <strong>Visually Tested</strong> prompts ({vis_verified} flagship designs so far) are additionally built into live prototypes, screenshotted in headless Chrome at desktop &amp; mobile widths, visually compared against the reference preview, and iterated until layout, colors, and UI details match.</p></details>
      <details><summary>Do I need an account or API key?{PLUS_SVG}</summary><p>No. Every prompt is free to view, copy, and download with no sign-in, no subscription, and no daily copy limit. Liked designs are saved locally in your browser.</p></details>
      <details><summary>Can I run Vantyx locally?{PLUS_SVG}</summary><p>Yes — just run <code>cargo run --release</code>. Everything is compiled directly into one single native Rust binary.</p></details>
    </div>
  </section>

  <section class="closing-cta closing-cta--mosaic" id="closing-cta">
    <div class="closing-mosaic" id="closing-mosaic" aria-hidden="true">{mosaic_html}</div>
    <div class="closing-overlay" aria-hidden="true"></div>
    <div class="closing-copy">
      <h2>{close_h2}</h2>
      <p>{total} verified templates and components. 100% Rust. Zero sign-in.</p>
      <div class="closing-actions">
        <a class="button white" href="{lib_href}">{cta_lib}</a>
        <a class="button secondary" href="{liked_href}">{cta_liked}</a>
      </div>
    </div>
    <button type="button" class="closing-video-toggle" id="closing-motion-toggle" aria-label="Pause background motion" aria-pressed="false">{PAUSE_SVG}</button>
  </section>
</main>"###,
        hero_cls = if rocks_hero { "hero rocks-hero" } else { "hero" },
        home_tabs = render_collection_tabs(&page_data.state.category, &page_data.state.sort, stats.total, lang),
        home_empty_hidden = if page_data.total == 0 { "" } else { " hidden" },
        hero_h1 = say(lang, "Great websites start<br/>with a great prompt.", "Grandes sites começam<br/>com um grande prompt."),
        hero_p = say(lang, &format!("{} verified website template and UI component prompts.<br/>100% open-source Rust. Zero sign-in. Zero paywall.", stats.total), &format!("{} prompts verificados de sites e componentes.<br/>100% Rust open-source. Zero login. Zero paywall.", stats.total)),
        cta_lib = say(lang, "Explore the library", "Explorar a biblioteca"),
        cta_free = say(lang, "Free tier", "Grátis"),
        cta_liked = say(lang, "Liked designs", "Designs curtidos"),
        acc_h2 = say(lang, "Everything open. Zero sign-in.", "Tudo aberto. Zero login."),
        acc_p = say(lang, "Honest two-tier QA: flagship prompts are visually built, screenshotted, and iterated in Chrome; all others pass automated Rust structural checks.", "QA honesto em duas camadas: prompts principais são testados visualmente no Chrome; os demais passam por checagens estruturais em Rust."),
        cmp_btn = say(lang, "Compare everything included", "Comparar tudo incluído"),
        how_kicker = say(lang, "How it Works", "Como funciona"),
        how_h2 = say(lang, "Find it. Prompt it. Make it yours.", "Encontre. Use o prompt. Dê seu toque."),
        faq_h2 = say(lang, "A few things to know.", "Algumas dúvidas, respondidas."),
        close_h2 = say(lang, "Your next website<br/>starts with a prompt.", "Seu próximo site<br/>começa com um prompt."),
        lib_href = with_lang("/library", lang),
        free_href = with_lang("/library?access=Free", lang),
        prem_href = with_lang("/library?access=Premium", lang),
        liked_href = with_lang("/liked", lang),
        price_cmp_href = format!("{}#compare", with_lang("/pricing", lang)),
        total = stats.total,
        free = stats.free,
        premium = stats.premium,
        templates = stats.templates,
        components = stats.components,
        categories = stats.categories,
        verified = stats.verified,
        vis_verified = stats.visual_verified,
    );

    render_layout("Vantyx | A better place to start", "home", &page_data.state.q, explore_links, lang, rocks_hero, &body)
}

pub fn render_library(stats: &CatalogStats, page_data: &CatalogPage, explore_links: &[String], lang: &str) -> String {
    let mut hidden_inputs = String::new();
    if page_data.state.item_type != "All" {
        let _ = write!(hidden_inputs, r###"<input type="hidden" name="type" value="{}" />"###, esc(&page_data.state.item_type));
    }
    if page_data.state.category != "All designs" {
        let _ = write!(hidden_inputs, r###"<input type="hidden" name="category" value="{}" />"###, esc(&page_data.state.category));
    }
    if page_data.state.access != "All" {
        let _ = write!(hidden_inputs, r###"<input type="hidden" name="access" value="{}" />"###, esc(&page_data.state.access));
    }
    if page_data.state.sort != "Featured" {
        let _ = write!(hidden_inputs, r###"<input type="hidden" name="sort" value="{}" />"###, esc(&page_data.state.sort));
    }
    if lang == "pt" {
        hidden_inputs.push_str(r###"<input type="hidden" name="lang" value="pt" />"###);
    }

    let from_url = with_lang(&page_data.state.href("/library"), lang);
    let toolbar = render_toolbar(page_data, "/library", lang);
    let grid = render_grid(&page_data.items, &from_url, lang);
    let load_more = if page_data.has_more {
        format!(
            r###"<div class="catalog-load-more" id="load-more-wrap" data-next-page="{}" data-total="{}"><a class="button secondary small" id="load-more-btn" href="{}">Load more ({}/{})</a></div>"###,
            page_data.page + 1,
            page_data.total,
            esc(&with_lang(&page_data.state.next_page_href("/library"), lang)),
            page_data.items.len(),
            page_data.total
        )
    } else {
        r###"<div class="catalog-load-more" id="load-more-wrap" hidden></div>"###.to_string()
    };
    let empty = if page_data.total == 0 {
        format!(r###"<div class="empty-state" id="catalog-empty"><h2>No designs found.</h2><p>Try another search or clear your filters.</p><a class="button white" href="{}">Clear all</a></div>"###, with_lang("/library", lang))
    } else {
        r###"<div class="empty-state" id="catalog-empty" hidden><h2>No designs found.</h2><p>Try another search or clear your filters.</p><a class="button white" href="/library">Clear all</a></div>"###.to_string()
    };

    let body = format!(
        r###"<main id="main">
  <div id="top"></div>
  <header class="library-hero">
    <h1>{h1}</h1>
    <p>{vis_verified} visually tested · {total} total ({templates} websites, {components} components). Free · Zero sign-in.</p>
  </header>
  <section id="library" class="library-section" aria-label="Prompt library">
    <form class="library-search" action="/library" method="get" data-live-search-form>
      {SEARCH_SVG_18}
      {hidden_inputs}
      <input id="library-catalog-search" type="search" name="q" value="{q}" maxlength="120" placeholder="{ph}" aria-label="Search prompts" />
    </form>
    {lib_tabs}
    {toolbar}
    <div class="catalog-grid" id="catalog-grid" data-infinite="true">{grid}</div>
    {load_more}
    {empty}
  </section>
</main>"###,
        h1 = say(lang, "Find your next starting point.", "Encontre seu próximo ponto de partida."),
        ph = say(lang, "Find your next starting point...", "Encontre seu próximo ponto de partida..."),
        total = stats.total,
        vis_verified = stats.visual_verified,
        templates = stats.templates,
        components = stats.components,
        q = esc(&page_data.state.q),
        lib_tabs = render_collection_tabs(&page_data.state.category, &page_data.state.sort, stats.total, lang),
    );

    render_layout("Library | Vantyx", "library", &page_data.state.q, explore_links, lang, false, &body)
}

pub fn render_liked(stats: &CatalogStats, explore_links: &[String], lang: &str) -> String {
    let body = format!(
        r###"<main id="main">
  <div id="top"></div>
  <header class="library-hero"><h1>{h1}</h1><p>{p}</p></header>
  <section class="library-section" aria-label="Liked designs">
    <div id="liked-grid" class="catalog-grid" data-liked-view></div>
    <div id="liked-empty" class="empty-state" hidden>
      <h2>No liked designs yet.</h2>
      <p>Tap the heart on any design to save it here. Browse all {total} prompts anytime.</p>
      <a class="button white" href="{lib_href}">Explore the library</a>
    </div>
  </section>
  <section class="library-section" aria-label="Recent copy history">
    <div class="related-heading"><h2>Recently copied</h2><a class="text-link" href="/restyle">Open Restyle Studio ↗</a></div>
    <div id="copy-history-list" class="history-grid"><p class="studio-muted">Prompts you copy will appear here locally.</p></div>
  </section>
</main>"###,
        h1 = say(lang, "Your liked designs.", "Seus designs curtidos."),
        p = say(lang, "Saved locally in your browser — no account required.", "Salvos localmente no seu navegador — sem login."),
        lib_href = with_lang("/library", lang),
        total = stats.total,
    );
    render_layout("Liked designs | Vantyx", "liked", "", explore_links, lang, false, &body)
}

pub fn render_pricing(stats: &CatalogStats, explore_links: &[String], lang: &str) -> String {
    let body = format!(
        r###"<main id="main" class="subpage-main">
  <div id="top"></div>
  <header class="library-hero centered-hero">
    <h1>{h1}</h1>
    <p>Every feature, template, component, and MCP tool is unlocked locally — $0 forever.</p>
  </header>
  <section id="compare" class="compare-section section-inset">
    <div class="compare-table-wrap">
      <table class="compare-table">
        <thead><tr><th>Feature</th><th>Free Tier ({free})</th><th>Premium Tier ({premium})</th><th>Vantyx Local</th></tr></thead>
        <tbody>
          <tr><td>Website templates</td><td>✓ Included</td><td>✓ Included</td><td>✓ All {templates}</td></tr>
          <tr><td>UI components</td><td>✓ Included</td><td>✓ Included</td><td>✓ All {components}</td></tr>
          <tr><td>Structural 8-section checks</td><td>✓ Passed</td><td>✓ Passed</td><td>✓ {verified}/{total}</td></tr>
          <tr><td>Visual build + screenshot QA</td><td>Core set</td><td>Core set</td><td>✓ {vis_verified} tested</td></tr>
          <tr><td>Daily copy limit</td><td>Unlimited</td><td>Unlimited</td><td>Unlimited</td></tr>
          <tr><td>Download <code>.txt</code> spec</td><td>✓</td><td>✓</td><td>✓</td></tr>
          <tr><td>Built-in MCP server (<code>--mcp</code>)</td><td>✓</td><td>✓</td><td>✓</td></tr>
          <tr><td>Account / sign-in required</td><td>No</td><td>No</td><td>No</td></tr>
          <tr><td>License</td><td>MIT</td><td>MIT</td><td>MIT</td></tr>
        </tbody>
      </table>
    </div>
  </section>
  <section id="single-prompt" class="single-offer section-inset">
    <div>
      <h3>Need just one prompt in your AI?</h3>
      <p>Use the MCP tool <code>vantyx_get_prompt</code> with any slug or download directly from <code>/api/items/:slug/download</code>.</p>
    </div>
    <a class="button white" href="{lib_href}">Browse all {total} prompts</a>
  </section>
</main>"###,
        h1 = say(lang, "Open access. Everything included.", "Acesso aberto. Tudo incluído."),
        free = stats.free,
        premium = stats.premium,
        templates = stats.templates,
        components = stats.components,
        verified = stats.verified,
        vis_verified = stats.visual_verified,
        total = stats.total,
        lib_href = with_lang("/library", lang),
    );
    render_layout("Access & Compare | Vantyx", "pricing", "", explore_links, lang, false, &body)
}

pub fn render_contact(explore_links: &[String], lang: &str) -> String {
    let body = format!(
        r###"<main id="main" class="subpage-main">
  <div id="top"></div>
  <div class="contact-layout section-inset">
    <div class="contact-copy">
      <span class="section-kicker">{kicker}</span>
      <h1>{h1}</h1>
      <p>Questions about the catalog, MCP server setup, or contributing new verified prompts? Send a note below.</p>
      <dl class="contact-facts">
        <div><dt>MCP Command</dt><dd><code>vantyx --mcp</code></dd></div>
        <div><dt>License</dt><dd>MIT Open Source</dd></div>
        <div><dt>Response</dt><dd>Validated via <code>POST /api/contact</code></dd></div>
      </dl>
    </div>
    <form class="contact-form" id="contact-form" novalidate>
      <label><span>Name <small id="count-name">0/100</small></span><input type="text" name="name" maxlength="100" required placeholder="Your name" /></label>
      <label><span>Email <small id="count-email">0/254</small></span><input type="email" name="email" maxlength="254" required placeholder="you@example.com" /></label>
      <label><span>Topic</span>
        <select name="topic" class="pill-select full-select" required>
          <option value="library">Templates and prompts</option>
          <option value="account">Account and access</option>
          <option value="billing">Plans and billing</option>
          <option value="technical">Technical issue</option>
          <option value="partnership">Partnerships</option>
          <option value="feedback">Suggestions and feedback</option>
          <option value="other">Other topic</option>
        </select>
      </label>
      <label><span>Message <small id="count-message">0/4000</small></span><textarea name="message" rows="5" maxlength="4000" required placeholder="Tell us how we can help..."></textarea></label>
      <button type="submit" class="button white full" id="contact-submit-btn">Send message</button>
      <p class="contact-feedback" id="contact-feedback" role="status" aria-live="polite"></p>
    </form>
  </div>
</main>"###,
        kicker = say(lang, "Contact", "Contato"),
        h1 = say(lang, "Let's talk.", "Vamos conversar."),
    );
    render_layout("Contact | Vantyx", "contact", "", explore_links, lang, false, &body)
}

pub fn render_legal(kind: &str, explore_links: &[String], lang: &str) -> String {
    let (title, h1, sections) = if kind == "privacy" {
        (
            "Privacy policy | Vantyx",
            "Privacy policy",
            r###"<section><h2>1. Zero Tracking</h2><p>Vantyx runs locally with zero analytics pixels, zero cookies, and zero third-party ad trackers.</p></section>
<section><h2>2. Local Browser Storage</h2><p>Your liked designs are saved exclusively in your own browser via <code>localStorage</code> (<code>vantyx:liked:v1</code>). Nothing leaves your device.</p></section>
<section><h2>3. Contact Form</h2><p>The local <code>/api/contact</code> endpoint validates input in memory and does not persist personal information.</p></section>"###,
        )
    } else {
        (
            "Terms of use | Vantyx",
            "Terms of use",
            r###"<section><h2>1. MIT Open-Source License</h2><p>The Vantyx source code and original prompts are provided under the MIT License for personal and commercial projects.</p></section>
<section><h2>2. Use with AI Workflows</h2><p>Review, adapt, and verify all generated code, accessibility, and branding before deploying to production.</p></section>
<section><h2>3. No Warranty</h2><p>The software is provided &ldquo;as is&rdquo;, without warranty of any kind.</p></section>"###,
        )
    };
    let body = format!(
        r###"<main id="main" class="legal-main section-inset"><div id="top"></div><h1>{h1}</h1><p class="legal-updated">Last updated: December 2026</p>{sections}<a class="button secondary small" href="{}">Back to library</a></main>"###,
        with_lang("/library", lang)
    );
    render_layout(title, "", "", explore_links, lang, false, &body)
}

pub fn render_detail(
    item: &CatalogItem,
    related: &[CatalogItem],
    explore_links: &[String],
    return_to: &str,
    lang: &str,
) -> String {
    let title = esc(&item.title);
    let cat = esc(&item.category);
    let id = esc(&item.id);
    let item_id = esc(&item.item_id);
    let desc = esc(&item.description);
    let prompt = esc(&item.prompt);
    let line = section_line();
    let tools = tool_strip_html("default");

    let img_html = match item.image_url() {
        Some(url) => format!(r###"<img class="catalog-media" src="{}" alt="{title} preview" loading="eager" width="1600" height="900" onerror="this.style.display='none'" />"###, esc(url)),
        None => String::new(),
    };
    let vid_html = match item.video_url() {
        Some(url) => format!(r###"<video class="catalog-media catalog-media-video" muted playsinline autoplay loop preload="metadata" width="1600" height="900" src="{}" aria-hidden="true"></video>"###, esc(url)),
        None => String::new(),
    };
    let new_badge = if item.is_new { r###"<span class="card-new-badge">New</span>"### } else { "" };
    let tags_html = if item.tags.is_empty() {
        String::new()
    } else {
        let mut s = String::from(r###"<div class="detail-tags">"###);
        for t in &item.tags {
            let _ = write!(s, "<span>{}</span>", esc(t));
        }
        s.push_str("</div>");
        s
    };

    let related_grid = render_grid(related, return_to, lang);
    let access_cls = if item.is_premium() { "premium" } else { "free" };
    let (badge_cls, badge_lbl, verify_fact, prompt_heading, notes_html) = if item.visual_verified {
        (
            "verified-pill",
            format!("✓ Visually Tested · {}/100", item.visual_score),
            format!("{}/100 · Visually Tested", item.visual_score),
            "Visually Tested Prompt",
            format!(r###"<p class="visual-notes-bar"><strong>Visual QA:</strong> {}</p>"###, esc(&item.visual_notes)),
        )
    } else {
        (
            "verified-pill structural",
            "Structural Only".to_string(),
            "Structural Check Only".to_string(),
            "Prompt Blueprint",
            r###"<p class="visual-notes-bar pending">Automated 8-section structural checks passed. Real headless-browser visual build-test pending for this entry.</p>"###.to_string(),
        )
    };

    let body = format!(
        r###"<main id="main" class="detail-main">
  <div id="top"></div>
  <nav class="breadcrumb" aria-label="Breadcrumb">
    <a href="{return_to}"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="m15 18-6-6 6-6"/></svg>{lbl_lib}</a>
    <span>/</span><span>{cat}</span><span>/</span><span>{title}</span>
  </nav>

  <div class="detail-layout">
    <div class="detail-visual">
      <div class="preview-toolbar">
        <div role="group" aria-label="Preview viewport">
          <button type="button" data-preview-mode="desktop" aria-pressed="true" aria-label="Desktop preview">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect width="20" height="14" x="2" y="3" rx="2"/><path d="M8 21h8M12 17v4"/></svg>
          </button>
          <button type="button" data-preview-mode="mobile" aria-pressed="false" aria-label="Mobile preview">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect width="12" height="20" x="6" y="2" rx="2"/><path d="M12 18h.01"/></svg>
          </button>
        </div>
      </div>

      <div class="detail-preview desktop" id="detail-preview" style="--card-bg: {bg}; --card-accent: {accent};">
        <div class="detail-preview-frame">
          {img_html}
          {vid_html}
          <div class="catalog-media-fallback" aria-hidden="true"><span>{title}</span><small>{cat}</small></div>
          {new_badge}
        </div>
      </div>

      <section class="prompt-panel" aria-label="Full AI Prompt">
        <div class="prompt-panel-head">
          <div>
            <h2>{prompt_heading}</h2>
            <small>Hash <code>{hash}</code></small>
          </div>
          <span class="{badge_cls}">{badge_lbl}</span>
        </div>
        {notes_html}
        <pre class="prompt-pre" id="full-prompt-text">{prompt}</pre>
      </section>
    </div>

    <aside class="detail-info">
      <div class="detail-category">
        <span>{itype} · {cat}</span>
        <span class="access-badge {access_cls}">{access}</span>
      </div>
      <h1>{title}</h1>
      <p class="detail-description">{desc}</p>
      {tags_html}
      <div class="detail-swatches" aria-label="Prompt color palette">
        <span class="swatch"><i style="background:{bg}"></i>{bg}</span>
        <span class="swatch"><i style="background:{surface}"></i>{surface}</span>
        <span class="swatch"><i style="background:{accent}"></i>{accent}</span>
      </div>

      <div class="detail-purchase">
        <div class="detail-price"><span class="unlocked-pill">Free · Unlocked</span><small>No sign-in, no limit</small></div>
        <button type="button" class="button white full" id="copy-prompt-btn" data-copy-target="full-prompt-text">{lbl_copy}</button>
        <div class="detail-action-row">
          <a class="button subtle full" href="/api/items/{id}/download" download="{id}-prompt.txt">{lbl_dl}</a>
          <button type="button" class="button subtle" id="copy-link-btn" aria-label="Copy link">{LINK_SVG}</button>
        </div>
        <div class="detail-action-row detail-studio-row">
          <a class="button secondary small full" href="/restyle?slug={id}">Restyle prompt</a>
          <a class="button secondary small full" href="/api/items/{id}/design-md" download="{id}-DESIGN.md">DESIGN.md</a>
        </div>
        <p class="detail-status" id="copy-status" role="status" aria-live="polite"></p>
      </div>

      <div class="detail-tools">
        <span>{lbl_workflow}</span>
        {tools}
      </div>

      <dl class="detail-facts">
        <div><dt>Format</dt><dd>Structured Markdown Prompt</dd></div>
        <div><dt>Type</dt><dd>{itype}</dd></div>
        <div><dt>Categories</dt><dd>{cats}</dd></div>
        <div><dt>Typography</dt><dd>{hf} / {bf}</dd></div>
        <div><dt>Verification</dt><dd>{verify_fact}</dd></div>
        <div><dt>Access</dt><dd>Free · No sign-in</dd></div>
      </dl>

      <button type="button" class="text-link like-design" data-like-btn data-like-variant="detail" data-item-id="{item_id}" data-base-likes="{likes}" aria-pressed="false">
        {HEART_SVG_16}
        <span><span data-like-label>{lbl_like}</span> (<span data-like-count>{likes}</span>)</span>
      </button>
      <p class="favorite-feedback" id="favorite-feedback" role="status" aria-live="polite"></p>

      <section class="detail-how">
        <h2>Make it your starting point.</h2>
        <div class="detail-steps">
          <div><span>01</span><h3>Copy the prompt</h3><p>One-click copy or download clean .txt spec.</p></div>
          <div><span>02</span><h3>Bring it to your AI</h3><p>Paste into Claude, Cursor, Codex, Lovable, Bolt, or v0.</p></div>
          <div><span>03</span><h3>Adapt to your brand</h3><p>Swap copy, assets, and review the built result.</p></div>
        </div>
      </section>
    </aside>
  </div>

  {line}

  <section class="related-section">
    <div class="related-heading"><h2>More to explore</h2><a class="text-link" href="{return_to}">View library ↗</a></div>
    <div class="catalog-grid">{related_grid}</div>
  </section>
</main>"###,
        return_to = esc(return_to),
        lbl_lib = say(lang, "Library", "Biblioteca"),
        lbl_copy = say(lang, "Copy full prompt", "Copiar prompt"),
        lbl_dl = say(lang, "Download .txt", "Baixar .txt"),
        lbl_like = say(lang, "Like design", "Curtir design"),
        lbl_workflow = say(lang, "Your AI workflow", "Seu fluxo com IA"),
        bg = esc(&item.bg_tone),
        surface = esc(&item.surface_tone),
        accent = esc(&item.accent),
        hash = esc(&item.prompt_hash),
        itype = esc(&item.item_type),
        access = esc(&item.access),
        cats = esc(&item.categories_joined()),
        hf = esc(&item.heading_font),
        bf = esc(&item.body_font),
        likes = item.likes,
    );

    render_layout(&format!("{} | Vantyx", item.title), "library", "", explore_links, lang, false, &body)
}

pub fn render_not_found(total: usize, explore_links: &[String], lang: &str) -> String {
    let body = format!(
        r###"<main id="main" class="empty-state"><h1>Design not found.</h1><p>Explore all {total} verified prompts in the library.</p><a class="button white" href="{}">Back to library</a></main>"###,
        with_lang("/library", lang)
    );
    render_layout("Not found | Vantyx", "library", "", explore_links, lang, false, &body)
}
