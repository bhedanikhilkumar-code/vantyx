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

const BRAND_GEM_SVG: &str = r###"<svg width="22" height="25" viewBox="0 0 32 36" fill="none"><path d="M16 1 30 10 26 29 16 35 3 26 2 10Z" fill="#f2f2f2"/><path d="m16 1-5 15 5 19 4-19Z" fill="#5c5c5c"/><path d="M2 10 11 16 16 1ZM20 16 30 10 26 29Z" fill="#a3a3a3"/></svg>"###;

const SEARCH_SVG_15: &str = r###"<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"###;
const SEARCH_SVG_18: &str = r###"<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"###;
const HEART_SVG_14: &str = r###"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/></svg>"###;
const HEART_SVG_16: &str = r###"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/></svg>"###;
const CROWN_SVG: &str = r###"<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M11.56 3.27a.5.5 0 0 1 .88 0l2.95 5.6a1 1 0 0 0 1.52.3L21.18 5.5a.5.5 0 0 1 .8.52l-2.83 10.25a1 1 0 0 1-.96.73H5.81a1 1 0 0 1-.96-.73L2.02 6.02a.5.5 0 0 1 .8-.52l4.27 3.67a1 1 0 0 0 1.52-.3Z"/><path d="M5 21h14"/></svg>"###;
const PLUS_SVG: &str = r###"<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 5v14M5 12h14"/></svg>"###;

fn section_line() -> &'static str {
    r###"<div class="section-line" aria-hidden="true"><span class="divider-highlight"></span><span class="divider-light"></span></div>"###
}

fn brand_lockup() -> String {
    format!(
        r###"<span class="vx-brand-lockup"><span class="vx-brand-gem" aria-hidden="true">{BRAND_GEM_SVG}</span><span class="vx-brand-word">VANTYX</span></span>"###
    )
}

fn render_layout(
    page_title: &str,
    active_nav: &str,
    q_value: &str,
    explore_links: &[String],
    body_html: &str,
) -> String {
    let header_cls = if active_nav == "home" {
        "site-header header-over-hero"
    } else {
        "site-header"
    };
    let lib_cls = if active_nav == "library" {
        "nav-current"
    } else {
        ""
    };
    let liked_cls = if active_nav == "liked" {
        " is-active"
    } else {
        ""
    };

    let mut explore_html = String::new();
    for cat in explore_links {
        let _ = write!(
            explore_html,
            r###"<li><a href="/library?category={}">{}</a></li>"###,
            url_encode(cat),
            esc(cat)
        );
    }

    let lockup = brand_lockup();
    let title_e = esc(page_title);
    let q_e = esc(q_value);
    let line = section_line();

    format!(
        r###"<!doctype html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>{title_e}</title>
  <meta name="description" content="Open-source Rust library of website templates and interactive UI component prompts — 100% free, zero sign-in." />
  <meta name="theme-color" content="#000000" />
  <link rel="icon" type="image/svg+xml" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 36'%3E%3Cpath d='M16 1 30 10 26 29 16 35 3 26 2 10Z' fill='%23f2f2f2'/%3E%3Cpath d='m16 1-5 15 5 19 4-19Z' fill='%235c5c5c'/%3E%3C/svg%3E" />
  <link rel="preconnect" href="https://fonts.googleapis.com" />
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
  <link href="https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:opsz,wght@12..96,400;12..96,500;12..96,600&family=Hanken+Grotesk:wght@400;500;600&display=swap" rel="stylesheet" />
  <link rel="stylesheet" href="/static/styles.css" />
</head>
<body>
  <a class="skip-link" href="#main">Skip to content</a>

  <header class="{header_cls}" id="site-header">
    <a class="brand" id="site-brand" href="/" aria-label="Vantyx Home">{lockup}</a>

    <nav class="nav-pill" aria-label="Main navigation">
      <a href="/library" class="{lib_cls}">Library</a>
      <a href="/#how-it-works">How it Works</a>
      <a href="/#access">All Free</a>
      <a href="/#faq">FAQ</a>
    </nav>

    <div class="header-actions">
      <form class="search-pill" role="search" action="/library" method="get">
        {SEARCH_SVG_15}
        <input id="nav-search" type="search" name="q" maxlength="120" value="{q_e}" placeholder="Search" aria-label="Search library" />
        <kbd>⌘ K</kbd>
      </form>

      <button type="button" class="mobile-search-trigger icon-button" id="mobile-search-btn" aria-label="Search library">
        {SEARCH_SVG_18}
      </button>

      <a class="button white small header-liked{liked_cls}" href="/liked" id="header-liked-link" aria-label="Liked designs">
        {HEART_SVG_14}
        <span id="header-liked-label">Liked</span>
      </a>

      <div class="mobile-menu-wrap">
        <button type="button" class="hamburger-trigger icon-button" id="mobile-menu-btn" aria-expanded="false" aria-controls="mobile-navigation" aria-label="Open menu">
          <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M4 5h16M4 12h16M4 19h16"/></svg>
        </button>
        <nav id="mobile-navigation" class="mobile-navigation" aria-label="Mobile navigation" hidden>
          <a href="/library">Library</a>
          <a href="/#how-it-works">How it Works</a>
          <a href="/#access">All Free</a>
          <a href="/#faq">FAQ</a>
          <a href="/liked">Liked</a>
        </nav>
      </div>
    </div>
  </header>

  <dialog id="search-dialog" class="notice-dialog search-dialog" aria-labelledby="search-dialog-title" closedby="any">
    <button type="button" class="icon-button close-dialog" id="search-dialog-close" aria-label="Close search">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M18 6 6 18M6 6l12 12"/></svg>
    </button>
    <h2 id="search-dialog-title">Find your next prompt.</h2>
    <form action="/library" method="get">
      <label class="library-search">
        {SEARCH_SVG_18}
        <input type="search" name="q" value="{q_e}" maxlength="120" placeholder="Search templates and components" aria-label="Search prompts" autofocus />
      </label>
      <button type="submit" class="button white full">Search library</button>
    </form>
  </dialog>

  {body_html}

  <div class="wordmark-stage" id="wordmark-stage" aria-hidden="true">
    <span class="wordmark-text wordmark-base">VANTYX</span>
    <span class="wordmark-text wordmark-shine">VANTYX</span>
  </div>

  {line}

  <footer class="site-footer">
    <div class="footer-main">
      <div class="footer-intro">
        <a href="/" aria-label="Vantyx">{lockup}</a>
        <p>Website templates and components.<br/>Verified prompts for your AI workflow.<br/>100% open-source Rust · Zero sign-in.</p>
      </div>

      <div class="footer-link-columns">
        <div>
          <h3>Library</h3>
          <ul>
            <li><a href="/library">All prompts</a></li>
            <li><a href="/library?type=Template">Websites</a></li>
            <li><a href="/library?type=Component">Components</a></li>
            <li><a href="/library?access=Free">Free tier</a></li>
            <li><a href="/library?access=Premium">Premium tier</a></li>
          </ul>
        </div>

        <div class="footer-explore">
          <h3>Explore</h3>
          <ul class="footer-category-list">{explore_html}</ul>
        </div>

        <div>
          <h3>Useful links</h3>
          <ul>
            <li><a href="/#how-it-works">How it works</a></li>
            <li><a href="/#access">Everything open</a></li>
            <li><a href="/#faq">Questions &amp; answers</a></li>
            <li><a href="/liked">Liked designs</a></li>
            <li><a href="/health">API health</a></li>
          </ul>
        </div>
      </div>
    </div>

    <div class="footer-bottom">
      <span>© 2026 Vantyx · MIT License</span>
      <span>Built in 100% Rust (Axum)</span>
    </div>
  </footer>

  <script src="/static/app.js" defer></script>
</body>
</html>"###
    )
}

fn render_card(item: &CatalogItem, idx: usize) -> String {
    let title = esc(&item.title);
    let cat = esc(&item.category);
    let id = esc(&item.id);
    let item_id = esc(&item.item_id);
    let loading = if idx < 4 { "eager" } else { "lazy" };
    let new_aria = if item.is_new { ", New" } else { "" };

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
    let new_badge = if item.is_new {
        r###"<span class="card-new-badge">New</span>"###
    } else {
        ""
    };
    let access_html = if item.is_premium() {
        format!(r###"<span class="access-badge premium">{CROWN_SVG}<span>Premium</span></span>"###)
    } else {
        r###"<span class="access-badge free">Free</span>"###.to_string()
    };

    format!(
        r###"<article class="design-card card-shape-{shape}" data-item-id="{item_id}" data-slug="{id}">
  <a href="/templates/{id}" aria-label="View {title}{new_aria}">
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
</article>"###,
        shape = item.card_shape(&idx),
        bg = esc(&item.bg_tone),
        accent = esc(&item.accent),
        likes = item.likes
    )
}

fn render_toolbar(page_data: &CatalogPage, base_path: &str) -> String {
    let q_hidden = if page_data.state.q.is_empty() {
        String::new()
    } else {
        format!(r###"<input type="hidden" name="q" value="{}" />"###, esc(&page_data.state.q))
    };

    let t = &page_data.state.item_type;
    let s = &page_data.state.sort;
    let a = &page_data.state.access;

    let mut cats_html = String::new();
    for c in &page_data.category_list {
        let _ = write!(
            cats_html,
            r###"<button type="submit" name="category" value="{}" aria-pressed="{}"><span>{}</span><small class="category-count">{}</small></button>"###,
            esc(&c.name),
            c.selected,
            esc(&c.label),
            c.count
        );
    }

    format!(
        r###"<form class="catalog-toolbar" id="catalog-toolbar" action="{base_path}" method="get" data-base-path="{base_path}">
  {q_hidden}
  <div class="type-pills" role="group" aria-label="Resource type">
    <button type="submit" name="type" value="All" aria-pressed="{t_all}">All</button>
    <button type="submit" name="type" value="Template" aria-pressed="{t_tpl}">Websites</button>
    <button type="submit" name="type" value="Component" aria-pressed="{t_cmp}">Components</button>
  </div>

  <div class="toolbar-center">
    <div class="select-wrap">
      <select name="sort" class="pill-select" aria-label="Sort by" onchange="this.form.submit()">
        <option value="Featured"{s_feat}>Featured</option>
        <option value="Recent"{s_rec}>Recent</option>
        <option value="Popular"{s_pop}>Popular</option>
      </select>
    </div>

    <div class="category-zone" id="category-zone">
      <div class="category-strip" role="group" aria-label="Categories" id="category-strip">{cats_html}</div>
      <div class="category-more-wrap" id="category-more-wrap" hidden>
        <button type="button" class="category-more-btn" id="category-more-btn" aria-haspopup="menu" aria-expanded="false" aria-label="More categories">+</button>
        <div class="category-overflow-menu" id="category-overflow-menu" role="menu" hidden></div>
      </div>
    </div>
  </div>

  <div class="access-actions">
    <div class="select-wrap">
      <select name="access" class="pill-select" aria-label="Original tier" onchange="this.form.submit()">
        <option value="All"{a_all}>All access</option>
        <option value="Free"{a_free}>Free</option>
        <option value="Premium"{a_prem}>Premium</option>
      </select>
    </div>
    <a class="clear-filters" href="{base_path}">Clear all</a>
  </div>
</form>"###,
        t_all = t == "All",
        t_tpl = t == "Template",
        t_cmp = t == "Component",
        s_feat = if s == "Featured" { " selected" } else { "" },
        s_rec = if s == "Recent" { " selected" } else { "" },
        s_pop = if s == "Popular" { " selected" } else { "" },
        a_all = if a == "All" { " selected" } else { "" },
        a_free = if a == "Free" { " selected" } else { "" },
        a_prem = if a == "Premium" { " selected" } else { "" },
    )
}

fn render_grid(items: &[CatalogItem]) -> String {
    let mut out = String::new();
    for (idx, item) in items.iter().enumerate() {
        out.push_str(&render_card(item, idx));
    }
    out
}

pub fn render_home(
    stats: &CatalogStats,
    page_data: &CatalogPage,
    explore_links: &[String],
    mosaic_urls: &[String],
) -> String {
    let toolbar = render_toolbar(page_data, "/");
    let grid = render_grid(&page_data.items);
    let line = section_line();
    let more = if page_data.total > page_data.items.len() {
        format!(
            r###"<div class="catalog-more"><a class="button secondary" href="/library">Explore all {} prompts</a></div>"###,
            page_data.total
        )
    } else {
        String::new()
    };

    let mut mosaic_html = String::new();
    for url in mosaic_urls {
        let _ = write!(
            mosaic_html,
            r###"<img src="{}" alt="" loading="lazy" />"###,
            esc(url)
        );
    }

    let body = format!(
        r###"<main id="main" class="closing-cta-page">
  <div id="top"></div>
  <section class="hero" id="hero">
    <div class="chrome-stage" id="chrome-stage" aria-hidden="true">
      <span class="css-cube cube-0"></span><span class="css-cube cube-1"></span><span class="css-cube cube-2"></span>
      <span class="css-cube cube-3"></span><span class="css-cube cube-4"></span><span class="css-cube cube-5"></span>
      <span class="css-cube cube-6"></span><span class="css-cube cube-7"></span><span class="css-cube cube-8"></span>
      <span class="css-cube cube-9"></span><span class="css-cube cube-10"></span><span class="css-cube cube-11"></span>
    </div>
    <div class="hero-content">
      <div class="tool-strip hero-tools" aria-label="AI workflow tools">
        <span class="tool-icon" style="color:#d97757" aria-label="Claude"><span class="tool-tooltip">Claude</span><svg width="18" height="18" viewBox="0 0 24 24"><path d="M12 2v4m0 12v4M4.93 4.93l2.83 2.83m8.48 8.48 2.83 2.83M2 12h4m12 0h4M4.93 19.07l2.83-2.83m8.48-8.48 2.83-2.83" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/></svg></span>
        <span class="tool-icon" style="color:#f2f2f2" aria-label="Cursor"><span class="tool-tooltip">Cursor</span><svg width="18" height="18" viewBox="0 0 24 24"><path d="M12 2.5 20.5 7.4v9.2L12 21.5 3.5 16.6V7.4L12 2.5Zm0 0v9.5m0 0 8.5-4.6M12 12 3.5 7.4" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" fill="none"/></svg></span>
        <span class="tool-icon" style="color:#7dd3fc" aria-label="Codex"><span class="tool-tooltip">Codex</span><svg width="18" height="18" viewBox="0 0 24 24"><path d="m8 8-4 4 4 4m8-8 4 4-4 4m-3-10-2 12" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/></svg></span>
        <span class="tool-icon" style="color:#f472b6" aria-label="Lovable"><span class="tool-tooltip">Lovable</span><svg width="18" height="18" viewBox="0 0 24 24"><path d="M12 20.5s-7-4.4-7-10a4.2 4.2 0 0 1 7-3.1A4.2 4.2 0 0 1 19 10.5c0 5.6-7 10-7 10Z" fill="currentColor"/></svg></span>
        <span class="tool-icon" style="color:#9bff59" aria-label="Bolt"><span class="tool-tooltip">Bolt</span><svg width="18" height="18" viewBox="0 0 24 24"><path d="M13 2 4.5 13H11l-1 9 8.5-11H12l1-9Z" fill="currentColor"/></svg></span>
        <span class="tool-icon" style="color:#e5e5e5" aria-label="v0"><span class="tool-tooltip">v0</span><svg width="18" height="18" viewBox="0 0 24 24"><text x="12" y="16.5" text-anchor="middle" fill="currentColor" font-size="11.5" font-weight="700">v0</text></svg></span>
      </div>
      <h1>Great websites start<br/>with a great prompt.</h1>
      <p>{total} verified website template and UI component prompts.<br/>100% open-source Rust. Zero sign-in. Zero paywall.</p>
      <div class="hero-actions">
        <a class="button white" href="/library">Explore the library</a>
        <a class="button subtle" href="/library?access=Free">Free tier ({free})</a>
      </div>
    </div>
  </section>

  {line}

  <section id="library" class="library-section" aria-label="Prompt library">
    {toolbar}
    <div class="catalog-grid">{grid}</div>
    {more}
  </section>

  {line}

  <section class="pricing-section section-inset" id="access">
    <div class="section-heading centered">
      <h2>Everything open. Zero sign-in.</h2>
      <p>Every design ships with a full 8-section verified prompt — tested automatically by Rust unit tests.</p>
    </div>
    <div class="pricing-grid">
      <article class="price-card">
        <div class="plan-heading"><h3>Free Tier</h3></div>
        <p class="plan-intro">Clean open components and templates ready to copy.</p>
        <div class="price">{free}</div>
        <p class="plan-period">prompts · $0 forever</p>
        <a class="button secondary full" href="/library?access=Free">Browse Free tier</a>
        <ul>
          <li><div><span class="chk">✓</span><span>Full 8-section structured prompt</span></div></li>
          <li><div><span class="chk">✓</span><span>Concrete hex palette &amp; font pairing</span></div></li>
          <li><div><span class="chk">✓</span><span>Instant copy &amp; .txt download</span></div></li>
          <li><div><span class="chk">✓</span><span>No account or cookies required</span></div></li>
        </ul>
      </article>
      <article class="price-card lifetime">
        <span class="lifetime-top-line" aria-hidden="true"></span>
        <div class="plan-heading"><h3>Full Open Library</h3><span class="lifetime-label">All Unlocked</span></div>
        <p class="plan-intro">Every single template and component unlocked locally.</p>
        <div class="price">{total}</div>
        <p class="plan-period">{verified}/{total} verified · 100% Rust</p>
        <a class="button white full" href="/library">Explore all prompts</a>
        <ul>
          <li><div><span class="chk">✓</span><span>{templates} Website Templates</span></div></li>
          <li><div><span class="chk">✓</span><span>{components} Interactive UI Components</span></div></li>
          <li><div><span class="chk">✓</span><span>{categories} cross-filtered categories</span></div></li>
          <li><div><span class="chk">✓</span><span>Exact Featured / Recent / Popular sorts</span></div></li>
          <li><div><span class="chk">✓</span><span>Built-in MCP server (<code>vantyx --mcp</code>)</span></div></li>
          <li><div><span class="chk">✓</span><span>Zero daily copy limits · MIT License</span></div></li>
        </ul>
      </article>
      <article class="price-card">
        <div class="plan-heading"><h3>Premium Tier</h3></div>
        <p class="plan-intro">High-concept flagship layouts, unlocked with no sign-in.</p>
        <div class="price">{premium}</div>
        <p class="plan-period">prompts · $0 forever</p>
        <a class="button secondary full" href="/library?access=Premium">Browse Premium tier</a>
        <ul>
          <li><div><span class="chk">✓</span><span>Full 8-section architectural blueprint</span></div></li>
          <li><div><span class="chk">✓</span><span>Motion &amp; reduced-motion rules</span></div></li>
          <li><div><span class="chk">✓</span><span>Responsive 1440px → 390px specs</span></div></li>
          <li><div><span class="chk">✓</span><span>WCAG keyboard &amp; focus checks</span></div></li>
        </ul>
      </article>
    </div>
  </section>

  <section class="how-section section-inset" id="how-it-works">
    <div class="section-heading centered">
      <span class="section-kicker">How it Works</span>
      <h2>Find it. Prompt it. Make it yours.</h2>
    </div>
    <div class="process-list">
      <article class="highlight-card-group"><div class="highlight-card"><div class="highlight-card-atmosphere"><div class="highlight-card-wash"></div><div class="highlight-card-orb highlight-card-orb-primary"></div><div class="highlight-card-orb highlight-card-orb-secondary"></div></div><div class="highlight-card-content"><div class="highlight-card-icon"><span class="highlight-card-icon-ring"></span><span class="highlight-card-icon-ring highlight-card-icon-ring-delayed"></span><span class="highlight-card-icon-core">01</span></div><h3>Find your starting point</h3><p>Browse full website directions or isolated interactive components by category, type, and tier.</p><ul><li>Filter with live cross-counts</li><li>Preview desktop &amp; mobile</li></ul><div class="highlight-card-divider"></div><div class="highlight-card-dots"><span></span><span></span><span></span></div></div></div></article>
      <article class="highlight-card-group"><div class="highlight-card"><div class="highlight-card-atmosphere"><div class="highlight-card-wash"></div><div class="highlight-card-orb highlight-card-orb-primary"></div><div class="highlight-card-orb highlight-card-orb-secondary"></div></div><div class="highlight-card-content"><div class="highlight-card-icon"><span class="highlight-card-icon-ring"></span><span class="highlight-card-icon-ring highlight-card-icon-ring-delayed"></span><span class="highlight-card-icon-core">02</span></div><h3>Get the full prompt</h3><p>Every entry ships with an 8-section verified prompt: layout, hex palette, typography, motion, and acceptance checks.</p><ul><li>One-click copy to clipboard</li><li>Download clean .txt spec</li></ul><div class="highlight-card-divider"></div><div class="highlight-card-dots"><span></span><span></span><span></span></div></div></div></article>
      <article class="highlight-card-group"><div class="highlight-card"><div class="highlight-card-atmosphere"><div class="highlight-card-wash"></div><div class="highlight-card-orb highlight-card-orb-primary"></div><div class="highlight-card-orb highlight-card-orb-secondary"></div></div><div class="highlight-card-content"><div class="highlight-card-icon"><span class="highlight-card-icon-ring"></span><span class="highlight-card-icon-ring highlight-card-icon-ring-delayed"></span><span class="highlight-card-icon-core">03</span></div><h3>Bring it to your AI</h3><p>Paste directly into Claude, Cursor, Codex, Lovable, Bolt, or v0 — or connect via built-in MCP.</p><ul><li>Structured 8-part instructions</li><li>Built-in self-test checklist</li></ul><div class="highlight-card-divider"></div><div class="highlight-card-dots"><span></span><span></span><span></span></div></div></div></article>
      <article class="highlight-card-group"><div class="highlight-card"><div class="highlight-card-atmosphere"><div class="highlight-card-wash"></div><div class="highlight-card-orb highlight-card-orb-primary"></div><div class="highlight-card-orb highlight-card-orb-secondary"></div></div><div class="highlight-card-content"><div class="highlight-card-icon"><span class="highlight-card-icon-ring"></span><span class="highlight-card-icon-ring highlight-card-icon-ring-delayed"></span><span class="highlight-card-icon-core">04</span></div><h3>Make it yours</h3><p>Swap copy, imagery, brand colors, and interactive polish before shipping to production.</p><ul><li>Your brand, your content</li><li>Zero vendor lock-in</li></ul><div class="highlight-card-divider"></div><div class="highlight-card-dots"><span></span><span></span><span></span></div></div></div></article>
    </div>
  </section>

  {line}

  <section class="faq-section section-inset" id="faq">
    <div class="section-heading">
      <h2>A few things to know.</h2>
      <p>The library, the Rust architecture, MCP support, and verification.</p>
    </div>
    <div class="faq-list">
      <details><summary>What is Vantyx?{PLUS_SVG}</summary><p>An open-source, 100% Rust prompt catalog built with Axum. It serves 69 website template and UI component blueprints with instant search, cross-filtered categories, and zero login walls.</p></details>
      <details><summary>Can I use Vantyx through MCP?{PLUS_SVG}</summary><p>Yes! Run <code>vantyx --mcp</code> to launch the built-in stdio MCP server so AI assistants can search prompts, list categories, inspect stats, and fetch full verified prompts directly.</p></details>
      <details><summary>How are the prompts verified?{PLUS_SVG}</summary><p>Every single prompt runs through automated Rust unit tests (<code>cargo test</code>) confirming minimum length, all 8 architectural sections, valid hex palette tokens, responsive breakpoints (1440px and 390px), reduced-motion rules, accessibility requirements, zero dummy stubs, and unique SHA-256 hashes.</p></details>
      <details><summary>Do I need an account or API key?{PLUS_SVG}</summary><p>No. Every prompt is free to view, copy, and download with no sign-in, no subscription, and no daily copy limit. Liked designs are saved locally in your browser.</p></details>
      <details><summary>Can I run Vantyx locally?{PLUS_SVG}</summary><p>Yes — just run <code>cargo run --release</code>. Everything is compiled directly into one single native Rust binary.</p></details>
    </div>
  </section>

  <section class="closing-cta closing-cta--mosaic">
    <div class="closing-mosaic" aria-hidden="true">{mosaic_html}</div>
    <div class="closing-overlay" aria-hidden="true"></div>
    <div class="closing-copy">
      <h2>Your next website<br/>starts with a prompt.</h2>
      <p>{total} verified templates and components. 100% Rust. Zero sign-in.</p>
      <div class="closing-actions">
        <a class="button white" href="/library">Explore the library</a>
        <a class="button secondary" href="/liked">Liked designs</a>
      </div>
    </div>
  </section>
</main>"###,
        total = stats.total,
        free = stats.free,
        premium = stats.premium,
        templates = stats.templates,
        components = stats.components,
        categories = stats.categories,
        verified = stats.verified,
    );

    render_layout(
        "Vantyx | A better place to start",
        "home",
        &page_data.state.q,
        explore_links,
        &body,
    )
}

pub fn render_library(
    stats: &CatalogStats,
    page_data: &CatalogPage,
    explore_links: &[String],
) -> String {
    let mut hidden_inputs = String::new();
    if page_data.state.item_type != "All" {
        let _ = write!(
            hidden_inputs,
            r###"<input type="hidden" name="type" value="{}" />"###,
            esc(&page_data.state.item_type)
        );
    }
    if page_data.state.category != "All designs" {
        let _ = write!(
            hidden_inputs,
            r###"<input type="hidden" name="category" value="{}" />"###,
            esc(&page_data.state.category)
        );
    }
    if page_data.state.access != "All" {
        let _ = write!(
            hidden_inputs,
            r###"<input type="hidden" name="access" value="{}" />"###,
            esc(&page_data.state.access)
        );
    }
    if page_data.state.sort != "Featured" {
        let _ = write!(
            hidden_inputs,
            r###"<input type="hidden" name="sort" value="{}" />"###,
            esc(&page_data.state.sort)
        );
    }

    let toolbar = render_toolbar(page_data, "/library");
    let grid = render_grid(&page_data.items);
    let load_more = if page_data.has_more {
        format!(
            r###"<div class="catalog-load-more"><a class="button secondary small" href="{}">Load more ({}/{})</a></div>"###,
            esc(&page_data.state.next_page_href("/library")),
            page_data.items.len(),
            page_data.total
        )
    } else {
        String::new()
    };
    let empty = if page_data.total == 0 {
        r###"<div class="empty-state"><h2>No designs found.</h2><p>Try another search or clear your filters.</p><a class="button white" href="/library">Clear all</a></div>"###
    } else {
        ""
    };

    let body = format!(
        r###"<main id="main">
  <div id="top"></div>
  <header class="library-hero">
    <h1>Find your next starting point.</h1>
    <p>{total} verified prompts ({templates} websites, {components} components). Free · Zero sign-in.</p>
  </header>
  <section id="library" class="library-section" aria-label="Prompt library">
    <form class="library-search" action="/library" method="get">
      {SEARCH_SVG_18}
      {hidden_inputs}
      <input id="library-catalog-search" type="search" name="q" value="{q}" maxlength="120" placeholder="Find your next starting point..." aria-label="Search prompts" />
    </form>
    {toolbar}
    <div class="catalog-grid">{grid}</div>
    {load_more}
    {empty}
  </section>
</main>"###,
        total = stats.total,
        templates = stats.templates,
        components = stats.components,
        q = esc(&page_data.state.q),
    );

    render_layout(
        "Library | Vantyx",
        "library",
        &page_data.state.q,
        explore_links,
        &body,
    )
}

pub fn render_liked(stats: &CatalogStats, explore_links: &[String]) -> String {
    let body = format!(
        r###"<main id="main">
  <div id="top"></div>
  <header class="library-hero">
    <h1>Your liked designs.</h1>
    <p>Saved locally in your browser — no account required.</p>
  </header>
  <section class="library-section" aria-label="Liked designs">
    <div id="liked-grid" class="catalog-grid" data-liked-view></div>
    <div id="liked-empty" class="empty-state" hidden>
      <h2>No liked designs yet.</h2>
      <p>Tap the heart on any design to save it here. Browse all {total} prompts anytime.</p>
      <a class="button white" href="/library">Explore the library</a>
    </div>
  </section>
</main>"###,
        total = stats.total
    );

    render_layout("Liked designs | Vantyx", "liked", "", explore_links, &body)
}

pub fn render_detail(
    item: &CatalogItem,
    related: &[CatalogItem],
    explore_links: &[String],
    return_to: &str,
) -> String {
    let title = esc(&item.title);
    let cat = esc(&item.category);
    let id = esc(&item.id);
    let item_id = esc(&item.item_id);
    let desc = esc(&item.description);
    let prompt = esc(&item.prompt);
    let line = section_line();

    let img_html = match item.image_url() {
        Some(url) => format!(
            r###"<img class="catalog-media" src="{}" alt="{title} preview" loading="eager" width="1600" height="900" onerror="this.style.display='none'" />"###,
            esc(url)
        ),
        None => String::new(),
    };
    let vid_html = match item.video_url() {
        Some(url) => format!(
            r###"<video class="catalog-media catalog-media-video" muted playsinline autoplay loop preload="metadata" width="1600" height="900" src="{}" aria-hidden="true"></video>"###,
            esc(url)
        ),
        None => String::new(),
    };
    let new_badge = if item.is_new {
        r###"<span class="card-new-badge">New</span>"###
    } else {
        ""
    };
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

    let related_grid = render_grid(related);
    let access_cls = if item.is_premium() { "premium" } else { "free" };

    let body = format!(
        r###"<main id="main" class="detail-main">
  <div id="top"></div>
  <nav class="breadcrumb" aria-label="Breadcrumb">
    <a href="{return_to}"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="m15 18-6-6 6-6"/></svg>Library</a>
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
            <h2>Full Verified Prompt</h2>
            <small>Hash <code>{hash}</code> · Score {score}/100</small>
          </div>
          <span class="verified-pill">✓ Test Passed</span>
        </div>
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
        <button type="button" class="button white full" id="copy-prompt-btn" data-copy-target="full-prompt-text">Copy full prompt</button>
        <a class="button subtle full" href="/api/items/{id}/download" download="{id}-prompt.txt">Download .txt</a>
        <p class="detail-status" id="copy-status" role="status" aria-live="polite"></p>
      </div>

      <dl class="detail-facts">
        <div><dt>Format</dt><dd>Structured Markdown Prompt</dd></div>
        <div><dt>Type</dt><dd>{itype}</dd></div>
        <div><dt>Categories</dt><dd>{cats}</dd></div>
        <div><dt>Typography</dt><dd>{hf} / {bf}</dd></div>
        <div><dt>Verification</dt><dd>{score}/100 · Rust Verified</dd></div>
        <div><dt>Access</dt><dd>Free · No sign-in</dd></div>
      </dl>

      <button type="button" class="text-link like-design" data-like-btn data-item-id="{item_id}" data-base-likes="{likes}" aria-pressed="false">
        {HEART_SVG_16}
        <span>Like design (<span data-like-count>{likes}</span>)</span>
      </button>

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
    <div class="related-heading"><h2>More to explore</h2><a class="text-link" href="/library">View library ↗</a></div>
    <div class="catalog-grid">{related_grid}</div>
  </section>
</main>"###,
        return_to = esc(return_to),
        bg = esc(&item.bg_tone),
        surface = esc(&item.surface_tone),
        accent = esc(&item.accent),
        hash = esc(&item.prompt_hash),
        score = item.prompt_score,
        itype = esc(&item.item_type),
        access = esc(&item.access),
        cats = esc(&item.categories_joined()),
        hf = esc(&item.heading_font),
        bf = esc(&item.body_font),
        likes = item.likes,
    );

    render_layout(&format!("{} | Vantyx", item.title), "library", "", explore_links, &body)
}

pub fn render_not_found(total: usize, explore_links: &[String]) -> String {
    let body = format!(
        r###"<main id="main" class="empty-state"><h1>Design not found.</h1><p>Explore all {total} verified prompts in the library.</p><a class="button white" href="/library">Back to library</a></main>"###
    );
    render_layout("Not found | Vantyx", "library", "", explore_links, &body)
}
