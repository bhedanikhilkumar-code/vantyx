<div align="center">

# Vantyx

**A fast, open-source 100% Rust SSR catalog of website template & interactive UI component prompts.**  
Zero sign-in · Zero paywall · Zero database · Single native binary.

[![Rust](https://img.shields.io/badge/Rust-1.80%2B-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Axum](https://img.shields.io/badge/Axum-0.7-1a1a1a?style=flat-square)](https://github.com/tokio-rs/axum)
[![Askama](https://img.shields.io/badge/Askama-0.12-1a1a1a?style=flat-square)](https://github.com/djc/askama)
[![Tests](https://img.shields.io/badge/cargo%20test-7%2F7%20passed-9bff59?style=flat-square&labelColor=14220c)](#verified-test-results)
[![Prompts](https://img.shields.io/badge/prompts-69%2F69%20verified-9bff59?style=flat-square&labelColor=14220c)](#prompt-quality-metrics)
[![License: MIT](https://img.shields.io/badge/License-MIT-f2f2f2?style=flat-square&labelColor=1a1a1a)](LICENSE)

[**Quick Start**](#quick-start) · [**Screenshots**](#screenshots) · [**Test Results**](#verified-test-results) · [**API & Routes**](#routes--api)

</div>

---

## Screenshots

### Home & Catalog Grid (Desktop · 1440px)
![Vantyx Home Desktop](docs/screenshots/home-desktop.webp)

### Detail View — Prompt Viewer, Palette Swatches & Viewport Toggle
| Desktop (1440px) | Mobile (390px) |
| :---: | :---: |
| ![Vantyx Detail Desktop](docs/screenshots/detail-desktop.webp) | ![Vantyx Detail Mobile](docs/screenshots/detail-mobile.webp) |

---

## Why Vantyx?

Most AI prompt libraries hide quality blueprints behind logins, daily quotas, or heavy JavaScript bundles. **Vantyx** compiles the entire catalog, HTML templates, CSS, and progressive enhancement script straight into **one fast native Rust binary** — completely free and open source under MIT.

| Capability | Details |
| :--- | :--- |
| **100% Rust SSR** | Built with `axum` + `askama` compile-time type-checked templates + `tokio` |
| **69 Verified Blueprints** | **52** website templates + **17** interactive UI components (**32** Free tier · **37** Premium tier) |
| **28 Cross-Filtered Categories** | Live counts dynamically recalculate against active type, tier, and search query |
| **Smart Search & Sorting** | Diacritic-insensitive NFD multi-token `AND` search (`unicode-normalization`) + `Featured`, `Recent`, `Popular` |
| **Interactive Detail View** | Desktop/Mobile viewport toggle, extracted hex color swatches, full 8-section prompt, copy & `.txt` download |
| **Privacy-First Favorites** | Liked designs persist locally in `localStorage` — no accounts, no cookies, no telemetry |
| **Single-Binary Deploy** | Assets and catalog JSON are embedded at compile time via `include_str!` |

---

## Verified Test Results

All unit, prompt-quality, and HTTP route tests run natively via `cargo test` with **0 warnings** and **0 errors**:

```text
$ cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s)
     Running unittests src/main.rs

running 7 tests
test catalog::tests::all_69_prompts_pass_quality_verification ... ok
test catalog::tests::cross_filter_category_counts_and_pagination_work ... ok
test catalog::tests::search_is_diacritic_insensitive_and_multi_token ... ok
test catalog::tests::sorting_orders_match_expected_distinct_ranks ... ok
test route_tests::home_library_detail_and_api_return_200 ... ok
test route_tests::prompt_download_has_attachment_header ... ok
test route_tests::unknown_template_returns_404 ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
```

### Prompt Quality Metrics

Every entry in `data/catalog.json` is automatically verified against strict structural and engineering checks:

| Metric | Result |
| :--- | :--- |
| Total catalog entries | **69** (`52` Templates · `17` Components) |
| Passing automated checks | **69 / 69** (`100/100` score) |
| Unique SHA-256 prompt hashes | **69 / 69** |
| Prompt length (min / avg / max) | **5,016** / **6,187** / **6,736** characters |
| Required sections per prompt | **8 / 8** (Role, Layout, Hex Palette, Typography, Media, Motion, A11y/Responsive, Self-Test) |
| Valid `#RRGGBB` palette tokens | **>= 5** verified hex colors per prompt |
| Responsive & motion coverage | `1440px` + `390px` breakpoints, `prefers-reduced-motion`, `focus-visible`, `aria-label` |
| Placeholder / stub check | **0** dummy copy or unfinished `TODO:` stubs |

### Health & Route Checks

| Endpoint | Verified Status |
| :--- | :--- |
| `GET /health` | `200 OK` — `{"items":69,"name":"Vantyx","status":"ok","verifiedPrompts":69,"version":"1.0.0"}` |
| `GET /`, `/library`, `/liked` | `200 OK` |
| `GET /templates/:slug` | `200 OK` (valid slug) · `404 Not Found` (unknown slug) |
| `GET /api/items/:slug/download` | `200 OK` with `Content-Disposition: attachment; filename="<slug>-prompt.txt"` |
| `GET /static/styles.css`, `/static/app.js` | `200 OK` (embedded, gzip-compressed) |

---

## Quick Start

```bash
git clone https://github.com/bhedanikhilkumar-code/vantyx.git
cd vantyx

# Run the full test & prompt verification suite
cargo test

# Start the server
cargo run --release
```

Open **`http://127.0.0.1:4188/`** in your browser.  
To use a custom port:

```bash
PORT=8080 cargo run --release
```

---

## Routes & API

| Route | Purpose |
| :--- | :--- |
| `/` | Hero with interactive chrome cubes, featured 20-card grid, open-access overview, workflow, FAQ, closing CTA |
| `/library` | Full searchable, filterable, sortable, paginated catalog (`20` items/page) |
| `/liked` | Locally saved designs (`localStorage`) |
| `/templates/:slug` | Detail view with viewport toggle, color swatches, verified 8-section prompt, copy & `.txt` download |
| `/api/catalog` | JSON catalog endpoint (`q`, `type`, `category`, `access`, `sort`, `page`, `home`, `ids`) |
| `/api/items/:slug/prompt` | JSON prompt payload with verification score and SHA-256 hash |
| `/api/items/:slug/download` | Plain-text downloadable prompt document |
| `/health` | Service health check and live catalog counts |

---

## Project Structure

```text
vantyx/
├── Cargo.toml
├── src/
│   ├── main.rs          # Axum router, handlers, embedded assets, HTTP route tests
│   └── catalog.rs       # Typed catalog store, NFD search, sorting, pagination & prompt tests
├── templates/           # Askama compile-time HTML templates
│   ├── base.html
│   ├── home.html
│   ├── library.html
│   ├── liked.html
│   ├── detail.html
│   ├── not_found.html
│   └── partials/
├── static/
│   ├── styles.css       # Obsidian dark-mode design system
│   └── app.js           # Progressive enhancement (Cmd+K, overflow strip, likes, copy, toggle)
├── data/
│   └── catalog.json     # 69 verified design entries and prompts
└── docs/
    └── screenshots/     # Desktop & mobile preview screenshots
```

---

## Contributing

Contributions, new verified prompt blueprints, and UI refinements are welcome!
1. Fork the repository and create a feature branch.
2. Add or update entries in `data/catalog.json`.
3. Run `cargo test` to verify all prompt quality and route checks pass.
4. Open a pull request.

---

## License

Released under the [MIT License](LICENSE).  
If you find **Vantyx** useful, consider giving the repo a ⭐!
