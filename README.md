# Vantyx

A fast, open-source **100% Rust SSR** library of website template and interactive UI component prompts — zero sign-in, zero paywall, zero database required.

Built with **Axum**, **Askama** compile-time HTML templates, and an embedded catalog dataset compiled straight into a single native binary.

## Features

- **69 Verified Blueprints** — 52 website templates + 17 interactive UI components, each paired with a structured 8-section prompt (creative direction, layout architecture, hex color palette, typography scale, visual/media rules, motion & reduced-motion rules, responsive/accessibility checks, and acceptance criteria).
- **Automated Quality Verification (`cargo test`)** — Every prompt is validated for minimum length, all 8 architectural sections, valid `#RRGGBB` palette tokens, `1440px` / `390px` breakpoints, `prefers-reduced-motion`, accessibility requirements, and unique SHA-256 hash.
- **Diacritic-Insensitive Multi-Token Search** — Powered by `unicode-normalization` NFD folding with cross-filtered category counts.
- **Exact Sorting & Pagination** — `Featured`, `Recent`, and `Popular` views with `20` items per page.
- **Detail View** — Desktop / Mobile preview viewport toggle, palette swatches, full prompt viewer, one-click clipboard copy, and `.txt` download endpoint.
- **Local Favorites** — Save liked designs directly in your browser (`localStorage`) with zero accounts or tracking cookies.
- **Single-Binary Deployment** — CSS, JS, HTML templates, and catalog JSON are embedded at compile time.

## Run Locally

```bash
cargo test
cargo run --release
```

Then open `http://127.0.0.1:4188/`.

Override the port with `PORT=8080 cargo run --release`.

## Routes

| Route | Description |
|---|---|
| `/` | Hero, featured 20-card grid, open-access overview, workflow steps, FAQ, closing CTA |
| `/library` | Full searchable, filterable, sortable, paginated catalog |
| `/liked` | Designs saved locally in the browser |
| `/templates/:slug` | Detail view with viewport toggle, color swatches, verified prompt, copy & download |
| `/api/catalog` | JSON catalog endpoint (`q`, `type`, `category`, `access`, `sort`, `page`, `ids`) |
| `/api/items/:slug/prompt` | JSON prompt payload with verification score & SHA-256 hash |
| `/api/items/:slug/download` | Downloadable `.txt` prompt document |
| `/health` | Health check and catalog stats |

## License

MIT — see [LICENSE](LICENSE).
