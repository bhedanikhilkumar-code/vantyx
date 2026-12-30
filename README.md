<div align="center">

# Vantyx

**A free, open-source library of 1,061 verified website template & interactive UI component prompts — plus Restyle Studio, Procedural 3D Mesh Lab, Motion Backgrounds, and built-in MCP server — written 100% in Rust.**  
Zero sign-in · Zero paywall · Zero database · Built-in **MCP Server** for AI assistants.

[![Language: 100% Rust](https://img.shields.io/badge/Language-100%25%20Rust-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![MCP Ready](https://img.shields.io/badge/MCP-stdio%20server-9bff59?style=flat-square&labelColor=14220c)](#use-vantyx-with-mcp-ai-assistants)
[![Tests](https://img.shields.io/badge/tests-11%2F11%20passed-9bff59?style=flat-square&labelColor=14220c)](#verified-quality-metrics)
[![Prompts](https://img.shields.io/badge/prompts-1061%20total-9bff59?style=flat-square&labelColor=14220c)](#verified-quality-metrics)
[![Visual QA](https://img.shields.io/badge/visually%20tested-91%20Chrome%20QA-9bff59?style=flat-square&labelColor=14220c)](#verified-quality-metrics)
[![License: MIT](https://img.shields.io/badge/License-MIT-f2f2f2?style=flat-square&labelColor=1a1a1a)](LICENSE)

[**Open the Website**](#how-to-open-the-website) · [**Use with MCP**](#use-vantyx-with-mcp-ai-assistants) · [**Screenshots**](#screenshots) · [**Developer Guide**](CONTRIBUTING.md)

</div>

---

## Screenshots

### Home & Catalog Grid (Desktop · 1440px)
![Vantyx Home Desktop](docs/screenshots/home-desktop.webp)

### Detail View — Verified Prompt Viewer, Color Swatches & Viewport Toggle
| Desktop (1440px) | Mobile (390px) |
| :---: | :---: |
| ![Vantyx Detail Desktop](docs/screenshots/detail-desktop.webp) | ![Vantyx Detail Mobile](docs/screenshots/detail-mobile.webp) |

---

## How to Open the Website

Start **Vantyx** with one command (no account, no API key, no database needed):

```bash
vantyx
```

Then open your browser at:

- **Home & Featured Grid**: `http://127.0.0.1:4188/`
- **Full Library (1,061 designs)**: `http://127.0.0.1:4188/library`
- **Prompt Restyle Studio**: `http://127.0.0.1:4188/restyle`
- **Procedural 3D Mesh Studio**: `http://127.0.0.1:4188/3d-studio`
- **Motion Backgrounds Lab**: `http://127.0.0.1:4188/backgrounds`
- **MCP & AI Skills Hub**: `http://127.0.0.1:4188/mcp`
- **Interactive Rocks Hero**: `http://127.0.0.1:4188/?hero=rocks`
- **Portuguese UI**: `http://127.0.0.1:4188/?lang=pt`
- **Access & Compare**: `http://127.0.0.1:4188/pricing`
- **Contact Form**: `http://127.0.0.1:4188/contact`
- **Liked Designs** (saved in your browser): `http://127.0.0.1:4188/liked`
- **Any Design Detail & Prompt**: `http://127.0.0.1:4188/templates/midway-mall`

Need a different port? Pass `PORT`:

```bash
PORT=8080 vantyx
```

> **Quick tips while browsing**
> - Press **`⌘ K`** (or **`Ctrl + K`**) to jump straight to search.
> - Filter by **Websites** / **Components**, **Free** / **Premium**, **38 categories**, and sort by **Featured**, **Recent**, or **Popular**.
> - On any design page, switch between **Desktop** and **Mobile** preview, inspect color swatches, click **Copy full prompt**, or click **Download `.txt`**.
> - Tap the **heart** icon to bookmark designs locally — no sign-in required.

---

## Use Vantyx with MCP (AI Assistants)

Vantyx ships with a **built-in stdio MCP server** (`vantyx --mcp`), so AI assistants like Claude Desktop, Cursor, or any MCP-compatible client can browse and fetch verified design prompts directly.

### 1. Add Vantyx to your MCP config

Add this entry to your MCP client configuration file (for example `claude_desktop_config.json` or `.cursor/mcp.json`):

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

### 2. Available MCP Tools

| Tool Name | What it does |
| :--- | :--- |
| `vantyx_stats` | Get catalog totals (1,061 designs, 997 websites, 64 components, 38 categories, structural & visual QA counts) |
| `vantyx_list_categories` | List every active category with its live item count |
| `vantyx_search_prompts` | Search & filter by keyword (`q`), `type`, `category`, `access`, `sort`, and `limit` |
| `vantyx_get_prompt` | Fetch the full 8-section prompt, palette, fonts, verification tier (`visualVerified` / `visualScore` / `visualNotes`) & SHA-256 hash by `slug` |
| `vantyx_download_prompt` | Return a clean plain-text prompt document with metadata header ready to save |

### 3. Example Prompts to Ask Your AI Assistant

- *"Use Vantyx to find 5 dark 3D website templates."*
- *"Fetch the full Vantyx prompt for `midway-mall` and build the landing page."*
- *"Search Vantyx components for interactive buttons and show me the palette tokens."*
- *"List all Vantyx categories and tell me which ones have the most designs."*

---

## Verified Quality Metrics

Vantyx uses **honest three-tier QA** rather than claiming every entry is visually tested equally:

| Tier / Check | Result |
| :--- | :--- |
| Rust unit, route & MCP tests (`cargo test`) | **11 / 11 passed** (0 failed, 0 warnings) |
| **Tier 1 — Visually Tested (Live Chrome QA)** | **91 / 91 core designs** (`#1–#91` flagship Websites & Components) built into standalone prototypes, screenshotted in headless Chrome (`1440px` + `390px` = **182 screenshots**), visually compared, bugs fixed & patched (`90–93/100`) |
| **Tier 2 — Reference-Rebuilt (Render Pending)** | **70 curated 3D & interactive designs** rebuilt from live reference contact-sheet inspection (exact polarity, palette, headlines, focal media & motion), pending Chrome prototype render |
| **Tier 3 — Structural Checks Only** | **900 extended entries** verified automatically by Rust tests (`8` sections, breakpoints, reduced-motion, a11y, zero stubs, unique SHA-256) |
| Total catalog | **1,061 designs** (`997` Templates · `64` Components · `38` Categories) |
| Unique SHA-256 prompt hashes | **1,061 / 1,061** |
| Source language | **100% Rust** (`.rs` modules — zero separate `.html`, `.css`, or `.js` files) |

---

## Want to Build from Source or Contribute?

Developer setup (`git clone`, `cargo test`, `cargo run --release`), architecture notes, and pull request guidelines live in **[CONTRIBUTING.md](CONTRIBUTING.md)**.

---

## License

Released under the [MIT License](LICENSE).  
If **Vantyx** helps your workflow, consider starring the repository! ⭐
