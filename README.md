<div align="center">

<br />

# VANTYX

### 2,188 Website, 3D, Background & UI Prompts — Built 100% in Rust

**Zero sign-in · Zero paywall · Zero database · Built-in stdio MCP Server · 10 Live Creative Tools**

<br />

[![Live Demo](https://img.shields.io/badge/Live%20Site-bhedanikhilkumar--code.github.io%2Fvantyx-9bff59?style=for-the-badge&labelColor=0d140a)](https://bhedanikhilkumar-code.github.io/vantyx/)
[![Release v2.0.0](https://img.shields.io/badge/Release-v2.0.0-f2f2f2?style=for-the-badge&labelColor=1a1a1a)](https://github.com/bhedanikhilkumar-code/vantyx/releases/tag/v2.0.0)
[![License: MIT](https://img.shields.io/badge/License-MIT-f2f2f2?style=for-the-badge&labelColor=1a1a1a)](LICENSE)

[![Language: 100% Rust](https://img.shields.io/badge/Language-100%25%20Rust-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Visual QA](https://img.shields.io/badge/Visual%20QA-1061%20%2F%202188%20(48%25)-9bff59?style=flat-square&labelColor=14220c)](#verified-quality-metrics)
[![WCAG AA](https://img.shields.io/badge/Prompts-2188%20verified-9bff59?style=flat-square&labelColor=14220c)](#verified-quality-metrics)
[![Tests](https://img.shields.io/badge/tests-13%2F13%20passed-9bff59?style=flat-square&labelColor=14220c)](#verified-quality-metrics)
[![MCP Server](https://img.shields.io/badge/MCP-stdio%20JSON--RPC-7dd3fc?style=flat-square&labelColor=0c1a24)](#use-with-ai-assistants-mcp)
[![Deploy Pages](https://github.com/bhedanikhilkumar-code/vantyx/actions/workflows/pages.yml/badge.svg)](https://github.com/bhedanikhilkumar-code/vantyx/actions/workflows/pages.yml)

<br />

[**Explore Live Site**](https://bhedanikhilkumar-code.github.io/vantyx/) &nbsp;·&nbsp;
[**Features**](#what-is-inside) &nbsp;·&nbsp;
[**Screenshots**](#screenshots) &nbsp;·&nbsp;
[**Use with MCP**](#use-with-ai-assistants-mcp) &nbsp;·&nbsp;
[**Quality Audit**](#verified-quality-metrics) &nbsp;·&nbsp;
[**Contributing**](CONTRIBUTING.md)

</div>

---

## Why Vantyx?

Most AI design prompts are either locked behind paywalls, full of vague filler, or never checked on real screens. **Vantyx** gives every developer, designer, and AI coding assistant instant access to **1,061 structured 8-section design prompts** — every single one rendered and checked in headless Chromium at both desktop (`1440×900`) and mobile (`390×844`) viewports.

- **Free & open forever** — no login walls, no tracking, no analytics, MIT-licensed.
- **Works straight in the browser** — hosted live on GitHub Pages with fast client-side search, filtering, and downloads.
- **AI-ready out of the box** — built-in offline stdio MCP server (`vantyx --mcp`) plugs directly into Claude Desktop, Cursor, Windsurf, and Codex CLI.
- **Single pure-Rust codebase** — zero separate `.html`, `.css`, or `.js` files on `main`.

---

## Screenshots

### Home & Featured Catalog (Desktop · 1440px)

<p align="center">
  <img src="docs/screenshots/home-desktop.webp" alt="Vantyx Home Desktop" width="100%" />
</p>

### Prompt Detail View — Palette Swatches, Viewport Toggle & Verified Spec

| Desktop (`1440×900`) | Mobile (`390×844`) |
| :---: | :---: |
| <img src="docs/screenshots/detail-desktop.webp" alt="Vantyx Detail Desktop" width="100%" /> | <img src="docs/screenshots/detail-mobile.webp" alt="Vantyx Detail Mobile" width="260" /> |

---

## What Is Inside

| Feature | Description | Live Link |
| :--- | :--- | :--- |
| **Prompt Library** | **2,188** blueprints (`1,317` websites & 3D scenes · `871` components, sections & backgrounds · `40` categories) with live search, cross-category counts, type/access filters, and Featured / Recent / Popular sorting. | [Open Library](https://bhedanikhilkumar-code.github.io/vantyx/library/) |
| **Creative Tools Lab (10)** | Browser-native visual suite: **WebGL Shader Gradients**, **Grain & VHS Overlays**, **Holo Card Maker**, **ASCII Studio**, **3D Dot Globe**, **Kinetic Text Animations**, **Custom Cursors**, **Halftone & Dither Art**, **Particle Forms**, and **Private Image Compressor**. | [Open Tools Lab](https://bhedanikhilkumar-code.github.io/vantyx/tools/) |
| **Prompt Restyle Studio** | Pick any blueprint and live-remix brand name, mood, color tokens, and font pairing with instant preview, copy, and `.txt` export. | [Open Restyle](https://bhedanikhilkumar-code.github.io/vantyx/restyle/) |
| **Procedural 3D Mesh Lab** | Local 3D workbench: generate procedural shapes, convert any image into a heightmap relief, inspect wireframe/PBR lighting, and export real **`.OBJ` / `.STL`** files. | [Open 3D Lab](https://bhedanikhilkumar-code.github.io/vantyx/3d-studio/) |
| **Motion Backgrounds Lab** | Animated CSS dark-mode gradient generator with live speed, angle, blur, pause controls, plus one-click CSS & AI prompt copy. | [Open Backgrounds](https://bhedanikhilkumar-code.github.io/vantyx/backgrounds/) |
| **DESIGN.md & `.txt` Export** | Download any design's ready-to-use `DESIGN.md` token sheet or clean plain-text build prompt with SHA-256 hash. | [Sample Detail](https://bhedanikhilkumar-code.github.io/vantyx/templates/midway-mall/) |
| **MCP & AI Skills Hub** | Ready-to-copy configs for Claude Desktop, Cursor, Windsurf, and Codex CLI, plus downloadable `.cursorrules` / `SKILL.md` rules. | [Open MCP Hub](https://bhedanikhilkumar-code.github.io/vantyx/mcp/) |
| **Zero-Account Bookmarks** | Save liked designs and recent copy/remix history strictly inside your browser (`localStorage`). | [Open Liked](https://bhedanikhilkumar-code.github.io/vantyx/liked/) |
| **Interactive Rocks Hero** | Alternate pointer-reactive canvas hero stage with smooth lighting glow and drag parallax. | [Open Rocks Hero](https://bhedanikhilkumar-code.github.io/vantyx/rocks/) |

> **Keyboard shortcuts & UX touches**
> - **`⌘ K`** / **`Ctrl + K`** jumps straight to search from any page.
> - Switch seamlessly between **English** and **Portuguese** (`?lang=pt`).
> - Toggle **Desktop / Mobile** preview frames on every template detail page.
> - Click **Quick view** on any card to inspect & copy its full prompt without leaving the grid.

---

## Use Vantyx

### Option 1 — Open Live in Your Browser (Zero Setup)

Visit **[https://bhedanikhilkumar-code.github.io/vantyx/](https://bhedanikhilkumar-code.github.io/vantyx/)** directly.

Everything runs client-side with zero backend needed: full catalog search, filtering, sorting, Restyle Studio, 3D Mesh Lab (`.OBJ`/`.STL` export), Motion Backgrounds, `.txt` & `DESIGN.md` downloads, and liked bookmarks.

### Option 2 — Run the Single Rust Binary Locally

```bash
vantyx
```

Then open `http://127.0.0.1:4188/` (or pass `PORT=8080 vantyx` to pick a custom port).

| Capability | GitHub Pages (Live) | Local Rust Binary |
| :--- | :---: | :---: |
| Browse, search & filter all 1,061 prompts | Yes | Yes |
| Restyle Studio, 3D Mesh Lab, Motion Backgrounds | Yes | Yes |
| Copy prompt, `.txt` & `DESIGN.md` downloads | Yes | Yes |
| Built-in stdio MCP server (`vantyx --mcp`) | — | Yes |
| Live `POST /api/contact` server validation | Client-side | Yes |
| Static site exporter (`vantyx --export-static`) | — | Yes |

*(Want to compile from source? See [CONTRIBUTING.md](CONTRIBUTING.md).)*

---

## Use with AI Assistants (MCP)

Vantyx ships with a **built-in stdio JSON-RPC 2.0 MCP server** (`vantyx --mcp`). Connect your AI coding assistant offline with zero API keys.

<details open>
<summary><b>Claude Desktop</b> — <code>claude_desktop_config.json</code></summary>

```json
{
  "mcpServers": {
    "vantyx": {
      "command": "/path/to/vantyx",
      "args": ["--mcp"]
    }
  }
}
```
</details>

<details>
<summary><b>Cursor</b> — <code>.cursor/mcp.json</code></summary>

```json
{
  "mcpServers": {
    "vantyx": {
      "command": "/path/to/vantyx",
      "args": ["--mcp"]
    }
  }
}
```
</details>

<details>
<summary><b>Windsurf</b> — <code>~/.codeium/windsurf/mcp_config.json</code></summary>

```json
{
  "mcpServers": {
    "vantyx": {
      "command": "/path/to/vantyx",
      "args": ["--mcp"]
    }
  }
}
```
</details>

<details>
<summary><b>Codex CLI</b> — <code>~/.codex/config.toml</code></summary>

```toml
[mcp_servers.vantyx]
command = "/path/to/vantyx"
args = ["--mcp"]
```
</details>

### Available MCP Tools

| Tool Name | Purpose |
| :--- | :--- |
| `vantyx_stats` | Totals across the catalog (`2,188` designs, `1,317` templates & 3D scenes, `871` components, sections & backgrounds, `40` categories, QA counts) |
| `vantyx_list_categories` | Every active category with live item counts |
| `vantyx_search_prompts` | Filter by keyword (`q`), `type`, `category`, `access`, `sort`, and `limit` |
| `vantyx_get_prompt` | Full 8-section prompt, palette, fonts, QA tier (`visualVerified`, `visualScore`, `visualNotes`) & SHA-256 hash |
| `vantyx_download_prompt` | Clean plain-text prompt document with metadata header ready to save |

### Try Asking Your AI Assistant

- *"Search Vantyx for 5 dark 3D website templates."*
- *"Fetch the full Vantyx prompt for `midway-mall` and implement the landing page."*
- *"Find Vantyx button components and show their color tokens."*
- *"List all Vantyx categories sorted by design count."*

---

## Verified Quality Metrics

Every single prompt in Vantyx is audited honestly — **no inflated scores, no generic dark-mode boilerplate, and zero WCAG AA contrast failures**.

| Cohort / Check | Verified Result |
| :--- | :--- |
| **Core Flagship (`#1–#91`)** | **91 / 91** standalone prototypes screenshotted in headless Chromium (`1440px` + `390px` = **182 screenshots**), mobile & layout issues patched (`90–93/100`) |
| **Curated 3D & Interactive (`70` designs)** | **70 / 70** built from real visual references, rendered in headless Chromium (**140 screenshots**), **20** WCAG contrast bugs fixed (`90–92/100`) |
| **Extended Catalog (`900` designs)** | **900 / 900** inner-cropped true RGB palettes & polarity (`410` light · `409` dark · `81` mid), **266** WCAG AA mismatches fixed (**`0 / 900` failures**), rendered in headless Chromium (**1,800 viewport renders**), sparse captures honestly scored (`88–91/100`) |
| **Newly Added Original UI Set (`1,127` designs)** | **1,127 / 1,127** original 8-section blueprints (`64` Templates · `97` Sections · `256` 3D Scenes · `710` Backgrounds) with WCAG AA contrast verification (`promptVerified: true`, `90/100`), pending headless Chromium screenshot pass |
| **Total Visually Tested** | **1,061 / 2,188 (48.5%)** · **2,122 desktop & mobile Chrome renders** |
| **Honest Score Range** | **88 – 93 / 100** |
| **Automated Test Suite (`cargo test`)** | **13 / 13 passed** (`0` failed, `0` warnings) |
| **Prompt Integrity** | **2,188 / 2,188** unique SHA-256 prompt hashes |
| **Repository Purity (`main`)** | **100% Rust** (`0` `.html`, `.css`, or `.js` files committed; static site built exclusively in GitHub Actions) |

Check live catalog health anytime at [`health.json`](https://bhedanikhilkumar-code.github.io/vantyx/health.json).

---

## Contributing & Developers

Developer setup (`git clone`, `cargo run --release`, `cargo test`), module layout, static export flags, and pull request guidelines are documented in **[CONTRIBUTING.md](CONTRIBUTING.md)**.

---

## License

Released under the **[MIT License](LICENSE)**.

<div align="center">

If **Vantyx** saved you time, give the repo a **Star** — it helps more builders discover free, verified UI prompts.

**[Live Website](https://bhedanikhilkumar-code.github.io/vantyx/)** &nbsp;·&nbsp; **[Release v2.0.0](https://github.com/bhedanikhilkumar-code/vantyx/releases/tag/v2.0.0)** &nbsp;·&nbsp; **[Report an Issue](https://github.com/bhedanikhilkumar-code/vantyx/issues)**

</div>
