# Contributing to Vantyx

Thank you for contributing to **Vantyx**! Everything related to cloning, building from source, testing, project architecture, and pull requests lives here.

## Prerequisites

- **Rust 1.80+** and **Cargo** (`rustc --version`, `cargo --version`)
- **Git**

## Clone & Run from Source

```bash
git clone https://github.com/bhedanikhilkumar-code/vantyx.git
cd vantyx

# Run all unit, prompt-quality, HTTP route, and MCP tests
cargo test

# Build optimized release binary
cargo build --release

# Start the web server (default: http://127.0.0.1:4188/)
cargo run --release
```

Run on a custom port:

```bash
PORT=8080 cargo run --release
```

Test the built-in stdio MCP server directly:

```bash
printf '{"jsonrpc":"2.0","id":1,"method":"tools/list"}\n' | ./target/release/vantyx --mcp
```

## Project Structure (100% Rust)

All views, styles, client interactions, HTTP routes, catalog logic, and MCP handlers live in pure Rust `.rs` modules — compiled into a single standalone binary with zero separate `.html`, `.css`, or `.js` source files:

```text
vantyx/
├── Cargo.toml
├── src/
│   ├── main.rs          # Axum HTTP server, --mcp CLI flag, route tests
│   ├── catalog.rs       # Typed catalog store, NFD search, sorting, pagination & prompt tests
│   ├── views.rs         # Pure Rust HTML view builders with strict escaping
│   ├── styles.rs        # Embedded obsidian dark-mode stylesheet module
│   ├── client.rs        # Embedded progressive-enhancement script module
│   └── mcp.rs           # Built-in JSON-RPC 2.0 stdio MCP server & tests
├── data/
│   └── catalog.json     # 85 verified design entries and prompts
└── docs/
    └── screenshots/     # Optimized WebP preview screenshots
```

## Verified Test Suite

Before opening a pull request, run `cargo test`. The suite verifies:

1. `catalog::tests::all_prompts_pass_quality_verification` — length, all 8 sections, valid hex palette tokens, responsive breakpoints (`1440px` / `390px`), `prefers-reduced-motion`, WCAG checks, zero dummy stubs, unique SHA-256 hashes.
2. `catalog::tests::search_is_diacritic_insensitive_and_multi_token` — NFD folding and multi-token `AND` matching.
3. `catalog::tests::cross_filter_category_counts_and_pagination_work` — live category cross-counts and `20/page` pagination.
4. `catalog::tests::sorting_orders_match_expected_distinct_ranks` — `Featured`, `Recent`, and `Popular` ranking.
5. `route_tests::home_library_detail_and_api_return_200` — verifies all HTML, static, JSON, and health endpoints.
6. `route_tests::unknown_template_returns_404` — ensures missing slugs return `404`.
7. `route_tests::prompt_download_has_attachment_header` — verifies `.txt` download headers.
8. `mcp::tests::mcp_initialize_and_list_tools` — validates MCP handshake and tool schemas.
9. `mcp::tests::mcp_search_and_get_prompt_work` — validates MCP `tools/call` responses.
10. `route_tests::contact_api_validates_payload` — validates `POST /api/contact` input rules.
11. `catalog::tests::query_normalization_strips_control_chars_and_caps_length` — validates input sanitization, bounds, and language query serialization.

## Adding or Updating Prompts

1. Fork the repo and create a feature branch: `git checkout -b feat/my-prompt`.
2. Update `data/catalog.json` following the existing schema (`id`, `title`, `type`, `category`, `categories`, `access`, `accent`, `bgTone`, `surfaceTone`, `headingFont`, `bodyFont`, `prompt`, `promptScore`, `promptVerified`, `promptHash`).
3. Ensure the prompt includes all 8 sections (`### 1.` through `### 8.`), valid `#RRGGBB` palette tokens, responsive rules (`1440px` and `390px`), `prefers-reduced-motion`, `focus-visible`, and `aria-label`.
4. Run `cargo test` and verify 0 warnings and all tests passing.
5. Commit your changes and open a Pull Request.

## License

By contributing, you agree that your contributions will be licensed under the [MIT License](LICENSE).
