/// Embedded obsidian dark-mode stylesheet served at `/static/styles.css`.
pub const STYLES_CSS: &str = r####"@property --light-angle { syntax: "<angle>"; inherits: false; initial-value: 0deg; }

:root {
  --bg: #000000;
  --surface: #080808;
  --raised: #121212;
  --ink: #f2f2f2;
  --secondary: #a9a9a9;
  --line: #303030;
  --accent: #9bff59;
  --accent-ink: #14220c;
  --promo-banner-height: 36px;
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
.button.white { color: #111; background: linear-gradient(#fff, #dedede); border: 1px solid #eee; box-shadow: inset 0 1px #fff, 0 0 0 3px #ffffff05; }
.button.white:hover { background: linear-gradient(#fff, #eaeaea); box-shadow: 0 0 28px #ffffff30; }
.button.secondary, .button.subtle { -webkit-backdrop-filter: blur(30px); backdrop-filter: blur(30px); color: #fff; background-color: #ffffff0d; border: 1px solid #ffffff0d; font-weight: 500; box-shadow: none; }
.button.secondary:hover, .button.subtle:hover { color: #000; background-color: #fff; border-color: #fff; box-shadow: none; }

.icon-button { display: inline-grid; place-items: center; width: 40px; height: 40px; border-radius: 50%; background: rgba(255,255,255,.06); border: 1px solid rgba(255,255,255,.11); color: #f1f1f1; }
.icon-button:hover { background: rgba(255,255,255,.13); }
.text-link { display: inline-flex; align-items: center; gap: 6px; color: #dedede; font-size: .9375rem; font-weight: 500; transition: color .15s ease; }
.text-link:hover { color: #fff; }

/* Section Divider */
.section-line { isolation: isolate; position: relative; z-index: 1; height: 1px; margin: 0 var(--gutter); pointer-events: none; background: linear-gradient(90deg, #0000, #202020 12%, #292929 50%, #202020 88%, #0000); }
.divider-highlight { position: absolute; left: 50%; top: 0; width: 300px; max-width: 60%; height: 1px; transform: translateX(-50%); background: linear-gradient(90deg, #0000, #8f8f8fab, #0000); }
.divider-light { position: absolute; left: 50%; top: 0; z-index: -1; width: 440px; max-width: 80%; height: 120px; transform: translateX(-50%); background: radial-gradient(at 50% 0, #c8c8c814, #0000 72%); -webkit-mask-image: linear-gradient(#000, #0000); mask-image: linear-gradient(#000, #0000); }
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
.search-pill { display: flex; align-items: center; gap: 8px; width: 214px; min-width: 196px; flex-shrink: 0; height: 42px; padding: 0 12px; border-radius: 30px; background: #0d0d0d; border: 1px solid #282828; color: #aaa; transition: border-color .18s ease, width .22s var(--ease-out); }
.search-pill:focus-within { border-color: #777; width: 252px; color: #eee; }
.search-pill svg { flex-shrink: 0; }
.search-pill input { width: 100%; min-width: 0; background: none; border: 0; outline: 0; font-size: .875rem; color: #eee; }
.search-pill input::placeholder { color: #8e8e8e; }
.search-pill kbd { flex-shrink: 0; font: .68rem var(--body); white-space: nowrap; color: #9a9a9a; background: #191919; border: 1px solid #2d2d2d; border-radius: 6px; padding: 2px 6px; }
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
.hero { position: relative; isolation: isolate; min-height: 908px; padding: 193px 24px 115px; display: flex; align-items: center; justify-content: center; overflow: hidden; background: linear-gradient(135deg, #000 4%, #090909 42%, #020202 72%, #000); }
.hero-content { position: relative; z-index: 2; max-width: 860px; text-align: center; display: flex; flex-direction: column; align-items: center; pointer-events: none; }
.hero-content a, .hero-content .tool-icon { pointer-events: auto; }
.hero h1 { font-family: var(--heading); letter-spacing: -.055em; text-shadow: 0 2px 25px #0009; margin: 0 auto 25px; font-size: clamp(56px, 5.7vw, 100px); font-weight: 500; line-height: 1.04; }
.hero p { color: #aaa; text-wrap: balance; text-shadow: 0 2px 10px #000; max-width: 660px; margin: 0 auto; font-size: 1.25rem; line-height: 1.6; }
.hero-actions { display: flex; flex-wrap: wrap; justify-content: center; align-items: center; gap: 16px; margin-top: 34px; }
.hero-actions .button { min-height: 54px; padding: 14px 29px; font-size: 1rem; }

/* Tool Strip — Overlapping Chrome Circles */
.tool-strip { display: flex; align-items: center; gap: 12px; }
.tool-strip.hero-tools { justify-content: center; gap: 0; width: fit-content; margin: 0 auto 25px; padding: 0; border-radius: 0; background: none; border: 0; box-shadow: none; }
.tool-icon { position: relative; display: grid; place-items: center; width: 34px; height: 34px; border-radius: 50%; background: linear-gradient(#262626, #080808); border: 1px solid #ffffff1c; transition: transform .2s var(--ease-out), border-color .2s, box-shadow .2s; }
.hero-tools .tool-icon { flex: 0 0 42px; width: 42px; height: 42px; margin-right: -5px; background: linear-gradient(#323232, #050505); border: 1px solid #ffffff26; box-shadow: 0 3px 10px #0008, inset 0 1px 0 #ffffff18; }
.hero-tools .tool-icon:last-child { margin-right: 0; }
.hero-tools .tool-icon:first-child { z-index: 6; }
.hero-tools .tool-icon:nth-child(2) { z-index: 5; }
.hero-tools .tool-icon:nth-child(3) { z-index: 4; }
.hero-tools .tool-icon:nth-child(4) { z-index: 3; }
.hero-tools .tool-icon:nth-child(5) { z-index: 2; }
.hero-tools .tool-icon:nth-child(6) { z-index: 1; }
.tool-icon:hover, .tool-icon:focus-visible { transform: translateY(-2px); border-color: #ffffff40; }
.hero-tools .tool-icon:hover, .hero-tools .tool-icon:focus-visible { transform: translateY(-5px); z-index: 20; box-shadow: 0 8px 20px #000a; }
.tool-tooltip { position: absolute; bottom: calc(100% + 9px); left: 50%; transform: translateX(-50%) translateY(4px); padding: 4px 9px; border-radius: 8px; background: #161616; border: 1px solid #333; color: #f2f2f2; font-size: .72rem; font-weight: 500; white-space: nowrap; opacity: 0; visibility: hidden; pointer-events: none; transition: opacity .16s ease, transform .16s ease, visibility .16s; }
.tool-icon:hover .tool-tooltip, .tool-icon:focus-visible .tool-tooltip { opacity: 1; visibility: visible; transform: translateX(-50%) translateY(0); }

/* True 3D Isometric Chrome Cubes */
.chrome-stage { position: absolute; inset: 0; z-index: 0; pointer-events: none; overflow: hidden; }
.chrome-fallback { position: absolute; inset: 0; perspective: 900px; opacity: .22; overflow: hidden; }
.css-cube { position: absolute; left: var(--x); top: var(--y); width: var(--s, 45px); height: var(--s, 45px); transform-style: preserve-3d; transform: rotateX(24deg) rotateY(-34deg) rotate(12deg); will-change: transform; }
.css-cube i { position: absolute; inset: 0; border-radius: 5px; -webkit-backface-visibility: hidden; backface-visibility: hidden; background: linear-gradient(135deg, #0c0c0c 10%, #020202 42%, #333 49%, #080808 58%, #050505); border: 1px solid #6665; }
.css-cube i:first-child { transform: translateZ(calc(var(--s, 45px) / 2)); }
.css-cube i:nth-child(2) { transform: rotateY(180deg) translateZ(calc(var(--s, 45px) / 2)); }
.css-cube i:nth-child(3) { transform: rotateY(90deg) translateZ(calc(var(--s, 45px) / 2)); background: linear-gradient(90deg, #060606, #191919 30%, #010101 70%); }
.css-cube i:nth-child(4) { transform: rotateY(-90deg) translateZ(calc(var(--s, 45px) / 2)); }
.css-cube i:nth-child(5) { transform: rotateX(90deg) translateZ(calc(var(--s, 45px) / 2)); background: linear-gradient(135deg, #333, #0c0c0c 20%, #010101 70%); }
.css-cube i:nth-child(6) { transform: rotateX(-90deg) translateZ(calc(var(--s, 45px) / 2)); }
.cube-0 { --x: 6%; --y: 20%; --s: 78px; }
.cube-1 { --x: 16%; --y: 53%; --s: 48px; }
.cube-2 { --x: 23%; --y: 13%; --s: 42px; }
.cube-3 { --x: 8%; --y: 79%; --s: 42px; }
.cube-4 { --x: 36%; --y: 84%; --s: 50.4px; }
.cube-5 { --x: 52%; --y: 8%; --s: 37.2px; }
.cube-6 { --x: 68%; --y: 83%; --s: 40.8px; }
.cube-7 { --x: 82%; --y: 13%; --s: 75.6px; }
.cube-8 { --x: 91%; --y: 55%; --s: 43.2px; }
.cube-9 { --x: 76%; --y: 48%; --s: 33.6px; }
.cube-10 { --x: 92%; --y: 82%; --s: 51.6px; }
.cube-11 { --x: 37%; --y: 1%; --s: 30px; }

/* Library Hero & Section */
.library-hero { padding: 56px var(--gutter) 24px; }
.library-hero h1 { margin: 0 0 10px; font-family: var(--heading); font-size: clamp(2rem, 3.8vw, 3.1rem); font-weight: 500; letter-spacing: -.035em; }
.library-hero p { margin: 0; color: var(--secondary); font-size: 1.05rem; }
.library-section { padding: 31px var(--gutter) 64px; }

.library-search { display: flex; align-items: center; gap: 10px; max-width: 680px; margin-bottom: 22px; padding: 12px 16px; border-radius: 999px; background: #0d0d0d; border: 1px solid #2b2b2b; color: #999; }
.library-search:focus-within { border-color: #666; color: #f2f2f2; }
.library-search input { width: 100%; background: none; border: 0; outline: 0; font-size: .95rem; color: #f2f2f2; }

/* Exact Graphite Toolbar */
.catalog-toolbar { position: relative; z-index: 30; display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: 12px; margin-bottom: 27px; overflow: visible; }
.toolbar-center { display: flex; align-items: center; justify-content: center; gap: 10px; min-width: 0; overflow: visible; }
.type-pills { display: inline-flex; align-items: center; gap: 3px; padding: 4px; border-radius: 30px; background: #0a0a0a; border: 1px solid #292929; white-space: nowrap; }
.type-pills button { display: inline-flex; align-items: center; gap: 7px; color: #aaa; border-radius: 25px; padding: 8px 14px; font-size: .875rem; font-weight: 500; transition: background .16s, color .16s; }
.type-pills button svg { flex-shrink: 0; opacity: .78; }
.type-pills button:hover { color: #eee; }
.type-pills button[aria-pressed="true"] { color: #eee; background: #242424; box-shadow: inset 0 0 0 1px #383838; }
.type-pills button[aria-pressed="true"] svg { opacity: 1; }

.category-zone { display: flex; align-items: center; justify-content: center; justify-self: center; width: fit-content; gap: 3px; padding: 4px; border-radius: 30px; background: #0a0a0a; border: 1px solid #292929; max-width: 100%; min-width: 0; position: relative; }
.category-strip { display: flex; align-items: center; gap: 3px; min-width: 0; overflow: hidden; border-radius: 25px; }
.category-strip > button { flex-shrink: 0; display: inline-flex; align-items: center; gap: 6px; padding: 8px 12px; border-radius: 25px; font-size: .875rem; color: #aaa; white-space: nowrap; transition: background .16s, color .16s; }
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
.select-popover { position: absolute; left: 0; top: calc(100% + 9px); z-index: 100; min-width: 215px; max-height: min(340px, calc(100svh - 140px)); overflow-y: auto; overscroll-behavior: contain; scrollbar-width: thin; scrollbar-color: #555 transparent; padding: 9px; border-radius: 21px; background: linear-gradient(150deg, #303030e8, #0d0d0df5 70%); -webkit-backdrop-filter: blur(30px); backdrop-filter: blur(30px); border: 1px solid #ffffff20; box-shadow: 0 18px 50px #0009, inset 0 1px #ffffff12; display: flex; flex-direction: column; gap: 2px; }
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
.category-overflow-menu button svg { flex-shrink: 0; opacity: .78; }
.category-overflow-menu button > span:first-of-type { flex: 1; min-width: 0; }
.category-overflow-menu button > span.select-check { flex: 0 0 auto; }
.category-overflow-menu button:hover { background: rgba(255,255,255,.1); color: #fff; }

.pill-select { appearance: none; -webkit-appearance: none; height: 40px; padding: 0 32px 0 14px; border-radius: 30px; background: #0a0a0a url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' viewBox='0 0 24 24' fill='none' stroke='%23aaa' stroke-width='2'%3E%3Cpath d='m6 9 6 6 6-6'/%3E%3C/svg%3E") no-repeat right 12px center; border: 1px solid #292929; color: #dedede; font-size: .875rem; font-weight: 500; cursor: pointer; }
.pill-select:hover { border-color: #444; background-color: #141414; }
.access-actions { display: flex; align-items: center; gap: 12px; justify-self: end; }
.clear-filters { display: inline-flex; align-items: center; gap: 6px; white-space: nowrap; color: #aaa; padding: 8px 4px; font-size: .875rem; transition: color .15s ease; }
.clear-filters svg { opacity: .8; }
.clear-filters:hover { color: #fff; }
.clear-filters:hover svg { opacity: 1; }

/* Catalog Grid */
.catalog-grid { position: relative; z-index: 1; display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 28px 20px; }
@media (max-width: 1599px) { .catalog-grid { grid-template-columns: repeat(4, minmax(0, 1fr)); } }

.design-card { position: relative; min-width: 0; }
.design-card > a { display: block; border-radius: 10px; }
.thumbnail { position: relative; aspect-ratio: 16 / 9; border-radius: 10px; overflow: hidden; background: #282828; transition: box-shadow .2s; }
.design-card > a:hover .thumbnail, .design-card > a:focus-visible .thumbnail { box-shadow: 0 0 0 1px #777; }
.catalog-media { position: relative; z-index: 2; width: 100%; height: 100%; object-fit: cover; display: block; }
.catalog-media-video { position: absolute; inset: 0; z-index: 3; opacity: 0; transition: opacity .35s ease; }
.catalog-media-video.is-playing { opacity: 1; }
.catalog-media-fallback { position: absolute; inset: 0; z-index: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; padding: 14px; text-align: center; background: radial-gradient(circle at 25% 20%, color-mix(in srgb, var(--card-accent, #9bff59) 24%, transparent), var(--card-bg, #111) 75%); }
.catalog-media-fallback span { font-family: var(--heading); font-size: 1rem; font-weight: 500; color: #eee; }
.catalog-media-fallback small { color: #9a9a9a; font-size: .78rem; }

.thumbnail-hover { position: absolute; bottom: 11px; right: 11px; z-index: 4; width: 34px; height: 34px; border-radius: 50%; display: grid; place-items: center; background: #eee; color: #111; opacity: 0; transform: translateY(8px); transition: all .2s; }
.design-card > a:hover .thumbnail-hover, .design-card > a:focus-visible .thumbnail-hover { opacity: 1; transform: translateY(0); }

.card-new-badge { position: absolute; top: 12px; left: 12px; z-index: 5; display: inline-flex; align-items: center; padding: 5px 10px; border-radius: 100px; background: var(--accent); border: 1px solid var(--accent); color: var(--accent-ink); font-size: 12px; font-weight: 600; line-height: 1.2; white-space: nowrap; pointer-events: none; }
.card-likes { position: absolute; top: 12px; right: 12px; z-index: 6; display: inline-flex; align-items: center; gap: 6px; padding: 6px 9px; border-radius: 100px; background: #0a0a0ac9; border: 1px solid #ffffff12; -webkit-backdrop-filter: blur(12px); backdrop-filter: blur(12px); color: #eee; font-size: 12px; font-weight: 500; line-height: 1; font-variant-numeric: tabular-nums; opacity: 0; transition: opacity .18s, background .15s, color .15s; }
.design-card:hover .card-likes, .design-card:focus-within .card-likes, .card-likes.is-selected, .card-likes:focus-visible { opacity: 1; }
@media (hover: none) { .design-card > .card-likes { opacity: 1; } }
.card-likes:hover { background: #262626e6; color: #fff; }
.card-likes.is-selected { background: #303030e6; border-color: #ffffff30; color: #fff; }
.card-likes.is-selected svg { fill: currentColor; }

.card-info { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 11px 2px 0; }
.card-meta { flex: 1; min-width: 0; display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 8px; }
.card-info h3 { margin: 0; font-size: 1rem; font-family: var(--body); letter-spacing: -.2px; font-weight: 500; color: #f1f1f1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.card-category { font-size: .75rem; color: #999; white-space: nowrap; }
.access-badge { flex-shrink: 0; display: inline-flex; align-items: center; gap: 4px; font-size: .75rem; color: #aaa; }
.access-badge.free { background: #191919; border-radius: 5px; padding: 1px 6px; color: #d4d4d4; }

.catalog-more, .catalog-load-more { display: flex; justify-content: center; margin-top: 38px; }
.empty-state { text-align: center; color: #aaa; padding: 90px 20px; display: flex; flex-direction: column; align-items: center; gap: 12px; }
.empty-state h1, .empty-state h2 { margin: 0; color: #eee; font-family: var(--heading); font-size: 2rem; font-weight: 500; }

/* Detail Page */
.detail-main { padding: 28px var(--gutter) 80px; }
.breadcrumb { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-bottom: 22px; font-size: .84rem; color: #8e8e8e; }
.breadcrumb a { display: inline-flex; align-items: center; gap: 4px; color: #dedede; }
.detail-layout { display: grid; grid-template-columns: minmax(0, 1fr) minmax(340px, 29%); align-items: start; gap: 40px; }
.detail-visual { min-width: 0; position: sticky; top: 110px; }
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
.verified-pill.structural { background: rgba(255,255,255,.06); border-color: rgba(255,255,255,.16); color: #b7b7b7; }
.visual-notes-bar { margin: 0; padding: 10px 20px; border-bottom: 1px solid #1e1e1e; background: rgba(155,255,89,.04); color: #b9d7a8; font-size: .78rem; line-height: 1.5; }
.visual-notes-bar.pending { background: rgba(255,255,255,.02); color: #8c8c8c; }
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
.detail-tools { margin-top: 10px; }
.detail-tools > span { color: #aaa; margin-bottom: 14px; font-size: .875rem; display: block; }
.detail-tools .tool-strip { display: flex; align-items: center; gap: 10px; }
.detail-tools .tool-icon { width: 34px; height: 34px; }
.detail-tools .tool-icon svg { width: 16px; height: 16px; }
.tool-icon:focus-visible .tool-tooltip { opacity: 1; visibility: visible; transform: translateX(-50%) translateY(0); }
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
.pricing-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 23px; margin-top: 59px; }
.price-card { isolation: isolate; position: relative; display: flex; flex-direction: column; min-width: 0; padding: 34px 29px 26px; border-radius: 20px; background: linear-gradient(180deg, #0a0a0a 0%, #030303 100%); border: 1px solid transparent; }
.price-card > * { position: relative; z-index: 1; }
.price-card::before, .price-card.lifetime::after { content: ""; border-radius: inherit; pointer-events: none; position: absolute; inset: -1px; padding: 1px; -webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0); -webkit-mask-composite: xor; mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0); mask-composite: exclude; z-index: 0; }
.price-card::before { background: linear-gradient(#4b4b4b 0%, #303030 40%, #2226 75%, #0000 100%); }
.price-card .button.secondary { -webkit-backdrop-filter: none; backdrop-filter: none; background: #141414; border-color: #2e2e2e; color: #f2f2f2; }
.price-card .button.secondary:hover { background: #fff; border-color: #fff; color: #000; }
.price-card.lifetime { background: radial-gradient(130% 80% at 50% 0, #ffffff0b, #030303 70%); border-color: transparent; box-shadow: inset 0 1px #ffffff16, inset 0 -65px 110px -75px #ffffff26; }
.price-card.lifetime::after { background: conic-gradient(from var(--light-angle), transparent 0 4%, #ffffff16 7%, #fff 12%, #fff4 15%, transparent 20% 54%, #ffffff16 57%, #fff 62%, #fff4 65%, transparent 70%); filter: drop-shadow(0 0 5px #ffffff80); padding: 1.5px; animation: 9s linear infinite card-light; }
@keyframes card-light { to { --light-angle: 360deg; } }
@media (prefers-reduced-motion: reduce) { .price-card.lifetime::after { animation: none; } }
.lifetime-top-line { position: absolute; top: 0; left: 18%; right: 18%; height: 1px; background: linear-gradient(90deg, #0000, #fff9, #0000); box-shadow: 0 0 15px #ffffff2b; }
.plan-heading { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; }
.plan-heading h3 { margin: 0; font-family: var(--heading); font-size: 1.45rem; font-weight: 500; }
.lifetime-label { padding: 4px 10px; border-radius: 999px; background: var(--accent); color: var(--accent-ink); font-size: .72rem; font-weight: 600; }
.plan-intro { margin: 13px 0 0; min-height: 45px; color: #aaa; font-size: .9375rem; line-height: 1.5; }
.price { font-family: var(--heading); font-size: clamp(49px, 4.3vw, 72px); font-weight: 500; line-height: 1.15; letter-spacing: -.055em; margin-top: 24px; }
.plan-period { margin: 6px 0 22px; color: #8e8e8e; font-size: .875rem; }
.price-card ul { list-style: none; margin: 24px 0 0; padding: 20px 0 0; border-top: 1px solid #1f1f1f; display: flex; flex-direction: column; gap: 12px; }
.price-card li > div { display: flex; align-items: flex-start; gap: 10px; font-size: .89rem; color: #cfcfcf; line-height: 1.45; }
.chk { display: inline-flex; align-items: center; color: #7f7f7f; flex-shrink: 0; margin-top: 2px; }
.chk svg { width: 14px; height: 14px; }

/* Highlight Cards */
.how-section { padding-top: 52px; padding-bottom: 88px; }
.process-list { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); align-items: stretch; gap: 16px; margin-top: 53px; }
.highlight-card-group { min-width: 0; height: 100%; transition: transform .5s var(--ease-out); }
.highlight-card-group:hover { transform: translateY(-7px) rotate(-.35deg); }
.highlight-card { position: relative; isolation: isolate; height: 100%; min-height: 480px; border-radius: 22px; background: linear-gradient(145deg, #020202 0%, #0b0b0b 48%, #030303 100%); border: 1px solid #ffffff17; overflow: hidden; box-shadow: 0 24px 70px #00000080; transition: border-color .45s, box-shadow .45s; }
.highlight-card-group:hover .highlight-card { border-color: #ffffff38; box-shadow: 0 30px 90px #000000a6, 0 0 38px #ffffff09; }
.highlight-card-atmosphere { position: absolute; inset: 0; z-index: -1; pointer-events: none; overflow: hidden; }
.highlight-card-wash { position: absolute; inset: 0; opacity: .45; background: linear-gradient(35deg, rgba(255,255,255,.015), rgba(255,255,255,.07)); transition: opacity .45s; }
.highlight-card-group:hover .highlight-card-wash { opacity: .75; }
.highlight-card-orb { position: absolute; border-radius: 999px; filter: blur(38px); opacity: .22; background: rgba(255,255,255,.08); transition: transform .7s, opacity .7s; }
.highlight-card-orb-primary { width: 190px; height: 190px; bottom: -75px; left: -90px; }
.highlight-card-orb-secondary { width: 96px; height: 96px; top: 86px; right: -42px; opacity: .15; }
.highlight-card-group:hover .highlight-card-orb-primary { opacity: .4; transform: scale(1.18) translate(12px, -8px); }
.highlight-card-content { position: relative; z-index: 1; padding: 39px 25px 30px; display: flex; flex-direction: column; align-items: center; text-align: center; min-height: 100%; }
.highlight-card-icon { position: relative; width: 84px; height: 84px; margin-bottom: 29px; display: grid; place-items: center; }
.highlight-card-icon-ring { position: absolute; inset: 2px; border-radius: 999px; border: 1px solid #ffffff2b; opacity: .55; transition: transform .5s, opacity .5s; }
.highlight-card-icon-ring-delayed { inset: -5px; border-color: #ffffff14; }
.highlight-card-group:hover .highlight-card-icon-ring { opacity: .9; transform: scale(1.06); }
.highlight-card-icon-core { position: relative; z-index: 1; width: 68px; height: 68px; border-radius: 999px; display: grid; place-items: center; color: #eee; background: linear-gradient(145deg, #191919eb, #020202c7); border: 1px solid #ffffff29; box-shadow: 0 16px 35px #0000008c, inset 0 1px #ffffff0d; transition: transform .6s cubic-bezier(.2,.8,.2,1), box-shadow .5s; }
.highlight-card-group:hover .highlight-card-icon-core { transform: rotate(10deg) scale(1.08); box-shadow: 0 18px 42px #0000009e, 0 0 24px #ffffff14; }
.highlight-card h3 { margin: 0 0 12px; font-family: var(--heading); font-size: 1.32rem; font-weight: 500; }
.highlight-card p { margin: 0 0 22px; color: #999; font-size: .9rem; line-height: 1.6; }
.highlight-card ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; align-items: center; gap: 10px; font-size: .84rem; color: #cfcfcf; }
.highlight-card ul li { display: inline-flex; align-items: center; gap: 7px; }
.highlight-card ul li svg { color: #aaa; flex-shrink: 0; }
.highlight-card-divider { margin-top: auto; width: 34%; height: 1px; opacity: .62; background: linear-gradient(90deg, #0000, #e5e5e5, #0000); transition: width .45s, opacity .45s; }
.highlight-card-group:hover .highlight-card-divider { opacity: .9; width: 52%; }
.highlight-card-dots { display: flex; gap: 7px; margin-top: 18px; opacity: .48; transition: opacity .35s; }
.highlight-card-dots span { width: 5px; height: 5px; border-radius: 999px; background: #fff; }
.highlight-card-group:hover .highlight-card-dots { opacity: .9; }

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

/* Closing CTA Mosaic — Open Atmospheric Spotlight */
.closing-cta.closing-cta--mosaic { position: relative; isolation: isolate; margin: 15px var(--gutter) 0; min-height: clamp(400px, 42vw, 660px); border-radius: 24px; overflow: hidden; display: grid; grid-template-columns: minmax(0, 1fr); place-items: center; background: #080808; border: 1px solid #1e1e1e; }
.closing-mosaic { position: absolute; inset: -16px; z-index: 0; display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; opacity: .24; transform: scale(1.04); filter: saturate(.65); }
.closing-mosaic img { width: 100%; height: 100%; object-fit: cover; border-radius: 10px; }
.closing-overlay { position: absolute; inset: 0; z-index: 1; background: radial-gradient(circle at 50% 50%, #0d0d0dcf, #080808f2 72%); pointer-events: none; }
.closing-copy { position: relative; z-index: 2; width: min(100%, 760px); padding: 72px clamp(20px, 5vw, 56px); text-align: center; background: none; border: 0; -webkit-backdrop-filter: none; backdrop-filter: none; }
.closing-copy h2 { margin: 0 0 18px; font-family: var(--heading); letter-spacing: -.05em; font-size: clamp(2.125rem, 5vw, 4.5rem); font-weight: 400; line-height: 1.08; }
.closing-copy p { margin: 0 auto 28px; max-width: 510px; color: #e0e0e0; font-size: 1rem; line-height: 1.7; }
.closing-actions { display: flex; flex-wrap: wrap; justify-content: center; align-items: center; gap: 14px; }

/* Wordmark Spotlight — Dual Base + Glowing Outline */
.wordmark-stage { position: relative; isolation: isolate; margin: 50px var(--gutter) 0; height: clamp(72px, 14vw, 220px); display: grid; place-items: center; overflow: hidden; user-select: none; }
.wordmark-text { grid-area: 1 / 1; font-family: var(--heading); font-size: clamp(4.2rem, 17vw, 17rem); font-weight: 600; letter-spacing: .08em; line-height: .85; white-space: nowrap; }
.wordmark-base { background: linear-gradient(#1a1a1a, #030303); -webkit-background-clip: text; background-clip: text; color: transparent; }
.wordmark-shine { color: #2b2b2b; opacity: 0; pointer-events: none; -webkit-mask-image: radial-gradient(ellipse 160px 115px at var(--mx, -200px) var(--my, 50%), #000 0%, #000b 28%, transparent 85%); mask-image: radial-gradient(ellipse 160px 115px at var(--mx, -200px) var(--my, 50%), #000 0%, #000b 28%, transparent 85%); transition: opacity .25s ease; }
.wordmark-outline { color: transparent; -webkit-text-stroke: 1.5px #fff; opacity: 0; pointer-events: none; filter: drop-shadow(0 0 6px #fff) drop-shadow(0 0 15px #fff8); -webkit-mask-image: radial-gradient(ellipse 130px 100px at var(--mx, -200px) var(--my, 50%), #000 0%, #000b 22%, transparent 85%); mask-image: radial-gradient(ellipse 130px 100px at var(--mx, -200px) var(--my, 50%), #000 0%, #000b 22%, transparent 85%); transition: opacity .25s ease; }
.wordmark-stage:hover .wordmark-shine, .wordmark-stage:hover .wordmark-outline { opacity: 1; }

/* Footer */
.site-footer { padding: 95px max(35px, 50vw - 720px) 35px; position: relative; }
.footer-main { display: grid; grid-template-columns: 280px 1fr; gap: 65px; margin-bottom: 42px; }
.footer-intro p { margin: 25px 0 0; color: #999; font-size: .9375rem; line-height: 1.8; }
.social-links { display: flex; align-items: center; gap: 13px; margin-top: 25px; }
.social-links a { display: grid; place-items: center; width: 32px; height: 32px; border-radius: 50%; background: linear-gradient(#ffffff0a, #ffffff03); border: 0; box-shadow: inset 0 0 0 1px #ffffff09; color: #999; transition: background .16s, color .16s, box-shadow .16s, transform .16s; }
.social-links a:hover { background: linear-gradient(#ffffff18, #ffffff08); box-shadow: inset 0 0 0 1px #ffffff24; color: #fff; transform: translateY(-1px); }
.footer-link-columns { display: grid; grid-template-columns: .9fr 1.9fr 1fr; gap: 35px; }
.footer-link-columns h3 { margin: 0 0 24px; font-size: .9375rem; font-family: var(--body); letter-spacing: 0; font-weight: 500; color: #f2f2f2; }
.footer-link-columns ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 17px; }
.footer-category-list { display: grid !important; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 13px 16px !important; }
.footer-link-columns a { font-size: .875rem; color: #8e8e8e; transition: color .14s; }
.footer-link-columns a:hover { color: #f2f2f2; }
.footer-bottom { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 16px; padding-top: 24px; border-top: 1px solid #1a1a1a; font-size: .875rem; color: #707070; }

/* Announcement Marquee — Plum-to-Black Gradient Promo Banner */
.announcement-bar { position: relative; z-index: 50; width: 100%; height: var(--promo-banner-height); display: flex; align-items: center; overflow: hidden; background: linear-gradient(140.373deg, #6a4371 -15.799%, #000 85.787%, #1f1421 104%); color: #ffffffb8; font-family: var(--heading); font-variation-settings: "opsz" 14, "wdth" 100; font-size: 13px; font-weight: 400; line-height: 1; }
.promo-banner-viewport { width: 100%; display: block; overflow: hidden; }
.announcement-track, .promo-banner-track { --promo-repeats: 4; display: flex; width: max-content; animation: promo-banner-scroll 54s linear infinite; }
.promo-banner-group { flex: none; display: flex; align-items: center; gap: 20px; width: max-content; padding-right: 20px; white-space: nowrap; }
.promo-banner-message { flex: none; }
.promo-sep { flex: none; opacity: .55; color: #e2b8f0; }
.announcement-track code { font-family: ui-monospace, monospace; background: #ffffff14; color: #f2f2f2; padding: 2px 6px; border-radius: 5px; font-size: 11.5px; }
.announcement-close { position: absolute; right: 0; top: 0; bottom: 0; width: 44px; padding-left: 14px; border-radius: 0; background: linear-gradient(90deg, rgba(16,10,18,0), #0c080d 45%); color: #d8c8dc; font-size: 1.05rem; line-height: 1; display: grid; place-items: center; }
.announcement-close:hover { color: #fff; background: linear-gradient(90deg, rgba(28,18,30,0), #1d1420 45%); }
@keyframes promo-banner-scroll { to { transform: translateX(calc(-100% / var(--promo-repeats))); } }
@media (prefers-reduced-motion: reduce) { .announcement-track, .promo-banner-track { animation: none; } }

/* Language Pill & Pending State */
.language-pill { display: inline-grid; place-items: center; height: 40px; min-width: 42px; padding: 0 11px; border-radius: 999px; background: #0d0d0d; border: 1px solid #282828; font-size: .78rem; font-weight: 600; color: #cfcfcf; }
.language-pill:hover { border-color: #555; color: #fff; }
.catalog-grid.catalog-pending { opacity: .52; transition: opacity .18s ease; }

/* Rocks Hero & Glass Header */
.hero.rocks-hero { background: #050608; cursor: grab; }
.hero.rocks-hero.rocks-dragging { cursor: grabbing; }
.rocks-stage { position: absolute; inset: 0; z-index: 0; pointer-events: none; overflow: hidden; }
.rocks-stage canvas { width: 100%; height: 100%; display: block; }
.rocks-exit { position: absolute; right: var(--gutter); bottom: 18px; z-index: 3; padding: 6px 11px; border-radius: 999px; background: rgba(10,10,10,.72); border: 1px solid rgba(255,255,255,.16); font-size: .72rem; color: #d4d4d4; opacity: .55; transition: opacity .18s, background .18s, color .18s; pointer-events: auto; }
.rocks-exit:hover { opacity: 1; background: #222; color: #fff; }
.site-header.rocks-glass-header .nav-pill, .site-header.rocks-glass-header .search-pill { background: rgba(20,20,24,.45); -webkit-backdrop-filter: blur(16px) saturate(1.4); backdrop-filter: blur(16px) saturate(1.4); border-color: rgba(255,255,255,.18); }

/* Closing CTA Motion Toggle */
.closing-video-toggle { position: absolute; right: 16px; bottom: 16px; z-index: 3; width: 44px; height: 44px; border-radius: 50%; background: #0009; border: 1px solid #fff3; color: #fff; display: grid; place-items: center; transition: background .16s; }
.closing-video-toggle:hover { background: #000d; }
.closing-mosaic { animation: vx-drift 26s ease-in-out infinite alternate; }
.closing-mosaic.is-paused { animation-play-state: paused; }
@keyframes vx-drift { from { transform: scale(1.04) translateY(0); } to { transform: scale(1.08) translateY(-12px); } }
@media (prefers-reduced-motion: reduce) { .closing-mosaic { animation: none; } }

/* Detail Action Row & Favorite Feedback */
.detail-action-row { display: grid; grid-template-columns: 1fr auto; gap: 8px; }
.favorite-feedback { margin: -8px 0 0; font-size: .8rem; color: var(--accent); min-height: 1.1em; }
.footer-legal { display: flex; flex-wrap: wrap; align-items: center; gap: 24px; font-size: .875rem; }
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

/* Responsive */
@media (max-width: 1279px) {
  .catalog-grid { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .process-list { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .detail-layout { grid-template-columns: 1fr; }
  .detail-visual, .detail-info { position: static; }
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
  .access-actions .select-popover { left: 0; right: auto; }
  .pricing-grid { grid-template-columns: 1fr; }
  .faq-section { grid-template-columns: 1fr; gap: 28px; }
  .footer-main { grid-template-columns: 1fr; }
}
@media (max-width: 749px) {
  :root { --gutter: 18px; --promo-banner-height: 34px; }
  .announcement-bar { font-size: 12px; }
  .site-header { --header-height: 70px; display: flex; justify-content: space-between; gap: 10px; height: 70px; padding-block: 0; }
  .header-actions { gap: 7px; }
  .language-pill { display: none; }
  .mobile-search-trigger, .hamburger-trigger { width: 38px; height: 38px; flex-shrink: 0; }
  .header-liked { width: 38px; height: 38px; min-width: 38px; padding: 0; gap: 0; flex-shrink: 0; }
  .header-liked span { display: none; }
  .header-liked svg { width: 16px; height: 16px; flex-shrink: 0; }
  .mobile-navigation { position: fixed; top: calc(70px + var(--promo-banner-height) + 6px); left: 18px; right: 18px; min-width: 0; max-height: calc(100svh - 118px); overflow-y: auto; padding: 10px; border-radius: 18px; background: #111; border: 1px solid #ffffff1a; box-shadow: 0 18px 45px #000b; }
  .mobile-navigation a { padding: 13px 15px; border-radius: 11px; font-size: 1rem; color: #ddd; }
  .mobile-navigation a:hover { background: #ffffff0d; color: #fff; }

  /* Hero: compact 2-line headline, side-by-side CTAs, scaled 3D cubes */
  .hero { min-height: 620px; padding: 136px 20px 72px; }
  .hero-tools { margin-bottom: 20px; }
  .hero-tools .tool-icon { flex: 0 0 36px; width: 36px; height: 36px; }
  .hero h1 { font-size: clamp(36px, 9.4vw, 56px); line-height: 1.07; margin: 0 auto 18px; }
  .hero p { max-width: 340px; font-size: 1rem; line-height: 1.55; }
  .hero-actions { gap: 10px; margin-top: 26px; flex-wrap: nowrap; }
  .hero-actions .button { min-height: 46px; padding: 11px 18px; font-size: .875rem; }
  .css-cube { scale: .6; }
  .rocks-exit { bottom: 14px; right: 14px; font-size: .74rem; padding: 6px 11px; }

  /* Toolbar: crisp 2-column grid matching phone ergonomics */
  .library-hero { padding: 36px var(--gutter) 16px; }
  .library-hero h1 { font-size: clamp(1.75rem, 7.6vw, 2.3rem); }
  .library-hero p { font-size: .92rem; }
  .library-section { padding: 22px var(--gutter) 44px; }
  .library-search { padding: 10px 14px; margin-bottom: 16px; }
  .catalog-toolbar { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 10px; margin-bottom: 20px; }
  .toolbar-center, .access-actions { display: contents; }
  .type-pills { grid-area: 1 / 1 / auto / -1; justify-self: start; width: fit-content; max-width: 100%; padding: 3px; gap: 2px; }
  .type-pills button { padding: 8px 10px; gap: 5px; font-size: .8125rem; }
  .category-zone { display: none; }
  .catalog-toolbar [data-combobox="sort"] { grid-area: 2 / 1; min-width: 0; }
  .catalog-toolbar [data-combobox="access"] { grid-area: 2 / 2; min-width: 0; }
  .catalog-toolbar [data-combobox="category"] { grid-area: 3 / 1; min-width: 0; display: block; }
  .catalog-toolbar .clear-filters { grid-area: 3 / 2; justify-self: end; align-self: center; padding: 8px 4px; font-size: .84rem; }
  .catalog-toolbar .select-trigger { width: 100%; max-width: 100%; height: 39px; padding: 0 11px; font-size: .83rem; }
  .catalog-toolbar .select-trigger [data-combo-label] { overflow: hidden; text-overflow: ellipsis; flex: 1; text-align: left; }
  .select-popover { min-width: 190px; max-width: calc(100vw - 36px); border-radius: 16px; }
  .catalog-toolbar [data-combobox="sort"] .select-popover,
  .catalog-toolbar [data-combobox="category"] .select-popover { left: 0; right: auto; }
  .catalog-toolbar [data-combobox="access"] .select-popover,
  .access-actions .select-popover { left: auto; right: 0; }

  /* 2-column compact card grid matching desktop hierarchy */
  .catalog-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 18px 11px; }
  .thumbnail { border-radius: 9px; }
  .card-new-badge { top: 6px; left: 6px; padding: 3px 7px; font-size: 10.5px; }
  .card-likes { top: 6px; right: 6px; padding: 4px 7px; font-size: 11px; gap: 4px; }
  .card-likes svg { width: 12px; height: 12px; }
  .thumbnail-hover { display: none; }
  .card-info { flex-direction: column; align-items: flex-start; gap: 4px; padding: 8px 1px 0; }
  .card-meta { flex-direction: column; gap: 1px; width: 100%; }
  .card-info h3 { font-size: .86rem; width: 100%; }
  .card-category { font-size: .72rem; }
  .access-badge, .access-badge.free { font-size: 11px; padding: 1px 6px; }
  .catalog-more, .catalog-load-more { margin-top: 28px; }

  /* Sections: tight balanced rhythm */
  .section-heading { margin-bottom: 24px; }
  .section-heading h2 { font-size: clamp(1.75rem, 7.2vw, 2.2rem); }
  .section-heading p { font-size: .92rem; }
  .pricing-section { padding-top: 52px; padding-bottom: 52px; }
  .pricing-grid { margin-top: 28px; gap: 14px; }
  .price-card { padding: 26px 20px 22px; border-radius: 18px; }
  .price { font-size: 46px; margin-top: 16px; }
  .plan-intro { min-height: 0; font-size: .88rem; }
  .how-section { padding-top: 40px; padding-bottom: 52px; }
  .process-list { grid-template-columns: 1fr; margin-top: 28px; gap: 14px; }
  .highlight-card { min-height: auto; border-radius: 18px; }
  .highlight-card-content { padding: 28px 20px 24px; }
  .highlight-card-icon { width: 72px; height: 72px; margin-bottom: 20px; }
  .highlight-card-icon-core { width: 58px; height: 58px; }
  .highlight-card-divider { margin-top: 24px; }
  .faq-section { padding-top: 50px; padding-bottom: 52px; gap: 18px; }
  .faq-list details { padding: 16px 0; }
  .faq-list summary { font-size: .98rem; gap: 16px; }
  .closing-cta.closing-cta--mosaic { min-height: 360px; border-radius: 20px; }
  .closing-mosaic { grid-template-columns: repeat(2, 1fr); }
  .closing-copy { padding: 48px 20px; }
  .closing-copy h2 { font-size: clamp(1.9rem, 7.8vw, 2.6rem); }
  .closing-copy p { font-size: .92rem; margin-bottom: 22px; }
  .closing-actions { gap: 10px; }
  .closing-actions .button { padding: 11px 18px; font-size: .875rem; }
  .closing-video-toggle { width: 38px; height: 38px; right: 12px; bottom: 12px; }
  .wordmark-stage { margin-top: 34px; }

  /* Footer: clean Library + Useful links row, full-width 2-col Explore */
  .site-footer { padding: 52px var(--gutter) 28px; }
  .footer-main { gap: 36px; margin-bottom: 32px; }
  .footer-intro p { margin-top: 16px; font-size: .88rem; }
  .social-links { margin-top: 18px; }
  .footer-link-columns { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 28px 20px; }
  .footer-explore { grid-column: 1 / -1; grid-row: 2; }
  .footer-link-columns > div:last-child { grid-column: 2; grid-row: 1; }
  .footer-link-columns h3 { margin-bottom: 14px; }
  .footer-link-columns ul { gap: 11px; }
  .footer-category-list { gap: 11px 14px !important; }
  .footer-bottom { flex-direction: column; align-items: flex-start; gap: 12px; font-size: .82rem; }
  .footer-legal { gap: 12px 18px; font-size: .82rem; }

  /* Detail, Contact & Pricing mobile polish */
  .detail-main { padding: 18px var(--gutter) 52px; }
  .breadcrumb { margin-bottom: 14px; font-size: .8rem; }
  .detail-layout { gap: 22px; }
  .detail-info h1 { font-size: clamp(28px, 7.6vw, 40px); }
  .detail-swatches { gap: 6px; }
  .detail-tools { flex-wrap: wrap; gap: 10px; }
  .prompt-panel-head { padding: 14px 16px; gap: 8px 10px; }
  .prompt-pre { padding: 14px; font-size: .78rem; max-height: 460px; }
  .single-offer { padding: 20px; margin: 0 var(--gutter); }
  .contact-layout { padding-top: 32px; gap: 28px; }
  .contact-copy h1 { font-size: clamp(2rem, 9vw, 2.8rem); }
  .contact-form { padding: 20px; border-radius: 18px; }
  .compare-table th, .compare-table td { padding: 11px 12px; font-size: .84rem; }
  .wordmark-text { font-size: clamp(3.3rem, 16vw, 17rem); }
}
@media (max-width: 350px) {
  .hero-actions { flex-direction: column; width: 100%; }
  .hero-actions .button { width: 100%; }
  .catalog-grid { grid-template-columns: 1fr; }
}

/* Studio Suite: Restyle, 3D Mesh Studio, Motion Backgrounds, MCP Hub & Quick View */
.collection-tabs { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 4px; padding: 4px; margin-bottom: 18px; border-radius: 999px; background: #0a0a0a; border: 1px solid #262626; }
.collection-tab { padding: 7px 14px; border-radius: 999px; font-size: .82rem; font-weight: 500; color: #9a9a9a; transition: background .16s, color .16s; white-space: nowrap; }
.collection-tab:hover { color: #fff; background: #181818; }
.collection-tab.is-active { color: #f2f2f2; background: #222; box-shadow: inset 0 0 0 1px #363636; }
.studio-hero { padding-bottom: 18px; }
.studio-tabs { display: inline-flex; flex-wrap: wrap; gap: 4px; padding: 4px; margin-bottom: 20px; border-radius: 999px; background: #0a0a0a; border: 1px solid #282828; }
.studio-tab { padding: 8px 15px; border-radius: 999px; font-size: .85rem; font-weight: 500; color: #aaa; transition: background .16s, color .16s; }
.studio-tab:hover { color: #fff; background: #181818; }
.studio-tab.is-active { color: #f2f2f2; background: #242424; box-shadow: inset 0 0 0 1px #383838; }
.studio-section { padding-top: 18px; padding-bottom: 48px; }
.studio-grid-2 { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 22px; align-items: start; }
.studio-panel { padding: 24px; border-radius: 20px; background: linear-gradient(180deg, #0c0c0c, #070707); border: 1px solid #222; display: flex; flex-direction: column; gap: 15px; min-width: 0; }
.studio-panel h2 { margin: 0; font-family: var(--heading); font-size: 1.25rem; font-weight: 500; }
.panel-top-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.studio-field { display: flex; flex-direction: column; gap: 7px; font-size: .84rem; color: #cfcfcf; }
.studio-field label { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
.studio-field input[type="text"], .studio-field textarea { width: 100%; padding: 11px 13px; border-radius: 12px; background: #121212; border: 1px solid #2b2b2b; color: #f2f2f2; outline: 0; resize: vertical; }
.studio-field input[type="text"]:focus, .studio-field textarea:focus { border-color: #666; }
.studio-row-2 { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
.studio-row-3 { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px; }
.color-pair { display: flex; align-items: center; gap: 6px; background: #121212; border: 1px solid #2b2b2b; border-radius: 12px; padding: 4px 8px 4px 4px; }
.color-pair input[type="color"] { width: 28px; height: 28px; border: 0; padding: 0; background: none; cursor: pointer; border-radius: 8px; flex-shrink: 0; }
.color-pair input[type="text"] { padding: 4px 2px; border: 0; background: none; font-family: ui-monospace, monospace; font-size: .78rem; min-width: 0; }
.studio-presets { display: flex; flex-wrap: wrap; gap: 7px; }
.chip-btn { display: inline-flex; align-items: center; justify-content: center; padding: 7px 12px; border-radius: 999px; background: #141414; border: 1px solid #2b2b2b; color: #cfcfcf; font-size: .78rem; font-weight: 500; transition: background .15s, border-color .15s, color .15s; white-space: nowrap; }
.chip-btn:hover { background: #1f1f1f; border-color: #444; color: #fff; }
.chip-btn.is-active { background: #fff; border-color: #fff; color: #111; }
.studio-muted, .studio-note { margin: 0; color: #8e8e8e; font-size: .82rem; line-height: 1.55; }
.studio-actions-row { display: flex; flex-wrap: wrap; gap: 10px; }
.studio-output-panel { margin-top: 22px; }
.studio-code { max-height: 290px; background: #090909; border: 1px solid #1e1e1e; border-radius: 14px; }
.mcp-table-wrap { margin-top: 22px; }
.detail-studio-row { grid-template-columns: 1fr 1fr; }

/* Restyle Live Mock Preview */
.restyle-mock { border-radius: 16px; overflow: hidden; background: var(--m-bg, #080808); border: 1px solid rgba(255,255,255,.12); padding: 18px; display: flex; flex-direction: column; gap: 22px; }
.restyle-mock-nav { display: flex; justify-content: space-between; align-items: center; font-size: .82rem; font-weight: 600; color: #f2f2f2; }
.restyle-mock-pill { padding: 5px 11px; border-radius: 999px; background: var(--m-accent, #9bff59); color: #111; font-size: .72rem; font-weight: 600; }
.restyle-mock-badge { display: inline-flex; padding: 3px 9px; border-radius: 999px; background: rgba(255,255,255,.08); border: 1px solid rgba(255,255,255,.14); color: var(--m-accent, #9bff59); font-size: .7rem; font-weight: 600; }
.restyle-mock-body h3 { margin: 12px 0 8px; font-family: var(--heading); font-size: 1.65rem; font-weight: 500; letter-spacing: -.03em; color: #f5f5f5; }
.restyle-mock-body p { margin: 0 0 18px; font-size: .84rem; color: #aaa; line-height: 1.5; }
.restyle-mock-cards { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px; }
.restyle-mock-cards > div { padding: 12px; border-radius: 12px; background: var(--m-surface, #141414); border: 1px solid rgba(255,255,255,.08); display: flex; flex-direction: column; gap: 4px; }
.restyle-mock-cards b { color: var(--m-accent, #9bff59); font-size: .72rem; }
.restyle-mock-cards span { font-size: .78rem; color: #ddd; }

/* Backgrounds Lab */
.bg-controls-bar { flex-direction: row; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 14px 20px; margin-bottom: 22px; padding: 16px 20px; }
.bg-controls-bar label { display: inline-flex; align-items: center; gap: 10px; font-size: .82rem; color: #cfcfcf; }
.bg-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 18px; }
.bg-card { border-radius: 18px; overflow: hidden; background: #0a0a0a; border: 1px solid #222; }
.bg-swatch-frame { aspect-ratio: 16 / 9; overflow: hidden; position: relative; background: #050505; }
.bg-swatch-preview { width: 100%; height: 100%; background-size: 260% 260% !important; animation: vx-bg-shift 14s ease-in-out infinite alternate; filter: saturate(1.15); }
@keyframes vx-bg-shift { 0% { background-position: 0% 25%; } 100% { background-position: 100% 75%; } }
@media (prefers-reduced-motion: reduce) { .bg-swatch-preview { animation: none; } }
.bg-card-meta { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; padding: 14px 16px; }
.bg-card-meta h3 { margin: 0; font-size: .95rem; font-weight: 500; }
.bg-card-actions { display: flex; gap: 6px; }

/* 3D Mesh Studio */
.studio-3d-layout { display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 20px; align-items: start; }
.studio-viewport-card { position: relative; border-radius: 22px; overflow: hidden; background: #060608; border: 1px solid #242424; }
#td-canvas { width: 100%; height: auto; display: block; cursor: grab; touch-action: none; aspect-ratio: 900 / 580; }
#td-canvas:active { cursor: grabbing; }
.viewport-hud-top { position: absolute; top: 14px; left: 14px; right: 14px; display: flex; flex-wrap: wrap; justify-content: space-between; gap: 8px; pointer-events: none; z-index: 2; }
.viewport-modes { display: inline-flex; gap: 5px; pointer-events: auto; }
.viewport-hud-bottom { position: absolute; left: 14px; bottom: 12px; padding: 5px 11px; border-radius: 999px; background: rgba(10,10,10,.78); border: 1px solid rgba(255,255,255,.12); font-size: .74rem; color: #bbb; font-variant-numeric: tabular-nums; pointer-events: none; }
.td-sidebar { gap: 13px; }
.td-divider { height: 1px; background: #1e1e1e; margin: 2px 0; }
.td-export-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
.td-export-grid > button:last-child { grid-column: 1 / -1; }
.file-input { font-size: .8rem; color: #bbb; background: #121212; border: 1px dashed #333; border-radius: 12px; padding: 10px; width: 100%; }
.inline-check { display: inline-flex; align-items: center; gap: 8px; font-size: .82rem; color: #ccc; }

/* Card Quick View & Modal + Copy History */
.card-quick-view { position: absolute; left: 12px; bottom: 52px; z-index: 6; padding: 5px 10px; border-radius: 999px; background: #0a0a0ad9; border: 1px solid #ffffff20; -webkit-backdrop-filter: blur(10px); backdrop-filter: blur(10px); color: #eee; font-size: 11px; font-weight: 500; opacity: 0; transition: opacity .18s, background .15s; }
.design-card:hover .card-quick-view, .design-card:focus-within .card-quick-view, .card-quick-view:focus-visible { opacity: 1; }
.card-quick-view:hover { background: #fff; color: #111; }
dialog.quick-preview-dialog { width: min(680px, calc(100vw - 28px)); max-height: calc(100svh - 40px); overflow-y: auto; padding: 22px; }
.quick-preview-dialog .close-dialog { position: absolute; top: 14px; right: 14px; z-index: 3; }
.qv-media { border-radius: 12px; overflow: hidden; margin-bottom: 14px; background: #111; aspect-ratio: 16 / 9; }
.qv-media img { width: 100%; height: 100%; object-fit: cover; display: block; }
.qv-media:has(img[hidden]) { display: none; }
.quick-preview-dialog h2 { margin: 0 0 6px; padding-right: 40px; font-family: var(--heading); font-size: 1.55rem; font-weight: 500; }
.qv-meta { margin: 0 0 10px; color: var(--accent); font-size: .8rem; font-weight: 500; }
.qv-desc { margin: 0 0 14px; color: #b5b5b5; font-size: .9rem; line-height: 1.55; }
.qv-prompt { max-height: 220px; border: 1px solid #222; border-radius: 12px; background: #090909; margin-bottom: 14px; padding: 14px; font-size: .78rem; }
.qv-actions { display: flex; flex-wrap: wrap; gap: 8px; }

.history-grid { display: flex; flex-wrap: wrap; gap: 10px; }
.history-chip { display: inline-flex; flex-direction: column; gap: 2px; padding: 10px 14px; border-radius: 14px; background: #0d0d0d; border: 1px solid #242424; min-width: 150px; transition: border-color .15s, background .15s; }
.history-chip:hover { border-color: #444; background: #141414; }
.history-chip b { font-size: .88rem; color: #f2f2f2; font-weight: 500; }
.history-chip small { font-size: .74rem; color: #8e8e8e; }

@media (max-width: 999px) {
  .studio-grid-2, .studio-3d-layout { grid-template-columns: 1fr; }
}
@media (max-width: 749px) {
  .bg-grid, .studio-row-3 { grid-template-columns: 1fr; }
  .studio-panel { padding: 18px; border-radius: 16px; }
  .studio-tabs { border-radius: 18px; width: 100%; justify-content: center; }
  .card-quick-view { display: none; }
  .restyle-mock-cards { grid-template-columns: 1fr; }
}

/* Creative Tools Lab (/tools) */
.tools-cat-nav { display: flex; flex-wrap: wrap; gap: 7px; margin-bottom: 14px; }
.tool-pill { padding: 8px 13px; border-radius: 999px; background: #0c0c0e; border: 1px solid #26262a; color: #b5b5b8; font-size: .82rem; font-weight: 500; white-space: nowrap; transition: background .16s, color .16s, border-color .16s; }
.tool-pill:hover { background: #18181c; color: #fff; border-color: #3a3a40; }
.tool-pill.is-active { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); font-weight: 600; }
.tools-status { min-height: 1.25em; margin: 0 0 12px; text-align: left; }

.tool-workbench { display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 20px; align-items: start; }
.tool-stage { position: relative; min-height: 460px; border-radius: 22px; overflow: hidden; background: #060608; border: 1px solid #242428; display: flex; align-items: center; justify-content: center; padding: 18px; }
.tool-stage canvas { width: 100%; height: auto; display: block; border-radius: 14px; }
.shader-stage, .globe-stage, .particle-stage, .cursor-stage { padding: 0; }
.stage-badge { position: absolute; top: 14px; left: 14px; padding: 5px 11px; border-radius: 999px; background: rgba(10,10,12,.78); border: 1px solid rgba(255,255,255,.14); font-size: .74rem; color: #d8d8dc; pointer-events: none; z-index: 3; }

.tool-controls { gap: 12px; }
.tool-controls .button.secondary { background: #18181d; border-color: #32323b; color: #f2f2f2; -webkit-backdrop-filter: none; backdrop-filter: none; }
.tool-controls .button.secondary:hover { background: #fff; border-color: #fff; color: #111; }
.holo-row-badge { grid-template-columns: 1.4fr .8fr; }
.tool-controls h2 { margin: 0; font-family: var(--heading); font-size: 1.28rem; font-weight: 500; }
.tool-controls .studio-muted { margin: 0; font-size: .82rem; line-height: 1.45; }
.tool-check-row { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
.tool-export-stack { display: flex; flex-direction: column; gap: 8px; padding-top: 6px; border-top: 1px solid #1e1e22; }
.tool-btn-row { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }

/* Grain Stage */
.grain-stage { background: radial-gradient(circle at 30% 25%, #1d2e18, #08080a 70%); }
.grain-backdrop { text-align: center; pointer-events: none; z-index: 1; }
.grain-backdrop span { display: block; font-family: var(--heading); font-size: clamp(2.6rem, 6vw, 5.2rem); font-weight: 600; letter-spacing: .12em; color: #f2f2f2; }
.grain-backdrop small { color: #b7c7ad; font-size: .9rem; }
#grain-canvas { position: absolute; inset: 0; width: 100%; height: 100%; border-radius: 0; z-index: 2; pointer-events: none; }

/* Holo Card (10 Foil Finishes) */
.holo-stage { min-height: 520px; background: radial-gradient(circle at 50% 45%, #17171c, #060608 70%); }
.holo-card { --gx: 50%; --gy: 50%; --foil-op: 0.8; position: relative; width: min(330px, 86vw); aspect-ratio: 0.72; border-radius: 22px; overflow: hidden; border: 1px solid rgba(255,255,255,.22); box-shadow: 0 28px 80px rgba(0,0,0,.68); transition: transform .16s ease-out; transform-style: preserve-3d; background: #0d0d10; user-select: none; }
.holo-card-bg { position: absolute; inset: 0; background: linear-gradient(145deg, #1b1b20, #070709 65%); }
.holo-foil-layer { position: absolute; inset: 0; opacity: var(--foil-op); mix-blend-mode: color-dodge; background-size: 240% 240%; background-position: var(--gx) var(--gy); transition: opacity .15s; }
.holo-glare-layer { position: absolute; inset: 0; pointer-events: none; background: radial-gradient(circle at var(--gx) var(--gy), rgba(255,255,255,.42), transparent 52%); mix-blend-mode: overlay; }
.holo-card[data-foil="prismatic"] .holo-foil-layer { background-image: linear-gradient(125deg, #ff5db1, #facc15, #9bff59, #38bdf8, #c084fc, #ff5db1); }
.holo-card[data-foil="chrome"] .holo-foil-layer { background-image: linear-gradient(130deg, #18181b, #e4e4e7, #27272a, #a1a1aa, #09090b); }
.holo-card[data-foil="emerald"] .holo-foil-layer { background-image: linear-gradient(125deg, #064e3b, #9bff59, #10b981, #2dd4bf, #064e3b); }
.holo-card[data-foil="gold"] .holo-foil-layer { background-image: linear-gradient(130deg, #451a03, #f59e0b, #fef08a, #b45309, #451a03); }
.holo-card[data-foil="aurora"] .holo-foil-layer { background-image: linear-gradient(125deg, #38bdf8, #a78bfa, #34d399, #818cf8); }
.holo-card[data-foil="rose"] .holo-foil-layer { background-image: linear-gradient(125deg, #4c0519, #fb7185, #fecdd3, #e11d48); }
.holo-card[data-foil="arctic"] .holo-foil-layer { background-image: linear-gradient(135deg, #e0f2fe, #94a3b8, #ffffff, #38bdf8); }
.holo-card[data-foil="plasma"] .holo-foil-layer { background-image: linear-gradient(125deg, #3b0764, #c084fc, #f472b6, #6366f1); }
.holo-card[data-foil="copper"] .holo-foil-layer { background-image: linear-gradient(125deg, #431407, #fb923c, #fdba74, #9a3412); }
.holo-card[data-foil="monolith"] .holo-foil-layer { background-image: linear-gradient(135deg, #27272a, #71717a, #f4f4f5, #18181b); }
.holo-card-content { position: relative; z-index: 3; height: 100%; padding: 22px; display: flex; flex-direction: column; justify-content: space-between; text-shadow: 0 2px 12px rgba(0,0,0,.65); }
.holo-card-top { display: flex; justify-content: space-between; align-items: center; font-size: .72rem; font-weight: 600; letter-spacing: .12em; color: #f4f4f5; }
.holo-card-emblem { align-self: center; opacity: .95; filter: drop-shadow(0 8px 22px rgba(255,255,255,.25)); }
.holo-card-bottom small { display: block; font-size: .7rem; letter-spacing: .16em; color: #d4d4d8; margin-bottom: 6px; }
.holo-card-bottom h3 { margin: 0 0 6px; font-family: var(--heading); font-size: 1.75rem; font-weight: 600; letter-spacing: -.03em; color: #fff; }
.holo-card-bottom p { margin: 0; font-size: .82rem; color: #d4d4d8; line-height: 1.45; }

/* ASCII Stage */
.ascii-stage { background: #040504; align-items: center; justify-content: center; overflow: auto; }
.ascii-output { margin: 0; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: clamp(6px, 0.95vw, 11px); line-height: 1.05; white-space: pre; color: var(--accent); text-align: left; }

/* Kinetic Text Animations */
.type-stage { min-height: 360px; background: radial-gradient(circle at 50% 50%, #111610, #060608 75%); padding: 36px; text-align: center; }
.ta-preview { font-family: var(--heading); font-weight: 600; letter-spacing: -.04em; line-height: 1.1; color: #f5f5f5; }
.ta-char { display: inline-block; will-change: transform, opacity, filter; }
.ta-rise .ta-char { animation: ta-rise var(--ta-dur, 650ms) cubic-bezier(.2,.8,.2,1) both; }
.ta-blur .ta-char { animation: ta-blur var(--ta-dur, 650ms) ease-out both; }
.ta-wave .ta-char { animation: ta-wave var(--ta-dur, 650ms) ease-in-out infinite alternate; }
.ta-pop .ta-char { animation: ta-pop var(--ta-dur, 650ms) cubic-bezier(.34,1.56,.64,1) both; }
.ta-track .ta-char { animation: ta-track var(--ta-dur, 650ms) ease-out both; }
.ta-flip .ta-char { animation: ta-flip var(--ta-dur, 650ms) cubic-bezier(.2,.8,.2,1) both; }
.ta-mask .ta-char { animation: ta-mask var(--ta-dur, 650ms) cubic-bezier(.2,.85,.25,1) both; }
@keyframes ta-rise { from { opacity: 0; transform: translateY(34px); } to { opacity: 1; transform: translateY(0); } }
@keyframes ta-blur { from { opacity: 0; filter: blur(14px); transform: scale(1.08); } to { opacity: 1; filter: blur(0); transform: scale(1); } }
@keyframes ta-wave { from { transform: translateY(0); color: #f2f2f2; } to { transform: translateY(-16px); color: var(--accent); } }
@keyframes ta-pop { from { opacity: 0; transform: scale(.25); } to { opacity: 1; transform: scale(1); } }
@keyframes ta-track { from { opacity: 0; margin: 0 .18em; } to { opacity: 1; margin: 0; } }
@keyframes ta-flip { from { opacity: 0; transform: rotateX(90deg) translateY(16px); } to { opacity: 1; transform: rotateX(0) translateY(0); } }
@keyframes ta-mask { from { opacity: 0; clip-path: inset(100% 0 0 0); transform: translateY(12px); } to { opacity: 1; clip-path: inset(0 0 0 0); transform: translateY(0); } }
@media (prefers-reduced-motion: reduce) { .ta-char { animation: none !important; opacity: 1 !important; transform: none !important; filter: none !important; } }

/* Custom Cursors Stage */
.cursor-stage { min-height: 460px; flex-direction: column; gap: 18px; cursor: none; background: radial-gradient(circle at 50% 45%, #111216, #060608 75%); }
.cursor-demo-targets { position: relative; z-index: 2; display: flex; flex-wrap: wrap; justify-content: center; gap: 14px; padding: 16px; }
.cursor-magnet-btn { padding: 14px 24px; border-radius: 999px; background: rgba(255,255,255,.08); border: 1px solid rgba(255,255,255,.18); color: #f2f2f2; font-size: .88rem; font-weight: 500; cursor: none; transition: background .15s, border-color .15s; }
.cursor-magnet-btn:hover { background: rgba(155,255,89,.16); border-color: var(--accent); }
.cursor-hint { position: relative; z-index: 2; margin: 0; font-size: .82rem; color: #8c8c94; pointer-events: none; text-align: center; padding: 0 14px; }
#cursor-canvas { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 3; }

/* Image Compressor Stage */
.comp-stage { flex-direction: column; gap: 16px; }
.comp-compare { width: 100%; display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
.comp-compare figure { margin: 0; padding: 10px; border-radius: 14px; background: #0c0c0f; border: 1px solid #222228; display: flex; flex-direction: column; gap: 8px; }
.comp-compare figcaption { font-size: .78rem; color: #cfcfd4; font-variant-numeric: tabular-nums; }
.comp-compare img { width: 100%; border-radius: 10px; max-height: 300px; object-fit: contain; background: #050507; }
.comp-placeholder { text-align: center; color: #9c9ca4; display: flex; flex-direction: column; align-items: center; gap: 12px; padding: 26px; }
.comp-placeholder p { margin: 0; max-width: 340px; font-size: .9rem; line-height: 1.5; }
.comp-savings-pill { padding: 10px 14px; border-radius: 12px; background: rgba(155,255,89,.1); border: 1px solid rgba(155,255,89,.28); color: var(--accent); font-size: .82rem; font-weight: 500; text-align: center; font-variant-numeric: tabular-nums; }

@media (max-width: 999px) {
  .tool-workbench { grid-template-columns: 1fr; }
}
@media (max-width: 749px) {
  .comp-compare { grid-template-columns: 1fr; }
  .tool-stage { min-height: 320px; }
  .holo-stage { min-height: 440px; }
  .tool-pill { padding: 7px 12px; font-size: .78rem; }
  .cursor-stage, .cursor-magnet-btn { cursor: auto; }
}
"####;
