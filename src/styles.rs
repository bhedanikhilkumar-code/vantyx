/// Embedded obsidian dark-mode stylesheet served at `/static/styles.css`.
pub const STYLES_CSS: &str = r####":root {
  --bg: #000000;
  --surface: #080808;
  --raised: #121212;
  --ink: #f2f2f2;
  --secondary: #a9a9a9;
  --line: #303030;
  --accent: #9bff59;
  --accent-ink: #14220c;
  --gutter: 28px;
  --heading: "Bricolage Grotesque", "Hanken Grotesk", sans-serif;
  --body: "Hanken Grotesk", Arial, sans-serif;
  --ease-out: cubic-bezier(0.2, 0.75, 0.2, 1);
  color-scheme: dark;
}

*, *::before, *::after { box-sizing: border-box; }
html { background: var(--bg); color: var(--ink); font-family: var(--body); scroll-behavior: smooth; -webkit-font-smoothing: antialiased; }
body { margin: 0; min-height: 100vh; background: var(--bg); color: var(--ink); overflow-x: clip; }
a { color: inherit; text-decoration: none; }
button, input, select { font: inherit; color: inherit; }
button { background: none; border: 0; cursor: pointer; }
img, video, svg { display: block; }
[hidden] { display: none !important; }

.sr-only { position: absolute; width: 1px; height: 1px; margin: -1px; padding: 0; overflow: hidden; clip: rect(0,0,0,0); white-space: nowrap; border: 0; }
.skip-link { position: fixed; top: -100px; left: 16px; z-index: 200; padding: 10px 16px; border-radius: 999px; background: #fff; color: #111; font-weight: 600; font-size: .875rem; }
.skip-link:focus { top: 14px; }

:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }

/* Buttons */
.button { display: inline-flex; align-items: center; justify-content: center; gap: 8px; border-radius: 999px; padding: 12px 22px; font-size: .9375rem; font-weight: 500; line-height: 1.1; white-space: nowrap; transition: transform .18s ease, background .18s ease, border-color .18s ease; }
.button:active { transform: scale(.98); }
.button.small { padding: 9px 15px; font-size: .8125rem; }
.button.full { width: 100%; }
.button.white { background: #fff; color: #111; box-shadow: inset 0 1px 0 #fff, 0 0 0 3px rgba(255,255,255,.04); }
.button.white:hover { background: #e8e8e8; }
.button.secondary { background: rgba(255,255,255,.07); color: #f2f2f2; border: 1px solid rgba(255,255,255,.12); }
.button.secondary:hover { background: rgba(255,255,255,.13); border-color: rgba(255,255,255,.22); }
.button.subtle { background: rgba(255,255,255,.05); color: #dedede; border: 1px solid rgba(255,255,255,.09); }
.button.subtle:hover { background: rgba(255,255,255,.11); }

.icon-button { display: inline-grid; place-items: center; width: 40px; height: 40px; border-radius: 50%; background: rgba(255,255,255,.06); border: 1px solid rgba(255,255,255,.11); color: #f1f1f1; }
.icon-button:hover { background: rgba(255,255,255,.13); }
.text-link { display: inline-flex; align-items: center; gap: 6px; color: #dedede; font-size: .9375rem; font-weight: 500; transition: color .15s ease; }
.text-link:hover { color: #fff; }

/* Section Divider */
.section-line { position: relative; height: 1px; margin: 0 var(--gutter); background: #1c1c1c; }
.divider-highlight { position: absolute; left: 50%; top: 0; width: min(560px, 60%); height: 1px; transform: translateX(-50%); background: linear-gradient(90deg, transparent, rgba(255,255,255,.35), transparent); }
.divider-light { position: absolute; left: 50%; top: -1px; width: min(220px, 32%); height: 2px; transform: translateX(-50%); background: linear-gradient(90deg, transparent, rgba(155,255,89,.24), transparent); filter: blur(2px); }
.section-inset { padding-left: var(--gutter); padding-right: var(--gutter); }

/* Header */
.site-header { --header-height: 88px; position: sticky; top: 0; z-index: 40; height: var(--header-height); padding: 0 var(--gutter); display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; gap: 24px; transition: transform .3s var(--ease-out), background .22s ease, backdrop-filter .22s ease; }
.site-header.header-over-hero { margin-bottom: calc(-1 * var(--header-height)); }
.site-header.is-scrolled { background: rgba(5,5,5,.76); -webkit-backdrop-filter: blur(14px); backdrop-filter: blur(14px); }
.site-header.is-hidden { transform: translateY(-100%); }

.brand { justify-self: start; display: inline-flex; align-items: center; }
.vx-brand-lockup { display: inline-flex; align-items: center; gap: 9px; overflow: hidden; }
.vx-brand-gem { flex-shrink: 0; display: inline-flex; }
.vx-brand-word { font-family: var(--heading); font-weight: 600; font-size: 1.05rem; letter-spacing: .14em; color: #f2f2f2; max-width: 140px; transition: max-width .3s var(--ease-out), opacity .2s ease, margin .3s var(--ease-out); }
.brand.is-collapsed .vx-brand-word { max-width: 0; opacity: 0; margin-left: -9px; }

.nav-pill { display: inline-flex; align-items: center; gap: 2px; padding: 4px; border-radius: 40px; background: #0b0b0b; border: 1px solid #282828; white-space: nowrap; }
.nav-pill a { padding: 9px 17px; border-radius: 30px; font-size: .9375rem; font-weight: 500; color: #a9a9a9; transition: background .2s, color .2s; }
.nav-pill a:hover { color: #fff; background: #171717; }
.nav-pill a.nav-current { color: #eee; background: #222; box-shadow: inset 0 0 0 1px #333; }

.header-actions { justify-self: end; display: flex; align-items: center; gap: 8px; }
.search-pill { display: flex; align-items: center; gap: 9px; width: 190px; height: 42px; padding: 0 12px; border-radius: 30px; background: #0d0d0d; border: 1px solid #282828; color: #aaa; transition: border-color .18s ease, width .22s var(--ease-out); }
.search-pill:focus-within { border-color: #777; width: 235px; color: #eee; }
.search-pill input { width: 100%; min-width: 0; background: none; border: 0; outline: 0; font-size: .875rem; color: #eee; }
.search-pill input::placeholder { color: #8e8e8e; }
.search-pill kbd { font: .72rem var(--body); white-space: nowrap; color: #aaa; background: #191919; border: 1px solid #2d2d2d; border-radius: 6px; padding: 2px 6px; }
.header-liked.is-active { background: var(--accent); color: var(--accent-ink); }
.mobile-search-trigger, .mobile-menu-wrap { display: none; }

/* Dialog */
dialog.notice-dialog { margin: auto; width: min(460px, calc(100vw - 28px)); padding: 26px; border-radius: 22px; background: #0e0e0e; border: 1px solid #2a2a2a; color: var(--ink); box-shadow: 0 24px 70px rgba(0,0,0,.72); }
dialog:modal { overscroll-behavior: contain; }
dialog::backdrop { background: rgba(0,0,0,.72); -webkit-backdrop-filter: blur(8px); backdrop-filter: blur(8px); overflow: hidden; overscroll-behavior: contain; }
.search-dialog .close-dialog { position: absolute; top: 16px; right: 16px; }
.search-dialog h2 { margin: 0 0 18px; padding-right: 36px; font-family: var(--heading); font-size: 1.5rem; font-weight: 500; }
.search-dialog form { display: flex; flex-direction: column; gap: 12px; }

/* Hero */
.hero { position: relative; isolation: isolate; min-height: 820px; padding: 185px 24px 110px; display: flex; align-items: center; justify-content: center; overflow: hidden; background: linear-gradient(135deg, #000 4%, #090909 42%, #020202 72%, #000); }
.hero-content { position: relative; z-index: 2; max-width: 820px; text-align: center; display: flex; flex-direction: column; align-items: center; pointer-events: none; }
.hero-content a, .hero-content .tool-icon { pointer-events: auto; }
.hero h1 { font-family: var(--heading); letter-spacing: -.055em; text-shadow: 0 2px 25px rgba(0,0,0,.6); margin: 24px auto 22px; font-size: clamp(46px, 5.7vw, 96px); font-weight: 500; line-height: 1.04; }
.hero p { color: #aaa; text-wrap: balance; text-shadow: 0 2px 10px #000; max-width: 640px; margin: 0 auto; font-size: 1.2rem; line-height: 1.58; }
.hero-actions { display: flex; flex-wrap: wrap; justify-content: center; gap: 14px; margin-top: 34px; }
.hero-actions .button { min-height: 52px; padding: 14px 28px; font-size: 1rem; }

/* Tool Strip */
.tool-strip.hero-tools { display: inline-flex; align-items: center; gap: 4px; padding: 6px 10px; border-radius: 999px; background: rgba(14,14,14,.86); border: 1px solid rgba(255,255,255,.1); box-shadow: 0 16px 35px rgba(0,0,0,.55), inset 0 1px 0 rgba(255,255,255,.05); }
.tool-icon { position: relative; display: inline-grid; place-items: center; width: 34px; height: 34px; border-radius: 50%; background: rgba(255,255,255,.05); border: 1px solid rgba(255,255,255,.06); transition: transform .18s ease, background .18s ease; }
.tool-icon:hover { transform: translateY(-2px); background: rgba(255,255,255,.12); }
.tool-tooltip { position: absolute; bottom: calc(100% + 8px); left: 50%; transform: translateX(-50%) translateY(4px); padding: 4px 8px; border-radius: 7px; background: #171717; border: 1px solid #303030; color: #f2f2f2; font-size: .72rem; white-space: nowrap; opacity: 0; pointer-events: none; transition: opacity .15s ease, transform .15s ease; }
.tool-icon:hover .tool-tooltip { opacity: 1; transform: translateX(-50%) translateY(0); }

/* Floating Chrome Cubes */
.chrome-stage { position: absolute; inset: 0; z-index: 0; pointer-events: none; perspective: 950px; opacity: .28; overflow: hidden; }
.css-cube { position: absolute; left: var(--x); top: var(--y); width: var(--s, 54px); height: var(--s, 54px); border-radius: 13px; background: linear-gradient(135deg, #0d0d0d 10%, #020202 42%, #3a3a3a 49%, #080808 58%, #050505); border: 1px solid rgba(255,255,255,.14); box-shadow: inset 0 1px 0 rgba(255,255,255,.22), 0 18px 40px rgba(0,0,0,.6); transform: translate(-50%, -50%) rotate(var(--r, 18deg)); will-change: transform; }
.cube-0 { --x: 8%; --y: 18%; --s: 58px; --r: -18deg; }
.cube-1 { --x: 17%; --y: 68%; --s: 74px; --r: 22deg; }
.cube-2 { --x: 88%; --y: 22%; --s: 66px; --r: -24deg; }
.cube-3 { --x: 80%; --y: 72%; --s: 78px; --r: 14deg; }
.cube-4 { --x: 12%; --y: 44%; --s: 42px; --r: 36deg; }
.cube-5 { --x: 91%; --y: 50%; --s: 46px; --r: -12deg; }
.cube-6 { --x: 25%; --y: 16%; --s: 36px; --r: 42deg; }
.cube-7 { --x: 73%; --y: 14%; --s: 44px; --r: -32deg; }
.cube-8 { --x: 29%; --y: 84%; --s: 40px; --r: 19deg; }
.cube-9 { --x: 68%; --y: 85%; --s: 38px; --r: -22deg; }
.cube-10 { --x: 4%; --y: 80%; --s: 52px; --r: 28deg; }
.cube-11 { --x: 95%; --y: 84%; --s: 54px; --r: -28deg; }

/* Library Hero & Section */
.library-hero { padding: 56px var(--gutter) 24px; }
.library-hero h1 { margin: 0 0 10px; font-family: var(--heading); font-size: clamp(2rem, 3.8vw, 3.1rem); font-weight: 500; letter-spacing: -.035em; }
.library-hero p { margin: 0; color: var(--secondary); font-size: 1.05rem; }
.library-section { padding: 31px var(--gutter) 64px; }

.library-search { display: flex; align-items: center; gap: 10px; max-width: 680px; margin-bottom: 22px; padding: 12px 16px; border-radius: 999px; background: #0d0d0d; border: 1px solid #2b2b2b; color: #999; }
.library-search:focus-within { border-color: #666; color: #f2f2f2; }
.library-search input { width: 100%; background: none; border: 0; outline: 0; font-size: .95rem; color: #f2f2f2; }

/* Exact Graphite Toolbar */
.catalog-toolbar { position: relative; z-index: 5; display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: 16px; margin-bottom: 27px; overflow: visible; }
.toolbar-center { display: flex; align-items: center; justify-content: center; gap: 10px; min-width: 0; overflow: visible; }
.type-pills { display: inline-flex; align-items: center; gap: 3px; padding: 4px; border-radius: 30px; background: #0a0a0a; border: 1px solid #292929; white-space: nowrap; }
.type-pills button { display: inline-flex; align-items: center; gap: 7px; color: #aaa; border-radius: 25px; padding: 8px 14px; font-size: .875rem; font-weight: 500; transition: background .16s, color .16s; }
.type-pills button svg { flex-shrink: 0; opacity: .78; }
.type-pills button:hover { color: #eee; }
.type-pills button[aria-pressed="true"] { color: #eee; background: #242424; box-shadow: inset 0 0 0 1px #383838; }
.type-pills button[aria-pressed="true"] svg { opacity: 1; }

.category-zone { display: flex; align-items: center; gap: 3px; padding: 4px; border-radius: 30px; background: #0a0a0a; border: 1px solid #292929; max-width: 100%; min-width: 0; position: relative; }
.category-strip { display: flex; align-items: center; gap: 3px; min-width: 0; overflow: hidden; border-radius: 25px; }
.category-strip > button { flex-shrink: 0; display: inline-flex; align-items: center; gap: 6px; padding: 8px 13px; border-radius: 25px; font-size: .875rem; color: #aaa; white-space: nowrap; transition: background .16s, color .16s; }
.category-strip > button svg { flex-shrink: 0; opacity: .76; }
.category-strip > button:hover { color: #eee; }
.category-strip > button[aria-pressed="true"] { color: #eee; background: #242424; box-shadow: inset 0 0 0 1px #383838; }
.category-strip > button[aria-pressed="true"] svg { opacity: 1; }
.category-count { font-size: .74rem; color: #707070; font-variant-numeric: tabular-nums; }
.category-strip > button[aria-pressed="true"] .category-count { color: #cfcfcf; }

/* Custom Accessible Combobox Controls */
.select-control { position: relative; flex-shrink: 0; }
.select-trigger { display: inline-flex; align-items: center; gap: 8px; height: 40px; padding: 0 13px; border-radius: 30px; background: #0a0a0a; border: 1px solid #292929; color: #dedede; font-size: .875rem; font-weight: 500; white-space: nowrap; transition: border-color .16s, background .16s, color .16s; }
.select-trigger:hover { border-color: #444; background: #141414; color: #fff; }
.select-trigger [data-combo-icon] { display: inline-flex; align-items: center; color: #aaa; }
.select-trigger .chev { margin-left: 2px; color: #8e8e8e; transition: transform .18s var(--ease-out); }
.select-trigger[aria-expanded="true"] { border-color: #555; background: #141414; color: #fff; }
.select-trigger[aria-expanded="true"] .chev { transform: rotate(180deg); color: #dedede; }
.select-popover { position: absolute; left: 0; top: calc(100% + 9px); z-index: 60; min-width: 210px; max-height: 340px; overflow-y: auto; padding: 7px; border-radius: 16px; background: linear-gradient(150deg, rgba(36,36,36,.97), rgba(13,13,13,.98) 70%); -webkit-backdrop-filter: blur(24px); backdrop-filter: blur(24px); border: 1px solid rgba(255,255,255,.14); box-shadow: 0 24px 70px rgba(0,0,0,.65); display: flex; flex-direction: column; gap: 2px; }
.access-actions .select-popover { left: auto; right: 0; }
.select-option-icon { display: inline-flex; align-items: center; color: #9a9a9a; flex-shrink: 0; }
.select-option[aria-selected="true"] .select-option-icon, .select-option:hover .select-option-icon, .select-option.option-active .select-option-icon { color: #fff; }
.select-option > span:nth-child(2) { flex: 1; }
.category-mobile { display: none; }

.category-more-wrap { position: relative; flex-shrink: 0; }
.category-more-btn { display: inline-grid; place-items: center; width: 34px; height: 34px; border-radius: 50%; background: #161616; border: 1px solid #303030; color: #dedede; font-size: 1.05rem; line-height: 1; }
.category-more-btn:hover { background: #252525; color: #fff; }
.category-overflow-menu { position: absolute; left: auto; right: 0; top: calc(100% + 10px); z-index: 60; width: 248px; max-height: 340px; overflow-y: auto; padding: 8px; border-radius: 18px; background: linear-gradient(150deg, rgba(36,36,36,.97), rgba(13,13,13,.98) 70%); -webkit-backdrop-filter: blur(24px); backdrop-filter: blur(24px); border: 1px solid rgba(255,255,255,.14); box-shadow: 0 24px 70px rgba(0,0,0,.65); display: flex; flex-direction: column; gap: 2px; }
.category-overflow-menu button { display: flex; align-items: center; justify-content: flex-start; gap: 8px; width: 100%; padding: 9px 12px; border-radius: 10px; font-size: .86rem; color: #d4d4d4; text-align: left; }
.category-overflow-menu button > span:first-of-type { flex: 1; }
.category-overflow-menu button:hover { background: rgba(255,255,255,.1); color: #fff; }

.pill-select { appearance: none; -webkit-appearance: none; height: 40px; padding: 0 32px 0 14px; border-radius: 30px; background: #0a0a0a url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' viewBox='0 0 24 24' fill='none' stroke='%23aaa' stroke-width='2'%3E%3Cpath d='m6 9 6 6 6-6'/%3E%3C/svg%3E") no-repeat right 12px center; border: 1px solid #292929; color: #dedede; font-size: .875rem; font-weight: 500; cursor: pointer; }
.pill-select:hover { border-color: #444; background-color: #141414; }
.access-actions { display: flex; align-items: center; gap: 12px; justify-self: end; }
.clear-filters { display: inline-flex; align-items: center; gap: 6px; white-space: nowrap; color: #aaa; padding: 8px 4px; font-size: .875rem; transition: color .15s ease; }
.clear-filters svg { opacity: .8; }
.clear-filters:hover { color: #fff; }
.clear-filters:hover svg { opacity: 1; }

/* Catalog Grid */
.catalog-grid { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 28px 20px; }
@media (min-width: 1620px) { .catalog-grid { grid-template-columns: repeat(5, minmax(0, 1fr)); } }

.design-card { position: relative; min-width: 0; }
.design-card > a { display: block; border-radius: 10px; }
.thumbnail { position: relative; aspect-ratio: 16 / 9; border-radius: 10px; overflow: hidden; background: var(--card-bg, #202020); box-shadow: inset 0 0 0 1px rgba(255,255,255,.06); transition: box-shadow .2s, transform .2s var(--ease-out); }
.design-card > a:hover .thumbnail { box-shadow: inset 0 0 0 1px rgba(255,255,255,.18), 0 18px 36px rgba(0,0,0,.55); transform: translateY(-2px); }
.catalog-media { position: relative; z-index: 2; width: 100%; height: 100%; object-fit: cover; display: block; }
.catalog-media-video { position: absolute; inset: 0; z-index: 3; opacity: 0; transition: opacity .35s ease; }
.catalog-media-video.is-playing { opacity: 1; }
.catalog-media-fallback { position: absolute; inset: 0; z-index: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; padding: 14px; text-align: center; background: radial-gradient(circle at 25% 20%, color-mix(in srgb, var(--card-accent, #9bff59) 24%, transparent), var(--card-bg, #111) 75%); }
.catalog-media-fallback span { font-family: var(--heading); font-size: 1rem; font-weight: 500; color: #eee; }
.catalog-media-fallback small { color: #9a9a9a; font-size: .78rem; }

.thumbnail-hover { position: absolute; bottom: 11px; right: 11px; z-index: 4; width: 34px; height: 34px; border-radius: 50%; display: grid; place-items: center; background: #eee; color: #111; opacity: 0; transform: translateY(6px); transition: all .2s; }
.design-card > a:hover .thumbnail-hover { opacity: 1; transform: translateY(0); }

.card-new-badge { position: absolute; top: 12px; left: 12px; z-index: 5; display: inline-flex; align-items: center; padding: 4px 10px; border-radius: 100px; background: var(--accent); color: var(--accent-ink); font-size: 11.5px; font-weight: 600; line-height: 1.2; pointer-events: none; }
.card-likes { position: absolute; top: 12px; right: 12px; z-index: 6; display: inline-flex; align-items: center; gap: 5px; padding: 5px 9px; border-radius: 999px; background: rgba(10,10,10,.79); border: 1px solid rgba(255,255,255,.14); -webkit-backdrop-filter: blur(8px); backdrop-filter: blur(8px); color: #dedede; font-size: 12px; font-weight: 500; font-variant-numeric: tabular-nums; transition: background .15s, color .15s, border-color .15s; }
.card-likes:hover { background: rgba(28,28,28,.95); color: #fff; }
.card-likes.is-selected { background: rgba(255,77,109,.22); border-color: rgba(255,77,109,.55); color: #ff8fa3; }
.card-likes.is-selected svg { fill: currentColor; }

.card-info { display: flex; align-items: flex-start; justify-content: space-between; gap: 10px; padding-top: 11px; }
.card-meta { min-width: 0; }
.card-info h3 { margin: 0; font-size: .96rem; font-weight: 500; color: #f1f1f1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.card-category { display: block; margin-top: 2px; font-size: .8rem; color: #8e8e8e; }
.access-badge { flex-shrink: 0; display: inline-flex; align-items: center; gap: 4px; font-size: .75rem; color: #aaa; }
.access-badge.free { background: #191919; border-radius: 5px; padding: 2px 7px; color: #d4d4d4; }

.catalog-more, .catalog-load-more { display: flex; justify-content: center; margin-top: 38px; }
.empty-state { text-align: center; color: #aaa; padding: 90px 20px; display: flex; flex-direction: column; align-items: center; gap: 12px; }
.empty-state h1, .empty-state h2 { margin: 0; color: #eee; font-family: var(--heading); font-size: 2rem; font-weight: 500; }

/* Detail Page */
.detail-main { padding: 28px var(--gutter) 80px; }
.breadcrumb { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-bottom: 22px; font-size: .84rem; color: #8e8e8e; }
.breadcrumb a { display: inline-flex; align-items: center; gap: 4px; color: #dedede; }
.detail-layout { display: grid; grid-template-columns: minmax(0, 1fr) minmax(340px, 30%); align-items: start; gap: 40px; }
.detail-visual { min-width: 0; }
.preview-toolbar { display: flex; justify-content: flex-end; align-items: center; height: 43px; padding: 0 2px 12px; }
.preview-toolbar > div { display: flex; gap: 3px; padding: 3px; border-radius: 22px; background: #101010; border: 1px solid #262626; }
.preview-toolbar button { display: grid; place-items: center; padding: 5px 11px; border-radius: 20px; color: #999; }
.preview-toolbar button[aria-pressed="true"] { color: #eee; background: #303030; }

.detail-preview { display: flex; justify-content: center; align-items: center; background: #050505; border: 1px solid #222; border-radius: 14px; padding: 0; overflow: hidden; transition: padding .25s ease; }
.detail-preview-frame { position: relative; aspect-ratio: 16 / 9; width: 100%; overflow: hidden; background: var(--card-bg, #111); transition: width .3s var(--ease-out), aspect-ratio .3s var(--ease-out), border-radius .3s ease; }
.detail-preview.mobile { padding: 24px 0; }
.detail-preview.mobile .detail-preview-frame { width: min(350px, 92%); aspect-ratio: 9 / 14; border-radius: 22px; border: 1px solid #303030; }

.prompt-panel { margin-top: 24px; border-radius: 18px; background: #0b0b0b; border: 1px solid #252525; overflow: hidden; }
.prompt-panel-head { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 12px 16px; padding: 16px 20px; border-bottom: 1px solid #1e1e1e; }
.prompt-panel-head h2 { margin: 0; font-family: var(--heading); font-size: 1.15rem; font-weight: 500; }
.prompt-panel-head small { color: #8e8e8e; font-size: .78rem; }
.prompt-panel-head code { color: #cfcfcf; font-family: ui-monospace, monospace; }
.verified-pill { padding: 4px 10px; border-radius: 999px; background: rgba(155,255,89,.14); border: 1px solid rgba(155,255,89,.35); color: var(--accent); font-size: .76rem; font-weight: 600; white-space: nowrap; }
.prompt-pre { margin: 0; padding: 20px; font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace; font-size: .82rem; line-height: 1.65; color: #e6e6e6; white-space: pre-wrap; word-break: break-word; max-height: 620px; overflow-y: auto; scrollbar-width: thin; scrollbar-color: #444 transparent; }

.detail-info { position: sticky; top: 106px; display: flex; flex-direction: column; gap: 18px; }
.detail-category { display: flex; justify-content: space-between; align-items: center; gap: 12px; font-size: .82rem; color: #aaa; }
.detail-info h1 { margin: 0; font-family: var(--heading); letter-spacing: -.05em; font-size: clamp(36px, 3.3vw, 60px); line-height: 1.04; font-weight: 500; }
.detail-description { margin: 0; color: #aaa; font-size: .98rem; line-height: 1.65; }
.detail-tags { display: flex; flex-wrap: wrap; gap: 7px; }
.detail-tags > span { color: #bbb; background: #151515; border-radius: 25px; padding: 4px 11px; font-size: .75rem; }

.detail-swatches { display: flex; flex-wrap: wrap; gap: 8px; }
.swatch { display: inline-flex; align-items: center; gap: 7px; padding: 5px 10px 5px 6px; border-radius: 999px; background: #121212; border: 1px solid #262626; font-size: .75rem; color: #cfcfcf; font-family: ui-monospace, monospace; }
.swatch i { width: 14px; height: 14px; border-radius: 50%; border: 1px solid rgba(255,255,255,.22); display: inline-block; }

.detail-purchase, .detail-how { background: #0c0c0c; border: 1px solid #222; border-radius: 16px; padding: 18px; display: flex; flex-direction: column; gap: 10px; }
.detail-price { display: flex; align-items: center; justify-content: space-between; margin-bottom: 4px; }
.unlocked-pill { padding: 4px 10px; border-radius: 999px; background: rgba(155,255,89,.14); border: 1px solid rgba(155,255,89,.35); color: var(--accent); font-size: .78rem; font-weight: 600; }
.detail-price small { color: #8e8e8e; font-size: .78rem; }
.detail-status { margin: 0; text-align: center; color: var(--accent); font-size: .82rem; min-height: 1.1em; }

.detail-facts { margin: 0; display: flex; flex-direction: column; gap: 10px; padding: 6px 2px; }
.detail-facts > div { display: flex; justify-content: space-between; gap: 16px; font-size: .86rem; }
.detail-facts dt { color: #8e8e8e; }
.detail-facts dd { margin: 0; color: #dedede; text-align: right; }

.like-design { align-self: flex-start; padding: 9px 14px; border-radius: 999px; background: #121212; border: 1px solid #262626; font-size: .84rem; }
.like-design.is-selected { color: #ff8fa3; border-color: rgba(255,77,109,.5); background: rgba(255,77,109,.12); }
.like-design.is-selected svg { fill: currentColor; }

.detail-how h2 { margin: 0 0 6px; font-family: var(--heading); font-size: 1.12rem; font-weight: 500; }
.detail-tools { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 12px 16px; border-radius: 14px; background: #0c0c0c; border: 1px solid #222; font-size: .82rem; color: #9a9a9a; }
.detail-tools .tool-strip { display: inline-flex; align-items: center; gap: 4px; }
.detail-tools .tool-icon { width: 30px; height: 30px; }
.detail-tools .tool-icon svg { width: 15px; height: 15px; }
.tool-icon:focus-visible .tool-tooltip { opacity: 1; transform: translateX(-50%) translateY(0); }
.detail-steps { display: flex; flex-direction: column; gap: 12px; }
.detail-steps > div { display: grid; grid-template-columns: 28px 1fr; gap: 2px 8px; }
.detail-steps span { grid-row: 1 / 3; font-size: .78rem; color: #707070; padding-top: 2px; font-variant-numeric: tabular-nums; }
.detail-steps h3 { margin: 0; font-size: .9rem; font-weight: 500; color: #eee; }
.detail-steps p { margin: 0; font-size: .82rem; color: #8e8e8e; }

.related-section { padding-top: 52px; }
.related-heading { display: flex; align-items: center; justify-content: space-between; margin-bottom: 24px; }
.related-heading h2 { margin: 0; font-family: var(--heading); font-size: 1.7rem; font-weight: 500; }

/* Sections */
.section-heading { margin-bottom: 44px; }
.section-heading.centered { text-align: center; }
.section-heading h2 { margin: 8px 0 12px; font-family: var(--heading); font-size: clamp(2rem, 3.6vw, 2.9rem); font-weight: 500; letter-spacing: -.035em; line-height: 1.06; }
.section-heading p { margin: 0 auto; max-width: 560px; color: #999; font-size: 1.02rem; line-height: 1.55; }
.section-kicker { display: inline-flex; font-size: .8rem; letter-spacing: .09em; text-transform: uppercase; color: #999; }

.pricing-section { padding-top: 88px; padding-bottom: 84px; }
.pricing-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 20px; }
.price-card { position: relative; display: flex; flex-direction: column; padding: 28px; border-radius: 22px; background: #0b0b0b; border: 1px solid #222; }
.price-card.lifetime { background: linear-gradient(160deg, #131313, #080808 65%); border-color: #363636; box-shadow: inset 0 1px 0 rgba(255,255,255,.08), 0 24px 60px rgba(0,0,0,.45); }
.lifetime-top-line { position: absolute; top: 0; left: 20%; right: 20%; height: 1px; background: linear-gradient(90deg, transparent, var(--accent), transparent); }
.plan-heading { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
.plan-heading h3 { margin: 0; font-family: var(--heading); font-size: 1.4rem; font-weight: 500; }
.lifetime-label { padding: 4px 10px; border-radius: 999px; background: var(--accent); color: var(--accent-ink); font-size: .72rem; font-weight: 600; }
.plan-intro { margin: 8px 0 22px; color: #999; font-size: .9rem; }
.price { font-family: var(--heading); font-size: 3.1rem; font-weight: 500; line-height: 1; letter-spacing: -.03em; }
.plan-period { margin: 6px 0 20px; color: #8e8e8e; font-size: .86rem; }
.price-card ul { list-style: none; margin: 22px 0 0; padding: 18px 0 0; border-top: 1px solid #1f1f1f; display: flex; flex-direction: column; gap: 11px; }
.price-card li > div { display: flex; gap: 10px; font-size: .88rem; color: #d4d4d4; }
.chk { color: var(--accent); font-weight: 700; }

/* Highlight Cards */
.how-section { padding-top: 52px; padding-bottom: 88px; }
.process-list { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 18px; }
.highlight-card-group { min-width: 0; transition: transform .5s var(--ease-out); }
.highlight-card-group:hover { transform: translateY(-7px) rotate(-.35deg); }
.highlight-card { position: relative; isolation: isolate; height: 100%; min-height: 410px; border-radius: 22px; background: linear-gradient(145deg, #020202 0%, #0b0b0b 48%, #030303 100%); border: 1px solid rgba(255,255,255,.09); overflow: hidden; box-shadow: 0 24px 70px rgba(0,0,0,.5); transition: border-color .45s, box-shadow .45s; }
.highlight-card-group:hover .highlight-card { border-color: rgba(255,255,255,.22); box-shadow: 0 30px 90px rgba(0,0,0,.65), 0 0 38px rgba(255,255,255,.035); }
.highlight-card-atmosphere { position: absolute; inset: 0; z-index: -1; pointer-events: none; overflow: hidden; }
.highlight-card-wash { position: absolute; inset: 0; opacity: .45; background: linear-gradient(35deg, rgba(255,255,255,.015), rgba(255,255,255,.07)); transition: opacity .45s; }
.highlight-card-group:hover .highlight-card-wash { opacity: .75; }
.highlight-card-orb { position: absolute; border-radius: 999px; filter: blur(38px); opacity: .22; background: rgba(255,255,255,.08); transition: transform .7s, opacity .7s; }
.highlight-card-orb-primary { width: 190px; height: 190px; bottom: -75px; left: -90px; }
.highlight-card-orb-secondary { width: 96px; height: 96px; top: 86px; right: -42px; opacity: .15; }
.highlight-card-group:hover .highlight-card-orb-primary { opacity: .4; transform: scale(1.18) translate(12px, -8px); }
.highlight-card-content { position: relative; z-index: 1; padding: 34px 26px 26px; display: flex; flex-direction: column; align-items: center; text-align: center; height: 100%; }
.highlight-card-icon { position: relative; width: 68px; height: 68px; margin-bottom: 22px; display: grid; place-items: center; }
.highlight-card-icon-ring { position: absolute; inset: 0; border-radius: 50%; border: 1px solid rgba(255,255,255,.15); }
.highlight-card-icon-ring-delayed { inset: -8px; border-color: rgba(255,255,255,.06); }
.highlight-card-icon-core { font-family: var(--heading); font-size: 1.15rem; font-weight: 600; color: #f2f2f2; }
.highlight-card h3 { margin: 0 0 10px; font-family: var(--heading); font-size: 1.25rem; font-weight: 500; }
.highlight-card p { margin: 0 0 20px; color: #999; font-size: .9rem; line-height: 1.55; }
.highlight-card ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 8px; font-size: .84rem; color: #cfcfcf; }
.highlight-card-divider { margin-top: auto; padding-top: 22px; width: 100%; border-bottom: 1px solid rgba(255,255,255,.07); }
.highlight-card-dots { display: flex; gap: 6px; padding-top: 14px; }
.highlight-card-dots span { width: 5px; height: 5px; border-radius: 50%; background: rgba(255,255,255,.28); }

/* FAQ */
.faq-section { display: grid; grid-template-columns: .8fr 1.2fr; align-items: start; gap: 85px; padding-top: 80px; padding-bottom: 100px; }
.faq-section .section-heading p { margin-left: 0; }
.faq-list details { padding: 21px 0; }
.faq-list details + details { border-top: 1px solid #1e1e1e; }
.faq-list summary { cursor: pointer; color: #dedede; display: flex; justify-content: space-between; align-items: center; gap: 25px; font-size: 1.0625rem; list-style: none; }
.faq-list summary::-webkit-details-marker { display: none; }
.faq-list summary svg { color: #8c8c8c; flex-shrink: 0; transition: transform .2s; }
.faq-list details[open] summary svg { transform: rotate(45deg); }
.faq-list p { color: #aaa; margin: 16px 25px 2px 0; font-size: .9375rem; line-height: 1.75; }

/* Closing CTA Mosaic */
.closing-cta.closing-cta--mosaic { position: relative; isolation: isolate; margin: 15px var(--gutter) 0; min-height: clamp(380px, 38vw, 560px); border-radius: 26px; overflow: hidden; display: grid; place-items: center; background: #080808; border: 1px solid #222; }
.closing-mosaic { position: absolute; inset: -16px; z-index: 0; display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; opacity: .28; transform: scale(1.04); filter: saturate(.7); }
.closing-mosaic img { width: 100%; height: 100%; object-fit: cover; border-radius: 10px; }
.closing-overlay { position: absolute; inset: 0; z-index: 1; background: radial-gradient(circle at 50% 50%, rgba(8,8,8,.76), rgba(8,8,8,.94) 72%); }
.closing-copy { position: relative; z-index: 2; max-width: 600px; padding: 54px 36px; text-align: center; border-radius: 24px; background: rgba(12,12,12,.55); -webkit-backdrop-filter: blur(14px); backdrop-filter: blur(14px); border: 1px solid rgba(255,255,255,.1); }
.closing-copy h2 { margin: 0 0 14px; font-family: var(--heading); letter-spacing: -.05em; font-size: clamp(34px, 3.4vw, 58px); font-weight: 400; line-height: 1.1; }
.closing-copy p { margin: 0 0 26px; color: #b5b5b5; font-size: 1rem; line-height: 1.65; }
.closing-actions { display: flex; flex-wrap: wrap; justify-content: center; gap: 14px; }

/* Wordmark Spotlight */
.wordmark-stage { position: relative; margin: 56px var(--gutter) 12px; height: clamp(72px, 14vw, 220px); display: grid; place-items: center; overflow: hidden; user-select: none; }
.wordmark-text { grid-area: 1 / 1; font-family: var(--heading); font-size: clamp(4.2rem, 17vw, 17rem); font-weight: 600; letter-spacing: .08em; line-height: .85; white-space: nowrap; }
.wordmark-base { color: #111; }
.wordmark-shine { color: #fff; opacity: 0; pointer-events: none; text-shadow: 0 0 24px rgba(255,255,255,.35); -webkit-mask-image: radial-gradient(ellipse 180px 120px at var(--mx, 50%) var(--my, 50%), #000 0%, rgba(0,0,0,.7) 25%, transparent 80%); mask-image: radial-gradient(ellipse 180px 120px at var(--mx, 50%) var(--my, 50%), #000 0%, rgba(0,0,0,.7) 25%, transparent 80%); transition: opacity .25s ease; }
.wordmark-stage:hover .wordmark-shine { opacity: .65; }

/* Footer */
.site-footer { padding: 72px max(35px, 50vw - 720px) 36px; }
.footer-main { display: grid; grid-template-columns: 1.2fr 2fr; gap: 48px; margin-bottom: 42px; }
.footer-intro p { margin: 14px 0 0; color: #8e8e8e; font-size: .88rem; line-height: 1.55; }
.social-links { display: flex; align-items: center; gap: 8px; margin-top: 18px; }
.social-links a { display: inline-grid; place-items: center; width: 36px; height: 36px; border-radius: 50%; background: rgba(255,255,255,.05); border: 1px solid rgba(255,255,255,.1); color: #bbb; transition: background .16s, color .16s, border-color .16s, transform .16s; }
.social-links a:hover { background: rgba(255,255,255,.12); border-color: rgba(255,255,255,.22); color: #fff; transform: translateY(-1px); }
.footer-link-columns { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 28px; }
.footer-link-columns h3 { margin: 0 0 14px; font-size: .86rem; font-weight: 600; color: #f2f2f2; }
.footer-link-columns ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 9px; }
.footer-category-list { display: grid !important; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 9px 14px !important; }
.footer-link-columns a { font-size: .84rem; color: #8e8e8e; transition: color .14s; }
.footer-link-columns a:hover { color: #f2f2f2; }
.footer-bottom { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 12px; padding-top: 22px; border-top: 1px solid #1a1a1a; font-size: .8rem; color: #707070; }

/* Responsive */
@media (max-width: 1279px) {
  .catalog-grid { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .process-list { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .detail-layout { grid-template-columns: 1fr; }
  .detail-info { position: static; }
}
@media (max-width: 999px) {
  .nav-pill, .search-pill { display: none; }
  .mobile-search-trigger, .mobile-menu-wrap { display: block; position: relative; }
  .mobile-navigation { position: absolute; top: calc(100% + 10px); right: 0; min-width: 190px; padding: 8px; border-radius: 16px; background: #0f0f0f; border: 1px solid #2b2b2b; box-shadow: 0 24px 60px rgba(0,0,0,.7); display: flex; flex-direction: column; gap: 2px; }
  .mobile-navigation a { padding: 10px 12px; border-radius: 10px; font-size: .9rem; color: #dedede; }
  .catalog-toolbar { grid-template-columns: 1fr; gap: 10px; }
  .type-pills { justify-self: start; }
  .toolbar-center { justify-content: flex-start; flex-wrap: wrap; }
  .access-actions { justify-self: start; }
  .pricing-grid { grid-template-columns: 1fr; }
  .faq-section { grid-template-columns: 1fr; gap: 28px; }
  .footer-main { grid-template-columns: 1fr; }
}
@media (max-width: 749px) {
  :root { --gutter: 18px; }
  .site-header { --header-height: 68px; grid-template-columns: auto 1fr; }
  .detail-main { padding-top: 22px; }
  .breadcrumb { margin-bottom: 16px; }
  .header-liked span { display: none; }
  .header-liked { width: 38px; height: 38px; padding: 0; }
  .hero { min-height: 620px; padding: 140px 18px 80px; }
  .category-zone { display: none; }
  .category-mobile { display: inline-flex; }
  .catalog-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 18px 12px; }
  .process-list { grid-template-columns: 1fr; }
  .closing-mosaic { grid-template-columns: repeat(2, 1fr); }
  .footer-link-columns { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}
@media (max-width: 460px) {
  .catalog-grid { grid-template-columns: 1fr; }
  .footer-link-columns { grid-template-columns: 1fr; }
}

/* Announcement Marquee */
.announcement-bar { position: relative; z-index: 50; height: 34px; display: flex; align-items: center; overflow: hidden; background: #0c0c0c; border-bottom: 1px solid #1e1e1e; font-size: .78rem; color: #cfcfcf; }
.announcement-track { display: flex; align-items: center; gap: 38px; white-space: nowrap; animation: vx-marquee 30s linear infinite; padding-left: 24px; }
.announcement-track b { color: var(--accent); font-weight: 600; }
.announcement-track code { font-family: ui-monospace, monospace; background: #191919; padding: 1px 6px; border-radius: 5px; }
.announcement-close { position: absolute; right: 0; top: 0; bottom: 0; width: 42px; padding-left: 12px; border-radius: 0; background: linear-gradient(90deg, rgba(12,12,12,0), #0c0c0c 42%); color: #aaa; font-size: 1rem; line-height: 1; display: grid; place-items: center; }
.announcement-close:hover { color: #fff; background: linear-gradient(90deg, rgba(12,12,12,0), #181818 42%); }
@keyframes vx-marquee { from { transform: translateX(0); } to { transform: translateX(-33.333%); } }
@media (prefers-reduced-motion: reduce) { .announcement-track { animation: none; } }

/* Language Pill & Pending State */
.language-pill { display: inline-grid; place-items: center; height: 40px; min-width: 42px; padding: 0 11px; border-radius: 999px; background: #0d0d0d; border: 1px solid #282828; font-size: .78rem; font-weight: 600; color: #cfcfcf; }
.language-pill:hover { border-color: #555; color: #fff; }
.catalog-grid.catalog-pending { opacity: .52; transition: opacity .18s ease; }

/* Rocks Hero & Glass Header */
.hero.rocks-hero { background: #050608; cursor: grab; }
.hero.rocks-hero.rocks-dragging { cursor: grabbing; }
.rocks-stage { position: absolute; inset: 0; z-index: 0; pointer-events: none; overflow: hidden; }
.rocks-stage canvas { width: 100%; height: 100%; display: block; }
.rocks-exit { position: absolute; right: var(--gutter); bottom: 22px; z-index: 3; padding: 8px 13px; border-radius: 999px; background: rgba(10,10,10,.82); border: 1px solid rgba(255,255,255,.22); font-size: .8rem; color: #f2f2f2; pointer-events: auto; }
.rocks-exit:hover { background: #252525; }
.site-header.rocks-glass-header .nav-pill, .site-header.rocks-glass-header .search-pill { background: rgba(20,20,24,.45); -webkit-backdrop-filter: blur(16px) saturate(1.4); backdrop-filter: blur(16px) saturate(1.4); border-color: rgba(255,255,255,.18); }

/* Closing CTA Motion Toggle */
.closing-video-toggle { position: absolute; right: 18px; bottom: 18px; z-index: 4; width: 38px; height: 38px; border-radius: 50%; background: rgba(10,10,10,.78); border: 1px solid rgba(255,255,255,.2); color: #eee; font-size: .78rem; display: grid; place-items: center; }
.closing-video-toggle:hover { background: #222; }
.closing-mosaic { animation: vx-drift 26s ease-in-out infinite alternate; }
.closing-mosaic.is-paused { animation-play-state: paused; }
@keyframes vx-drift { from { transform: scale(1.04) translateY(0); } to { transform: scale(1.08) translateY(-12px); } }
@media (prefers-reduced-motion: reduce) { .closing-mosaic { animation: none; } }

/* Detail Action Row & Favorite Feedback */
.detail-action-row { display: grid; grid-template-columns: 1fr auto; gap: 8px; }
.favorite-feedback { margin: -8px 0 0; font-size: .8rem; color: var(--accent); min-height: 1.1em; }
.footer-legal { display: flex; flex-wrap: wrap; align-items: center; gap: 18px; }
.footer-legal a:hover, .footer-privacy:hover { color: #f2f2f2; }
.footer-privacy { padding: 0; font-size: inherit; color: inherit; transition: color .14s; }
.privacy-dialog .close-dialog { position: absolute; top: 16px; right: 16px; }
.privacy-dialog h2 { margin: 0 0 12px; padding-right: 36px; font-family: var(--heading); font-size: 1.45rem; font-weight: 500; }
.privacy-desc { margin: 0 0 18px; color: #a9a9a9; font-size: .92rem; line-height: 1.6; }
.privacy-actions { display: flex; flex-direction: column; gap: 10px; }
.privacy-dialog .detail-status { margin-top: 12px; }

/* Subpages: Pricing Compare, Contact, Legal */
.subpage-main { padding-bottom: 84px; }
.centered-hero { text-align: center; }
.compare-section { padding-top: 18px; padding-bottom: 48px; }
.compare-table-wrap { overflow-x: auto; border-radius: 18px; border: 1px solid #222; background: #0a0a0a; }
.compare-table { width: 100%; border-collapse: collapse; font-size: .92rem; }
.compare-table th, .compare-table td { padding: 15px 18px; text-align: left; border-bottom: 1px solid #1b1b1b; }
.compare-table th { background: #101010; color: #f2f2f2; font-weight: 600; }
.compare-table td { color: #c8c8c8; }
.compare-table tr:last-child td { border-bottom: 0; }
.single-offer { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 20px; padding: 28px; margin: 0 var(--gutter); border-radius: 20px; background: #0c0c0c; border: 1px solid #242424; }
.single-offer h3 { margin: 0 0 6px; font-family: var(--heading); font-size: 1.35rem; }
.single-offer p { margin: 0; color: #999; font-size: .92rem; }

.contact-layout { display: grid; grid-template-columns: .9fr 1.1fr; gap: 56px; padding-top: 64px; align-items: start; }
.contact-copy h1 { margin: 10px 0 14px; font-family: var(--heading); font-size: clamp(2.4rem, 4.5vw, 3.8rem); letter-spacing: -.04em; font-weight: 500; }
.contact-copy p { color: #a9a9a9; font-size: 1.02rem; line-height: 1.6; max-width: 440px; }
.contact-facts { margin: 28px 0 0; display: flex; flex-direction: column; gap: 12px; }
.contact-facts > div { display: flex; justify-content: space-between; max-width: 380px; font-size: .88rem; padding-bottom: 10px; border-bottom: 1px solid #1c1c1c; }
.contact-facts dt { color: #888; }
.contact-facts dd { margin: 0; color: #eee; }
.contact-form { display: flex; flex-direction: column; gap: 16px; padding: 28px; border-radius: 22px; background: #0b0b0b; border: 1px solid #242424; }
.contact-form label { display: flex; flex-direction: column; gap: 7px; font-size: .86rem; color: #cfcfcf; }
.contact-form label > span { display: flex; justify-content: space-between; }
.contact-form label small { color: #707070; font-size: .75rem; }
.contact-form input, .contact-form textarea { padding: 12px 14px; border-radius: 12px; background: #121212; border: 1px solid #2b2b2b; color: #f2f2f2; outline: 0; resize: vertical; }
.contact-form input:focus, .contact-form textarea:focus { border-color: #666; }
.full-select { width: 100%; }
.contact-feedback { margin: 0; font-size: .86rem; text-align: center; min-height: 1.2em; }
.contact-feedback.is-ok { color: var(--accent); }
.contact-feedback.is-error { color: #ff8fa3; }

.legal-main { max-width: 780px; padding-top: 64px; padding-bottom: 90px; }
.legal-main h1 { margin: 0 0 8px; font-family: var(--heading); font-size: clamp(2.1rem, 4vw, 3.2rem); letter-spacing: -.035em; }
.legal-updated { color: #888; font-size: .86rem; margin-bottom: 32px; }
.legal-main section { margin-bottom: 26px; }
.legal-main h2 { font-family: var(--heading); font-size: 1.25rem; margin: 0 0 8px; }
.legal-main p { color: #b3b3b3; line-height: 1.7; margin: 0; }
@media (max-width: 900px) { .contact-layout { grid-template-columns: 1fr; gap: 32px; } }

/* Exact Overflow Selection & Listbox Active Option Styles */
.category-more-wrap.has-selection .category-more-btn { border-color: rgba(155,255,89,.6); color: var(--accent); background: rgba(155,255,89,.08); }
.select-popover .select-option { display: flex; align-items: center; justify-content: flex-start; gap: 10px; width: 100%; padding: 9px 12px; border-radius: 10px; font-size: .86rem; color: #d4d4d4; text-align: left; }
.select-popover .select-option.option-active, .select-popover .select-option:hover { background: rgba(255,255,255,.11); color: #fff; }
.select-popover .select-option[aria-selected="true"] { color: #fff; font-weight: 500; }
.select-check { color: var(--accent); font-weight: 700; margin-left: 6px; }
"####;
