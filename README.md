<div align="center">

# Vantyx

**A free, open-source library of 1,061 verified website template & interactive UI component prompts — plus Restyle Studio, Procedural 3D Mesh Lab, Motion Backgrounds, and built-in MCP server — written 100% in Rust.**  
Zero sign-in · Zero paywall · Zero database · Built-in **MCP Server** for AI assistants.

[![Language: 100% Rust](https://img.shields.io/badge/Language-100%25%20Rust-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Live Site](https://img.shields.io/badge/Live%20Demo-GitHub%20Pages-9bff59?style=flat-square&labelColor=14220c)](https://bhedanikhilkumar-code.github.io/vantyx/)
[![Release](https://img.shields.io/badge/Release-v2.0.0-9bff59?style=flat-square&labelColor=14220c)](https://github.com/bhedanikhilkumar-code/vantyx/releases/tag/v2.0.0)
[![MCP Ready](https://img.shields.io/badge/MCP-stdio%20server-9bff59?style=flat-square&labelColor=14220c)](#use-vantyx-with-mcp-ai-assistants)
[![Tests](https://img.shields.io/badge/tests-13%2F13%20passed-9bff59?style=flat-square&labelColor=14220c)](#verified-quality-metrics)
[![Prompts](https://img.shields.io/badge/prompts-1061%20total-9bff59?style=flat-square&labelColor=14220c)](#verified-quality-metrics)
[![Visual QA](https://img.shields.io/badge/visually%20tested-1061%20%2F%201061%20(100%25)-9bff59?style=flat-square&labelColor=14220c)](#verified-quality-metrics)
[![License: MIT](https://img.shields.io/badge/License-MIT-f2f2f2?style=flat-square&labelColor=1a1a1a)](LICENSE)

[**Live Website**](https://bhedanikhilkumar-code.github.io/vantyx/) · [**Local Server**](#how-to-open-the-website) · [**Use with MCP**](#use-vantyx-with-mcp-ai-assistants) · [**Screenshots**](#screenshots) · [**Developer Guide**](CONTRIBUTING.md)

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

### Live on GitHub Pages (No Install Needed)

Open **[https://bhedanikhilkumar-code.github.io/vantyx/](https://bhedanikhilkumar-code.github.io/vantyx/)** directly in your browser — all 1,061 prompts, live search, filtering, Prompt Restyle Studio, 3D Mesh Lab, Motion Backgrounds Lab, `.txt` / `DESIGN.md` downloads, and MCP setup docs are live 24/7!

- **Full Library**: [https://bhedanikhilkumar-code.github.io/vantyx/library/](https://bhedanikhilkumar-code.github.io/vantyx/library/)
- **Prompt Restyle Studio**: [https://bhedanikhilkumar-code.github.io/vantyx/restyle/](https://bhedanikhilkumar-code.github.io/vantyx/restyle/)
- **Procedural 3D Mesh Lab**: [https://bhedanikhilkumar-code.github.io/vantyx/3d-studio/](https://bhedanikhilkumar-code.github.io/vantyx/3d-studio/)
- **Motion Backgrounds Lab**: [https://bhedanikhilkumar-code.github.io/vantyx/backgrounds/](https://bhedanikhilkumar-code.github.io/vantyx/backgrounds/)
- **MCP & AI Skills Hub**: [https://bhedanikhilkumar-code.github.io/vantyx/mcp/](https://bhedanikhilkumar-code.github.io/vantyx/mcp/)

### Or Run Locally (Single Rust Binary)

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

Vantyx covers **100% of all 1,061 designs** with honest, auditable QA — **zero generic dark-mode boilerplate** and **zero WCAG AA contrast failures**:

| Check / Cohort | Result |
| :--- | :--- |
| Rust unit, route, export & MCP tests (`cargo test`) | **13 / 13 passed** (0 failed, 0 warnings) |
| **Core Flagship (`#1–#91`)** | **91 / 91** standalone prototypes screenshotted in headless Chromium (`1440px` + `390px` = **182 screenshots**), mobile & layout bugs patched (`90–93/100`) |
| **Curated 3D & Interactive (`70` designs)** | **70 / 70** rebuilt from live contact sheets, rendered in headless Chromium (**140 screenshots**), **20** real WCAG contrast bugs fixed (`90–92/100`) |
| **Extended Catalog (`900` designs)** | **900 / 900** inner-cropped real RGB palettes & polarity (`410` light · `409` dark · `81` mid), **266** WCAG AA mismatches patched (**`0 / 900` failures**), rendered in headless Chromium (`1440px` + `390px` = **1,800 viewport renders**), sparse captures honestly scored (`88–91/100`) |
| **Total Visually Tested** | **1,061 / 1,061 (100%)** · **2,122 total desktop & mobile Chrome renders** |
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
