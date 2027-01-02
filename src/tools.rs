use crate::studio::studio_tabs;
use crate::views::{render_layout_ext, section_line_pub};

/// Renders the `/tools` interactive Creative Tools Lab — 10 pure client-side WebGL, Canvas, SVG & CSS tools.
pub fn render_tools_hub(explore_links: &[String], lang: &str) -> String {
    let tabs = studio_tabs("tools");
    let line = section_line_pub();
    let body = format!(
        r###"<main id="main" class="subpage-main studio-main tools-main">
  <div id="top"></div>
  <header class="library-hero studio-hero">
    {tabs}
    <h1>Creative Tools Lab.</h1>
    <p>10 interactive browser-native visual tools — WebGL shader gradients, grain/VHS overlays, holographic cards, ASCII art, 3D dot globes, kinetic type, custom cursors, dithering, particles, and private image compression. Zero API keys, zero uploads.</p>
  </header>

  <section class="studio-section section-inset" data-tools-hub>
    <div class="tools-cat-nav" role="tablist" aria-label="Creative tool selector" id="tools-tablist">
      <button type="button" role="tab" class="tool-pill is-active" data-tool-tab="gradients" aria-selected="true">Shader Gradients</button>
      <button type="button" role="tab" class="tool-pill" data-tool-tab="grain" aria-selected="false">Grain &amp; VHS</button>
      <button type="button" role="tab" class="tool-pill" data-tool-tab="holo-card" aria-selected="false">Holo Card</button>
      <button type="button" role="tab" class="tool-pill" data-tool-tab="ascii" aria-selected="false">ASCII Studio</button>
      <button type="button" role="tab" class="tool-pill" data-tool-tab="dot-globe" aria-selected="false">Dot Globe</button>
      <button type="button" role="tab" class="tool-pill" data-tool-tab="text-anim" aria-selected="false">Text Animations</button>
      <button type="button" role="tab" class="tool-pill" data-tool-tab="cursors" aria-selected="false">Custom Cursors</button>
      <button type="button" role="tab" class="tool-pill" data-tool-tab="dither" aria-selected="false">Halftone &amp; Dither</button>
      <button type="button" role="tab" class="tool-pill" data-tool-tab="particles" aria-selected="false">Particle Forms</button>
      <button type="button" role="tab" class="tool-pill" data-tool-tab="compressor" aria-selected="false">Image Compressor</button>
    </div>

    <p class="detail-status tools-status" id="tools-status" role="status" aria-live="polite"></p>

    <!-- 1. SHADER GRADIENTS -->
    <div class="tool-pane" data-tool-pane="gradients">
      <div class="tool-workbench">
        <div class="tool-stage shader-stage">
          <canvas id="grad-canvas" width="960" height="540" aria-label="Interactive WebGL shader gradient preview"></canvas>
          <span class="stage-badge" id="grad-renderer-badge">WebGL Shader</span>
        </div>
        <aside class="studio-panel tool-controls">
          <h2>Shader Gradients</h2>
          <p class="studio-muted">Pointer-interactive animated mesh gradients drawn live in WebGL.</p>
          <div class="studio-field">
            <label for="grad-preset">Palette Preset</label>
            <select id="grad-preset" class="pill-select full-select"></select>
          </div>
          <div class="studio-field"><label>Speed <span id="grad-speed-val">1.0×</span></label><input id="grad-speed" type="range" min="0.1" max="3.0" step="0.1" value="1.0" /></div>
          <div class="studio-field"><label>Warp Intensity <span id="grad-warp-val">1.6</span></label><input id="grad-warp" type="range" min="0.2" max="4.0" step="0.1" value="1.6" /></div>
          <div class="studio-field"><label>Scale <span id="grad-scale-val">2.4</span></label><input id="grad-scale" type="range" min="0.8" max="6.0" step="0.1" value="2.4" /></div>
          <div class="studio-field"><label>Film Grain <span id="grad-grain-val">0.06</span></label><input id="grad-grain" type="range" min="0" max="0.25" step="0.01" value="0.06" /></div>
          <div class="tool-check-row">
            <label class="inline-check"><input id="grad-pointer" type="checkbox" checked /> Pointer ripple</label>
            <button type="button" class="chip-btn" id="grad-pause" aria-pressed="false">Pause</button>
          </div>
          <div class="tool-export-stack">
            <button type="button" class="button white small full" id="grad-copy-prompt">Copy AI Prompt</button>
            <div class="tool-btn-row">
              <button type="button" class="button secondary small full" id="grad-copy-css">Copy CSS</button>
              <button type="button" class="button secondary small full" id="grad-copy-glsl">Copy GLSL</button>
            </div>
          </div>
        </aside>
      </div>
    </div>

    <!-- 2. GRAIN & VHS OVERLAYS -->
    <div class="tool-pane" data-tool-pane="grain" hidden>
      <div class="tool-workbench">
        <div class="tool-stage grain-stage" id="grain-stage">
          <div class="grain-backdrop"><span>VANTYX</span><small>Film &amp; CRT Texture Stage</small></div>
          <canvas id="grain-canvas" width="512" height="512" aria-label="Animated film grain and VHS overlay preview"></canvas>
        </div>
        <aside class="studio-panel tool-controls">
          <h2>Grain &amp; VHS Overlays</h2>
          <p class="studio-muted">Seamless noise tiles, scanlines, CRT glow &amp; film burn overlays.</p>
          <div class="studio-field">
            <label for="grain-mode">Overlay Style</label>
            <select id="grain-mode" class="pill-select full-select">
              <option value="film">Animated Film Grain</option>
              <option value="static">Analog TV Static</option>
              <option value="vhs">VHS Tracking &amp; Scanlines</option>
              <option value="crt">CRT Phosphor Grille</option>
              <option value="burn">Warm Film Burn</option>
              <option value="dust">Vintage Dust &amp; Specks</option>
            </select>
          </div>
          <div class="studio-field"><label>Intensity <span id="grain-int-val">0.42</span></label><input id="grain-int" type="range" min="0.05" max="1" step="0.02" value="0.42" /></div>
          <div class="studio-field"><label>Grain Size <span id="grain-size-val">1px</span></label><input id="grain-size" type="range" min="1" max="6" step="1" value="1" /></div>
          <div class="studio-field">
            <label for="grain-blend">Blend Mode</label>
            <select id="grain-blend" class="pill-select full-select">
              <option value="overlay">overlay</option>
              <option value="screen">screen</option>
              <option value="soft-light">soft-light</option>
              <option value="normal">normal</option>
            </select>
          </div>
          <div class="studio-field">
            <label for="grain-tint">Tint Color</label>
            <div class="color-pair"><input id="grain-tint-pick" type="color" value="#9bff59" /><input id="grain-tint" type="text" value="#9bff59" maxlength="7" /></div>
          </div>
          <div class="tool-export-stack">
            <button type="button" class="button white small full" id="grain-dl-png">Download PNG Tile</button>
            <div class="tool-btn-row">
              <button type="button" class="button secondary small full" id="grain-copy-css">Copy CSS</button>
              <button type="button" class="button secondary small full" id="grain-copy-prompt">Copy Prompt</button>
            </div>
          </div>
        </aside>
      </div>
    </div>

    <!-- 3. HOLO CARD -->
    <div class="tool-pane" data-tool-pane="holo-card" hidden>
      <div class="tool-workbench">
        <div class="tool-stage holo-stage" id="holo-stage">
          <div class="holo-card" id="holo-card-el" data-foil="prismatic">
            <div class="holo-card-bg"></div>
            <div class="holo-foil-layer"></div>
            <div class="holo-glare-layer"></div>
            <div class="holo-card-content">
              <div class="holo-card-top"><span id="holo-out-badge">FOUNDER EDITION</span><span id="holo-out-num">#001</span></div>
              <div class="holo-card-emblem" aria-hidden="true">
                <svg width="42" height="48" viewBox="0 0 32 36" fill="none"><path d="M16 1 30 10 26 29 16 35 3 26 2 10Z" fill="#f2f2f2"/><path d="m16 1-5 15 5 19 4-19Z" fill="#5c5c5c"/><path d="M2 10 11 16 16 1ZM20 16 30 10 26 29Z" fill="#a3a3a3"/></svg>
              </div>
              <div class="holo-card-bottom">
                <small id="holo-out-kind">MEMBERSHIP</small>
                <h3 id="holo-out-title">Vantyx Obsidian</h3>
                <p id="holo-out-sub">Move cursor to tilt &amp; catch prismatic foil light.</p>
              </div>
            </div>
          </div>
        </div>
        <aside class="studio-panel tool-controls">
          <h2>Holo Card Maker</h2>
          <p class="studio-muted">Interactive 3D tilt holographic foil cards — trading, pricing, tickets &amp; badges.</p>
          <div class="studio-field">
            <label for="holo-foil">Foil Finish (10 styles)</label>
            <select id="holo-foil" class="pill-select full-select">
              <option value="prismatic">Prismatic Rainbow</option>
              <option value="chrome">Obsidian Chrome</option>
              <option value="emerald">Cyber Emerald</option>
              <option value="gold">Gold Bullion</option>
              <option value="aurora">Aurora Glass</option>
              <option value="rose">Rose Quartz</option>
              <option value="arctic">Arctic Pearl</option>
              <option value="plasma">Plasma Violet</option>
              <option value="copper">Sunset Copper</option>
              <option value="monolith">Monolith Silver</option>
            </select>
          </div>
          <div class="studio-field">
            <label for="holo-kind">Card Type</label>
            <select id="holo-kind" class="pill-select full-select">
              <option value="MEMBERSHIP">Membership Pass</option>
              <option value="TRADING CARD">Trading Card</option>
              <option value="PRO TIER">Pricing Tier</option>
              <option value="VIP TICKET">Event Ticket</option>
              <option value="CREATOR BADGE">Creator Badge</option>
            </select>
          </div>
          <div class="studio-field"><label for="holo-title">Title</label><input id="holo-title" type="text" value="Vantyx Obsidian" maxlength="36" /></div>
          <div class="studio-field"><label for="holo-sub">Subtitle</label><input id="holo-sub" type="text" value="Move cursor to tilt & catch prismatic foil light." maxlength="80" /></div>
          <div class="studio-row-2 holo-row-badge">
            <div class="studio-field"><label for="holo-badge">Badge</label><input id="holo-badge" type="text" value="FOUNDER EDITION" maxlength="22" /></div>
            <div class="studio-field"><label for="holo-num">Number / Price</label><input id="holo-num" type="text" value="#001" maxlength="12" /></div>
          </div>
          <div class="studio-field"><label>Foil Intensity <span id="holo-shine-val">0.80</span></label><input id="holo-shine" type="range" min="0.2" max="1" step="0.05" value="0.80" /></div>
          <div class="tool-export-stack">
            <button type="button" class="button white small full" id="holo-copy-prompt">Copy AI Prompt</button>
            <button type="button" class="button secondary small full" id="holo-copy-css">Copy CSS</button>
          </div>
        </aside>
      </div>
    </div>

    <!-- 4. ASCII STUDIO -->
    <div class="tool-pane" data-tool-pane="ascii" hidden>
      <div class="tool-workbench">
        <div class="tool-stage ascii-stage">
          <pre id="ascii-output" class="ascii-output" aria-label="ASCII art output"></pre>
        </div>
        <aside class="studio-panel tool-controls">
          <h2>ASCII Art Studio</h2>
          <p class="studio-muted">Turn any photo or live text into crisp ASCII art with color modes.</p>
          <div class="studio-field"><label for="ascii-text">Source Text (when no image uploaded)</label><input id="ascii-text" type="text" value="VANTYX" maxlength="18" /></div>
          <div class="studio-field"><label for="ascii-file">Or Upload Image (stays local)</label><input id="ascii-file" type="file" accept="image/png,image/jpeg,image/webp" class="file-input" /></div>
          <div class="studio-field">
            <label for="ascii-ramp">Character Ramp</label>
            <select id="ascii-ramp" class="pill-select full-select">
              <option value="@%#*+=-:. ">Classic Dense (@%#*+=-:.)</option>
              <option value="█▓▒░ ">Block Shades (█▓▒░)</option>
              <option value="#+=-. ">Minimal (#+=-.)</option>
              <option value="01 ">Binary Matrix (01)</option>
            </select>
          </div>
          <div class="studio-field">
            <label for="ascii-color">Color Mode</label>
            <select id="ascii-color" class="pill-select full-select">
              <option value="lime">Neon Lime</option>
              <option value="mono">Crisp Monochrome</option>
              <option value="amber">Amber CRT</option>
              <option value="cyan">Arctic Cyan</option>
            </select>
          </div>
          <div class="studio-field"><label>Grid Width <span id="ascii-cols-val">68</span></label><input id="ascii-cols" type="range" min="32" max="110" step="4" value="68" /></div>
          <div class="studio-field"><label>Contrast <span id="ascii-con-val">1.2</span></label><input id="ascii-con" type="range" min="0.5" max="2.5" step="0.1" value="1.2" /></div>
          <label class="inline-check"><input id="ascii-invert" type="checkbox" /> Invert brightness</label>
          <div class="tool-export-stack">
            <button type="button" class="button white small full" id="ascii-copy-text">Copy ASCII Text</button>
            <div class="tool-btn-row">
              <button type="button" class="button secondary small full" id="ascii-dl-png">Download PNG</button>
              <button type="button" class="button secondary small full" id="ascii-copy-prompt">Copy Prompt</button>
            </div>
          </div>
        </aside>
      </div>
    </div>

    <!-- 5. DOT GLOBE -->
    <div class="tool-pane" data-tool-pane="dot-globe" hidden>
      <div class="tool-workbench">
        <div class="tool-stage globe-stage">
          <canvas id="globe-canvas" width="760" height="560" aria-label="Interactive 3D dotted Earth globe — drag to spin"></canvas>
          <span class="stage-badge">Drag to spin</span>
        </div>
        <aside class="studio-panel tool-controls">
          <h2>Dot Globe Maker</h2>
          <p class="studio-muted">Interactive 3D dotted Earth globe with continent silhouettes &amp; SVG export.</p>
          <div class="studio-field">
            <label for="globe-mode">Render Style</label>
            <select id="globe-mode" class="pill-select full-select">
              <option value="dots">Dotted Matrix</option>
              <option value="glyphs">Terminal Glyphs</option>
              <option value="sphere">Shaded Rim + Dots</option>
            </select>
          </div>
          <div class="studio-field"><label>Dot Density <span id="globe-count-val">900</span></label><input id="globe-count" type="range" min="300" max="1500" step="100" value="900" /></div>
          <div class="studio-field"><label>Dot Size <span id="globe-size-val">2.4</span></label><input id="globe-size" type="range" min="1.0" max="4.8" step="0.2" value="2.4" /></div>
          <div class="studio-field"><label>Spin Speed <span id="globe-speed-val">0.4</span></label><input id="globe-speed" type="range" min="0" max="1.6" step="0.1" value="0.4" /></div>
          <div class="studio-field">
            <label for="globe-color">Accent Color</label>
            <div class="color-pair"><input id="globe-color-pick" type="color" value="#9bff59" /><input id="globe-color" type="text" value="#9bff59" maxlength="7" /></div>
          </div>
          <div class="tool-export-stack">
            <button type="button" class="button white small full" id="globe-dl-svg">Export SVG</button>
            <div class="tool-btn-row">
              <button type="button" class="button secondary small full" id="globe-dl-png">Export PNG</button>
              <button type="button" class="button secondary small full" id="globe-copy-prompt">Copy Prompt</button>
            </div>
          </div>
        </aside>
      </div>
    </div>

    <!-- 6. TEXT ANIMATIONS -->
    <div class="tool-pane" data-tool-pane="text-anim" hidden>
      <div class="tool-workbench">
        <div class="tool-stage type-stage">
          <div id="ta-preview" class="ta-preview" aria-live="polite">Design moves with intent.</div>
        </div>
        <aside class="studio-panel tool-controls">
          <h2>Kinetic Text Animations</h2>
          <p class="studio-muted">Preview spring &amp; reveal presets on your own headline copy.</p>
          <div class="studio-field"><label for="ta-text">Headline Text</label><input id="ta-text" type="text" value="Design moves with intent." maxlength="64" /></div>
          <div class="studio-field">
            <label for="ta-preset">Animation Preset</label>
            <select id="ta-preset" class="pill-select full-select">
              <option value="rise">Split Rise</option>
              <option value="blur">Blur Reveal</option>
              <option value="wave">Wave Bounce</option>
              <option value="pop">Elastic Pop</option>
              <option value="track">Tracking Expand</option>
              <option value="flip">Flip 3D</option>
              <option value="mask">Slide Mask</option>
              <option value="scramble">Scramble Decode</option>
            </select>
          </div>
          <div class="studio-field"><label>Speed <span id="ta-dur-val">650ms</span></label><input id="ta-dur" type="range" min="250" max="1400" step="50" value="650" /></div>
          <div class="studio-field"><label>Stagger <span id="ta-stag-val">40ms</span></label><input id="ta-stag" type="range" min="10" max="120" step="10" value="40" /></div>
          <div class="studio-field"><label>Font Size <span id="ta-size-val">54px</span></label><input id="ta-size" type="range" min="24" max="86" step="2" value="54" /></div>
          <div class="tool-export-stack">
            <button type="button" class="button white small full" id="ta-replay">Replay Animation</button>
            <div class="tool-btn-row">
              <button type="button" class="button secondary small full" id="ta-copy-code">Copy CSS/JS</button>
              <button type="button" class="button secondary small full" id="ta-copy-prompt">Copy Prompt</button>
            </div>
          </div>
        </aside>
      </div>
    </div>

    <!-- 7. CUSTOM CURSORS -->
    <div class="tool-pane" data-tool-pane="cursors" hidden>
      <div class="tool-workbench">
        <div class="tool-stage cursor-stage" id="cursor-stage">
          <div class="cursor-demo-targets">
            <button type="button" class="cursor-magnet-btn" data-cursor-label="EXPLORE">Hover me</button>
            <button type="button" class="cursor-magnet-btn" data-cursor-label="VIEW">Magnetic Target</button>
            <button type="button" class="cursor-magnet-btn" data-cursor-label="PLAY">Preview Action</button>
          </div>
          <p class="cursor-hint">Move your pointer inside this stage to test the live cursor effect.</p>
          <canvas id="cursor-canvas" width="900" height="520" aria-hidden="true"></canvas>
        </div>
        <aside class="studio-panel tool-controls">
          <h2>Custom Cursors</h2>
          <p class="studio-muted">Design animated cursor trails, magnetic rings, velocity squish &amp; spotlight auras.</p>
          <div class="studio-field">
            <label for="cur-effect">Cursor Effect</label>
            <select id="cur-effect" class="pill-select full-select">
              <option value="ring">Soft Trailing Ring</option>
              <option value="magnetic">Magnetic Label Pill</option>
              <option value="squish">Velocity Squish Orb</option>
              <option value="spark">Spark Particle Trail</option>
              <option value="spotlight">Spotlight Aura</option>
              <option value="crosshair">Crosshair HUD</option>
              <option value="blob">Liquid Blob Chain</option>
              <option value="lens">Inverted Ring Lens</option>
            </select>
          </div>
          <div class="studio-field"><label>Size <span id="cur-size-val">26px</span></label><input id="cur-size" type="range" min="12" max="72" step="2" value="26" /></div>
          <div class="studio-field"><label>Smoothness / Lag <span id="cur-lag-val">0.18</span></label><input id="cur-lag" type="range" min="0.06" max="0.45" step="0.02" value="0.18" /></div>
          <div class="studio-field">
            <label for="cur-color">Color</label>
            <div class="color-pair"><input id="cur-color-pick" type="color" value="#9bff59" /><input id="cur-color" type="text" value="#9bff59" maxlength="7" /></div>
          </div>
          <div class="tool-export-stack">
            <button type="button" class="button white small full" id="cur-copy-prompt">Copy AI Prompt</button>
            <button type="button" class="button secondary small full" id="cur-copy-code">Copy JS/CSS</button>
          </div>
        </aside>
      </div>
    </div>

    <!-- 8. HALFTONE & DITHER ART -->
    <div class="tool-pane" data-tool-pane="dither" hidden>
      <div class="tool-workbench">
        <div class="tool-stage dither-stage">
          <canvas id="dither-canvas" width="640" height="440" aria-label="Halftone and dither art output"></canvas>
        </div>
        <aside class="studio-panel tool-controls">
          <h2>Halftone &amp; Dither Art</h2>
          <p class="studio-muted">Real Bayer, Floyd-Steinberg, Atkinson, halftone dot &amp; engraving filters.</p>
          <div class="studio-field"><label for="dith-file">Upload Image (optional — demo sphere active)</label><input id="dith-file" type="file" accept="image/png,image/jpeg,image/webp" class="file-input" /></div>
          <div class="studio-field">
            <label for="dith-algo">Algorithm</label>
            <select id="dith-algo" class="pill-select full-select">
              <option value="bayer">Bayer 4×4 Ordered</option>
              <option value="floyd">Floyd-Steinberg Diffusion</option>
              <option value="atkinson">Atkinson Retro Mac</option>
              <option value="halftone">Halftone Dot Grid</option>
              <option value="lines">Horizontal Line Engraving</option>
            </select>
          </div>
          <div class="studio-field">
            <label for="dith-palette">Palette</label>
            <select id="dith-palette" class="pill-select full-select">
              <option value="lime">Obsidian + Lime</option>
              <option value="bw">Newspaper Black/White</option>
              <option value="gameboy">Classic GameBoy Green</option>
              <option value="cyber">Cyberpunk Magenta</option>
              <option value="amber">Amber Terminal</option>
              <option value="arctic">Arctic Cyan</option>
            </select>
          </div>
          <div class="studio-field"><label>Cell / Pixel Scale <span id="dith-scale-val">4px</span></label><input id="dith-scale" type="range" min="2" max="12" step="1" value="4" /></div>
          <div class="studio-field"><label>Contrast <span id="dith-con-val">1.15</span></label><input id="dith-con" type="range" min="0.6" max="2.2" step="0.05" value="1.15" /></div>
          <div class="tool-export-stack">
            <button type="button" class="button white small full" id="dith-dl-png">Download PNG</button>
            <button type="button" class="button secondary small full" id="dith-copy-prompt">Copy Prompt</button>
          </div>
        </aside>
      </div>
    </div>

    <!-- 9. PARTICLE FORMS -->
    <div class="tool-pane" data-tool-pane="particles" hidden>
      <div class="tool-workbench">
        <div class="tool-stage particle-stage">
          <canvas id="part-canvas" width="900" height="540" aria-label="Interactive particle forms canvas"></canvas>
          <span class="stage-badge">Move pointer to repel</span>
        </div>
        <aside class="studio-panel tool-controls">
          <h2>Particle Forms</h2>
          <p class="studio-muted">Morphing pointer-reactive particle sculptures with smooth spring physics.</p>
          <div class="studio-field">
            <label for="part-shape">Target Form</label>
            <select id="part-shape" class="pill-select full-select">
              <option value="sphere">3D Sphere</option>
              <option value="torus">Torus Ring</option>
              <option value="galaxy">Galaxy Spiral</option>
              <option value="helix">Double Helix</option>
              <option value="wave">Wave Grid</option>
              <option value="word">Custom Word</option>
            </select>
          </div>
          <div class="studio-field"><label for="part-word">Custom Word (for Word form)</label><input id="part-word" type="text" value="VANTYX" maxlength="10" /></div>
          <div class="studio-field"><label>Count <span id="part-count-val">650</span></label><input id="part-count" type="range" min="200" max="1200" step="50" value="650" /></div>
          <div class="studio-field"><label>Repel Force <span id="part-force-val">1.0</span></label><input id="part-force" type="range" min="0" max="2.5" step="0.1" value="1.0" /></div>
          <div class="studio-field"><label>Point Size <span id="part-size-val">2.2</span></label><input id="part-size" type="range" min="1" max="5" step="0.2" value="2.2" /></div>
          <div class="studio-field">
            <label for="part-color">Color</label>
            <div class="color-pair"><input id="part-color-pick" type="color" value="#9bff59" /><input id="part-color" type="text" value="#9bff59" maxlength="7" /></div>
          </div>
          <div class="tool-export-stack">
            <button type="button" class="button white small full" id="part-dl-png">Download PNG</button>
            <button type="button" class="button secondary small full" id="part-copy-prompt">Copy Prompt</button>
          </div>
        </aside>
      </div>
    </div>

    <!-- 10. IMAGE COMPRESSOR -->
    <div class="tool-pane" data-tool-pane="compressor" hidden>
      <div class="tool-workbench">
        <div class="tool-stage comp-stage">
          <div class="comp-compare">
            <figure><figcaption id="comp-orig-meta">Original: —</figcaption><img id="comp-orig-img" alt="Original preview" hidden /></figure>
            <figure><figcaption id="comp-out-meta">Compressed: —</figcaption><img id="comp-out-img" alt="Compressed preview" hidden /></figure>
          </div>
          <div class="comp-placeholder" id="comp-placeholder">
            <p>Drop a PNG, JPG, or WebP file — or test with our built-in high-res sample.</p>
            <button type="button" class="button secondary small" id="comp-demo-btn">Load Sample Image</button>
          </div>
        </div>
        <aside class="studio-panel tool-controls">
          <h2>Image Compressor</h2>
          <p class="studio-muted">100% private in-browser optimizer. Convert to WebP/JPEG &amp; shrink file sizes locally.</p>
          <div class="studio-field"><label for="comp-file">Select Image</label><input id="comp-file" type="file" accept="image/png,image/jpeg,image/webp" class="file-input" /></div>
          <div class="studio-field">
            <label for="comp-format">Output Format</label>
            <select id="comp-format" class="pill-select full-select">
              <option value="image/webp">WebP (Smallest)</option>
              <option value="image/jpeg">JPEG (Universal)</option>
              <option value="image/png">PNG (Lossless)</option>
            </select>
          </div>
          <div class="studio-field"><label>Quality <span id="comp-qual-val">82%</span></label><input id="comp-qual" type="range" min="10" max="100" step="2" value="82" /></div>
          <div class="studio-field"><label>Max Width <span id="comp-maxw-val">1600px</span></label><input id="comp-maxw" type="range" min="400" max="2400" step="100" value="1600" /></div>
          <div class="comp-savings-pill" id="comp-savings">Waiting for image…</div>
          <div class="tool-export-stack">
            <button type="button" class="button white small full" id="comp-dl-btn" disabled>Download Optimized File</button>
          </div>
        </aside>
      </div>
    </div>
  </section>
  {line}
</main>"###
    );
    render_layout_tools("Creative Tools Lab | Vantyx", explore_links, lang, &body)
}

fn render_layout_tools(title: &str, explore_links: &[String], lang: &str, body: &str) -> String {
    let mut html = render_layout_ext(title, "tools", "", explore_links, lang, false, true, body);
    html = html.replace(
        "</body>",
        r###"  <script src="/static/tools.js?v=1" defer></script>
</body>"###,
    );
    html
}

/// Embedded pure-Rust JS powering all 10 interactive tools at `/static/tools.js`.
pub const TOOLS_JS: &str = r####"(() => {
  const hub = document.querySelector("[data-tools-hub]");
  if (!hub) return;

  const statusEl = document.getElementById("tools-status");
  const setStatus = (msg) => { if (statusEl) statusEl.textContent = msg; };
  const copyText = async (txt, msg) => {
    try {
      await navigator.clipboard.writeText(txt);
      setStatus(msg || "Copied to clipboard!");
    } catch {
      setStatus("Clipboard blocked — please copy manually.");
    }
  };
  const downloadBlob = (blob, name) => {
    const u = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = u; a.download = name;
    document.body.appendChild(a); a.click(); a.remove();
    setTimeout(() => URL.revokeObjectURL(u), 1000);
  };
  const downloadCanvas = (canvas, name) => {
    canvas.toBlob((b) => b && downloadBlob(b, name), "image/png");
  };
  const hexRgb = (hex) => {
    const m = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex || "#9bff59");
    return m ? [parseInt(m[1], 16), parseInt(m[2], 16), parseInt(m[3], 16)] : [155, 255, 89];
  };
  const bindColor = (pick, text, cb) => {
    pick?.addEventListener("input", () => { text.value = pick.value; cb?.(); });
    text?.addEventListener("input", () => { if (/^#[0-9a-f]{6}$/i.test(text.value)) { pick.value = text.value; cb?.(); } });
  };

  // --- Tabs & URL Hash Routing ---
  let activeTool = "gradients";
  const inited = new Set();
  const tabBtns = Array.from(document.querySelectorAll("[data-tool-tab]"));
  const panes = Array.from(document.querySelectorAll("[data-tool-pane]"));

  const initMap = {};
  function switchTool(name, pushHash = true) {
    if (!panes.some((p) => p.getAttribute("data-tool-pane") === name)) name = "gradients";
    activeTool = name;
    tabBtns.forEach((b) => {
      const on = b.getAttribute("data-tool-tab") === name;
      b.classList.toggle("is-active", on);
      b.setAttribute("aria-selected", String(on));
    });
    panes.forEach((p) => (p.hidden = p.getAttribute("data-tool-pane") !== name));
    setStatus("");
    if (pushHash && location.hash !== "#" + name) history.replaceState(null, "", "#" + name);
    if (!inited.has(name) && initMap[name]) {
      inited.add(name);
      initMap[name]();
    }
  }
  tabBtns.forEach((b) => b.addEventListener("click", () => switchTool(b.getAttribute("data-tool-tab"))));
  window.addEventListener("hashchange", () => {
    const h = location.hash.replace(/^#/, "");
    if (h) switchTool(h, false);
  });

  // =========================================================
  // 1. SHADER GRADIENTS (WebGL 1.0 + Canvas2D fallback)
  // =========================================================
  initMap["gradients"] = () => {
    const canvas = document.getElementById("grad-canvas");
    const badge = document.getElementById("grad-renderer-badge");
    const presetSel = document.getElementById("grad-preset");
    const speedIn = document.getElementById("grad-speed");
    const warpIn = document.getElementById("grad-warp");
    const scaleIn = document.getElementById("grad-scale");
    const grainIn = document.getElementById("grad-grain");
    const ptrChk = document.getElementById("grad-pointer");
    const pauseBtn = document.getElementById("grad-pause");

    const palettes = [
      { id: "obsidian-aurora", name: "Obsidian Aurora", c: ["#050506", "#16351a", "#9bff59", "#0b1a12"] },
      { id: "prismatic-silk", name: "Prismatic Silk", c: ["#0a0514", "#4b1f8c", "#ff5db1", "#38bdf8"] },
      { id: "abyssal-cyan", name: "Abyssal Cyan", c: ["#030712", "#0f3a60", "#38bdf8", "#071828"] },
      { id: "molten-amber", name: "Molten Amber", c: ["#0d0502", "#591d06", "#f59e0b", "#1f0902"] },
      { id: "rose-quartz", name: "Rose Quartz", c: ["#12050c", "#68193d", "#fb7185", "#290d1b"] },
      { id: "cyber-violet", name: "Cyber Violet", c: ["#080312", "#3b0f7a", "#c084fc", "#120626"] },
      { id: "emerald-glass", name: "Emerald Glass", c: ["#020b08", "#0d4f38", "#34d399", "#072118"] },
      { id: "nordic-mist", name: "Nordic Mist", c: ["#070b10", "#223447", "#94a3b8", "#101922"] },
      { id: "solar-flare", name: "Solar Flare", c: ["#090204", "#7f1d1d", "#fb923c", "#facc15"] },
      { id: "arctic-chrome", name: "Arctic Chrome", c: ["#050608", "#27272a", "#e4e4e7", "#0f172a"] },
      { id: "bioluminescent", name: "Bioluminescent Bay", c: ["#020611", "#0c4a6e", "#2dd4bf", "#042f2e"] },
      { id: "velvet-indigo", name: "Velvet Indigo", c: ["#050514", "#1e1b4b", "#818cf8", "#312e81"] },
    ];
    presetSel.innerHTML = palettes.map((p) => `<option value="${p.id}">${p.name}</option>`).join("");
    let cur = palettes[0], paused = false, t = 0, lastTs = 0, mx = 0.5, my = 0.5;
    presetSel.addEventListener("change", () => { cur = palettes.find((p) => p.id === presetSel.value) || palettes[0]; });
    pauseBtn.addEventListener("click", () => {
      paused = !paused;
      pauseBtn.setAttribute("aria-pressed", String(paused));
      pauseBtn.textContent = paused ? "Play" : "Pause";
    });
    canvas.addEventListener("pointermove", (e) => {
      const r = canvas.getBoundingClientRect();
      mx = (e.clientX - r.left) / r.width;
      my = 1 - (e.clientY - r.top) / r.height;
    });

    const fragSrc = `
      precision mediump float;
      uniform vec2 u_res; uniform vec2 u_mouse; uniform float u_time;
      uniform float u_warp; uniform float u_scale; uniform float u_grain; uniform float u_ptr;
      uniform vec3 u_c0; uniform vec3 u_c1; uniform vec3 u_c2; uniform vec3 u_c3;
      float hash(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123); }
      float noise(vec2 p){
        vec2 i = floor(p), f = fract(p);
        vec2 u = f*f*(3.0-2.0*f);
        return mix(mix(hash(i), hash(i+vec2(1.,0.)), u.x), mix(hash(i+vec2(0.,1.)), hash(i+vec2(1.,1.)), u.x), u.y);
      }
      float fbm(vec2 p){
        float v = 0., a = .5;
        for(int i=0;i<4;i++){ v += a*noise(p); p *= 2.02; a *= .5; }
        return v;
      }
      void main(){
        vec2 uv = gl_FragCoord.xy / u_res;
        vec2 p = uv * u_scale;
        if (u_ptr > 0.5) {
          vec2 d = uv - u_mouse;
          p += d * exp(-dot(d,d)*5.5) * 0.9;
        }
        float q = fbm(p + vec2(u_time*0.22, u_time*0.14));
        float r = fbm(p + u_warp*vec2(q) + vec2(-u_time*0.18, u_time*0.21));
        vec3 col = mix(u_c0, u_c1, smoothstep(0.1, 0.75, q));
        col = mix(col, u_c2, smoothstep(0.35, 0.9, r));
        col = mix(col, u_c3, smoothstep(0.65, 1.0, q*r*1.6));
        col += (hash(gl_FragCoord.xy + fract(u_time)*100.0) - 0.5) * u_grain;
        gl_FragColor = vec4(col, 1.0);
      }`;
    const vertSrc = `attribute vec2 a_pos; void main(){ gl_Position = vec4(a_pos,0.,1.); }`;
    const gl = canvas.getContext("webgl", { preserveDrawingBuffer: true });
    const hex3 = (h) => hexRgb(h).map((v) => v / 255);

    let prog = null, loc = null;
    if (gl) {
      const sh = (type, src) => {
        const s = gl.createShader(type); gl.shaderSource(s, src); gl.compileShader(s);
        return gl.getShaderParameter(s, gl.COMPILE_STATUS) ? s : null;
      };
      const vs = sh(gl.VERTEX_SHADER, vertSrc), fs = sh(gl.FRAGMENT_SHADER, fragSrc);
      if (vs && fs) {
        prog = gl.createProgram(); gl.attachShader(prog, vs); gl.attachShader(prog, fs); gl.linkProgram(prog);
        if (gl.getProgramParameter(prog, gl.LINK_STATUS)) {
          gl.useProgram(prog);
          const buf = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, buf);
          gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1,-1, 1,-1, -1,1, 1,1]), gl.STATIC_DRAW);
          const a = gl.getAttribLocation(prog, "a_pos"); gl.enableVertexAttribArray(a); gl.vertexAttribPointer(a, 2, gl.FLOAT, false, 0, 0);
          loc = {};
          ["u_res","u_mouse","u_time","u_warp","u_scale","u_grain","u_ptr","u_c0","u_c1","u_c2","u_c3"].forEach((k) => (loc[k] = gl.getUniformLocation(prog, k)));
        } else prog = null;
      }
    }
    const ctx2 = !prog ? canvas.getContext("2d") : null;
    if (!prog && badge) badge.textContent = "Smooth Mesh Gradient";

    function frame(ts) {
      const dt = lastTs ? Math.min(0.05, (ts - lastTs) / 1000) : 0.016;
      lastTs = ts;
      if (activeTool === "gradients") {
        if (!paused) t += dt * Number(speedIn.value);
        document.getElementById("grad-speed-val").textContent = `${Number(speedIn.value).toFixed(1)}×`;
        document.getElementById("grad-warp-val").textContent = Number(warpIn.value).toFixed(1);
        document.getElementById("grad-scale-val").textContent = Number(scaleIn.value).toFixed(1);
        document.getElementById("grad-grain-val").textContent = Number(grainIn.value).toFixed(2);
        if (prog && gl) {
          gl.viewport(0, 0, canvas.width, canvas.height);
          gl.uniform2f(loc.u_res, canvas.width, canvas.height);
          gl.uniform2f(loc.u_mouse, mx, my);
          gl.uniform1f(loc.u_time, t);
          gl.uniform1f(loc.u_warp, Number(warpIn.value));
          gl.uniform1f(loc.u_scale, Number(scaleIn.value));
          gl.uniform1f(loc.u_grain, Number(grainIn.value));
          gl.uniform1f(loc.u_ptr, ptrChk.checked ? 1 : 0);
          cur.c.forEach((h, i) => gl.uniform3fv(loc["u_c" + i], hex3(h)));
          gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        } else if (ctx2) {
          const g = ctx2.createLinearGradient(0, 0, canvas.width, canvas.height);
          cur.c.forEach((h, i) => g.addColorStop(i / 3, h));
          ctx2.fillStyle = g; ctx2.fillRect(0, 0, canvas.width, canvas.height);
          const ox = (0.5 + 0.3 * Math.sin(t * 0.7)) * canvas.width;
          const oy = (0.5 + 0.3 * Math.cos(t * 0.5)) * canvas.height;
          const rg = ctx2.createRadialGradient(ox, oy, 20, ox, oy, canvas.width * 0.55);
          rg.addColorStop(0, cur.c[2] + "aa"); rg.addColorStop(1, "transparent");
          ctx2.fillStyle = rg; ctx2.fillRect(0, 0, canvas.width, canvas.height);
        }
      }
      requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);

    document.getElementById("grad-copy-css").addEventListener("click", () => {
      copyText(`background: radial-gradient(at 20% 25%, ${cur.c[2]}55 0, transparent 55%), radial-gradient(at 80% 75%, ${cur.c[1]}99 0, transparent 60%), linear-gradient(135deg, ${cur.c[0]}, ${cur.c[3]});`, `Copied CSS for ${cur.name}!`);
    });
    document.getElementById("grad-copy-glsl").addEventListener("click", () => copyText(fragSrc.trim(), "Copied GLSL fragment shader!"));
    document.getElementById("grad-copy-prompt").addEventListener("click", () => {
      copyText(`Build a full-bleed pointer-interactive WebGL fragment shader background using the "${cur.name}" palette (${cur.c.join(", ")}), speed ${speedIn.value}x, domain warp ${warpIn.value}, scale ${scaleIn.value}, subtle film grain ${grainIn.value}, smooth pointer ripple distortion, and prefers-reduced-motion fallback.`, `Copied prompt for ${cur.name}!`);
    });
  };

  // =========================================================
  // 2. GRAIN & VHS OVERLAYS
  // =========================================================
  initMap["grain"] = () => {
    const canvas = document.getElementById("grain-canvas");
    const ctx = canvas.getContext("2d");
    const modeSel = document.getElementById("grain-mode");
    const intIn = document.getElementById("grain-int");
    const sizeIn = document.getElementById("grain-size");
    const blendSel = document.getElementById("grain-blend");
    const tintIn = document.getElementById("grain-tint");
    const tintPick = document.getElementById("grain-tint-pick");
    bindColor(tintPick, tintIn);

    let tick = 0;
    function render() {
      if (activeTool === "grain") {
        tick++;
        const w = canvas.width, h = canvas.height;
        const mode = modeSel.value;
        const alpha = Number(intIn.value);
        const step = Number(sizeIn.value);
        document.getElementById("grain-int-val").textContent = alpha.toFixed(2);
        document.getElementById("grain-size-val").textContent = `${step}px`;
        canvas.style.mixBlendMode = blendSel.value;
        ctx.clearRect(0, 0, w, h);
        const rgb = hexRgb(tintIn.value);

        if (mode === "film" || mode === "static") {
          const img = ctx.createImageData(w, h);
          const d = img.data;
          for (let y = 0; y < h; y += step) {
            for (let x = 0; x < w; x += step) {
              const v = Math.random() * 255;
              const isCol = mode === "film" && Math.random() > 0.85;
              for (let dy = 0; dy < step && y + dy < h; dy++) {
                for (let dx = 0; dx < step && x + dx < w; dx++) {
                  const i = ((y + dy) * w + (x + dx)) * 4;
                  d[i] = isCol ? rgb[0] : v; d[i+1] = isCol ? rgb[1] : v; d[i+2] = isCol ? rgb[2] : v;
                  d[i+3] = Math.round((mode === "static" ? 255 : Math.random() * 210) * alpha);
                }
              }
            }
          }
          ctx.putImageData(img, 0, 0);
        } else if (mode === "vhs" || mode === "crt") {
          ctx.fillStyle = `rgba(0,0,0,${(alpha * 0.45).toFixed(2)})`;
          for (let y = 0; y < h; y += Math.max(3, step * 2)) ctx.fillRect(0, y, w, step);
          if (mode === "vhs") {
            const bandY = (tick * 4) % h;
            const g = ctx.createLinearGradient(0, bandY - 24, 0, bandY + 24);
            g.addColorStop(0, "transparent");
            g.addColorStop(0.5, `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${(alpha * 0.55).toFixed(2)})`);
            g.addColorStop(1, "transparent");
            ctx.fillStyle = g; ctx.fillRect(0, bandY - 24, w, 48);
          } else {
            ctx.strokeStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${(alpha * 0.25).toFixed(2)})`;
            for (let x = 0; x < w; x += Math.max(4, step * 3)) { ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, h); ctx.stroke(); }
          }
        } else if (mode === "burn") {
          const cx = w * (0.2 + 0.6 * (0.5 + 0.5 * Math.sin(tick * 0.02)));
          const g = ctx.createRadialGradient(cx, h * 0.35, 10, cx, h * 0.35, w * 0.55);
          g.addColorStop(0, `rgba(255,140,40,${alpha})`);
          g.addColorStop(0.5, `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${(alpha * 0.45).toFixed(2)})`);
          g.addColorStop(1, "transparent");
          ctx.fillStyle = g; ctx.fillRect(0, 0, w, h);
        } else if (mode === "dust") {
          ctx.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${alpha})`;
          for (let k = 0; k < 140; k++) {
            const x = Math.random() * w, y = Math.random() * h;
            const r = Math.random() * step * 1.4;
            ctx.beginPath(); ctx.arc(x, y, r, 0, Math.PI * 2); ctx.fill();
          }
        }
      }
      setTimeout(() => requestAnimationFrame(render), 85);
    }
    requestAnimationFrame(render);

    document.getElementById("grain-dl-png").addEventListener("click", () => { downloadCanvas(canvas, `vantyx-${modeSel.value}-tile.png`); setStatus("Exported PNG overlay tile!"); });
    document.getElementById("grain-copy-css").addEventListener("click", () => {
      copyText(`.vx-overlay {\n  position: fixed; inset: 0; pointer-events: none; z-index: 50;\n  background-image: url("vantyx-${modeSel.value}-tile.png");\n  opacity: ${intIn.value}; mix-blend-mode: ${blendSel.value};\n}`, "Copied overlay CSS!");
    });
    document.getElementById("grain-copy-prompt").addEventListener("click", () => {
      copyText(`Add a non-blocking fixed "${modeSel.value}" texture overlay layer with intensity ${intIn.value}, size ${sizeIn.value}px, tint ${tintIn.value}, CSS mix-blend-mode: ${blendSel.value}, and static fallback under prefers-reduced-motion.`, "Copied overlay prompt!");
    });
  };

  // =========================================================
  // 3. HOLO CARD (3D Perspective + 10 Foil Finishes)
  // =========================================================
  initMap["holo-card"] = () => {
    const stage = document.getElementById("holo-stage");
    const card = document.getElementById("holo-card-el");
    const foilSel = document.getElementById("holo-foil");
    const kindSel = document.getElementById("holo-kind");
    const titleIn = document.getElementById("holo-title");
    const subIn = document.getElementById("holo-sub");
    const badgeIn = document.getElementById("holo-badge");
    const numIn = document.getElementById("holo-num");
    const shineIn = document.getElementById("holo-shine");

    const sync = () => {
      card.dataset.foil = foilSel.value;
      card.style.setProperty("--foil-op", shineIn.value);
      document.getElementById("holo-shine-val").textContent = Number(shineIn.value).toFixed(2);
      document.getElementById("holo-out-kind").textContent = kindSel.value;
      document.getElementById("holo-out-title").textContent = titleIn.value || "Vantyx";
      document.getElementById("holo-out-sub").textContent = subIn.value;
      document.getElementById("holo-out-badge").textContent = badgeIn.value;
      document.getElementById("holo-out-num").textContent = numIn.value;
    };
    [foilSel, kindSel, titleIn, subIn, badgeIn, numIn, shineIn].forEach((el) => el.addEventListener("input", sync));
    stage.addEventListener("pointermove", (e) => {
      const r = card.getBoundingClientRect();
      const px = (e.clientX - r.left) / r.width;
      const py = (e.clientY - r.top) / r.height;
      const rx = (0.5 - py) * 24;
      const ry = (px - 0.5) * 28;
      card.style.transform = `perspective(900px) rotateX(${rx.toFixed(1)}deg) rotateY(${ry.toFixed(1)}deg)`;
      card.style.setProperty("--gx", `${(px * 100).toFixed(1)}%`);
      card.style.setProperty("--gy", `${(py * 100).toFixed(1)}%`);
    });
    stage.addEventListener("pointerleave", () => { card.style.transform = "perspective(900px) rotateX(0deg) rotateY(0deg)"; });
    sync();

    document.getElementById("holo-copy-css").addEventListener("click", () => {
      copyText(`.holo-card { transform-style: preserve-3d; transition: transform .18s ease-out; }\n.holo-foil { mix-blend-mode: color-dodge; opacity: ${shineIn.value}; background: radial-gradient(circle at var(--gx,50%) var(--gy,50%), #fff8, transparent 55%), linear-gradient(125deg, #ff5db1, #9bff59, #38bdf8, #c084fc); }`, "Copied holo card CSS!");
    });
    document.getElementById("holo-copy-prompt").addEventListener("click", () => {
      copyText(`Build an interactive 3D pointer-tilting holographic "${kindSel.value}" card titled "${titleIn.value}" with "${foilSel.value}" foil finish, dynamic glare tracking (--gx/--gy), opacity ${shineIn.value}, badge "${badgeIn.value}", number "${numIn.value}", and reduced-motion static fallback.`, "Copied holo card prompt!");
    });
  };

  // =========================================================
  // 4. ASCII STUDIO (Live Text + Photo Upload)
  // =========================================================
  initMap["ascii"] = () => {
    const out = document.getElementById("ascii-output");
    const textIn = document.getElementById("ascii-text");
    const fileIn = document.getElementById("ascii-file");
    const rampSel = document.getElementById("ascii-ramp");
    const colSel = document.getElementById("ascii-color");
    const colsIn = document.getElementById("ascii-cols");
    const conIn = document.getElementById("ascii-con");
    const invChk = document.getElementById("ascii-invert");
    let loadedImg = null;
    const colorMap = { lime: "#9bff59", mono: "#f2f2f2", amber: "#f5b971", cyan: "#38bdf8" };

    function render() {
      const cols = Number(colsIn.value);
      const contrast = Number(conIn.value);
      const ramp = rampSel.value;
      document.getElementById("ascii-cols-val").textContent = String(cols);
      document.getElementById("ascii-con-val").textContent = contrast.toFixed(1);
      out.style.color = colorMap[colSel.value] || "#9bff59";

      const off = document.createElement("canvas");
      const rows = loadedImg ? Math.max(16, Math.round(cols * (loadedImg.height / loadedImg.width) * 0.5)) : 20;
      off.width = cols; off.height = rows;
      const octx = off.getContext("2d");
      octx.fillStyle = "#000"; octx.fillRect(0, 0, cols, rows);
      if (loadedImg) {
        octx.drawImage(loadedImg, 0, 0, cols, rows);
      } else {
        const txt = (textIn.value || "VANTYX").toUpperCase();
        octx.fillStyle = "#fff";
        octx.textAlign = "center"; octx.textBaseline = "middle";
        const fSize = Math.max(8, Math.floor((cols / Math.max(3, txt.length)) * 1.45));
        octx.font = `900 ${fSize}px "Bricolage Grotesque", sans-serif`;
        octx.fillText(txt, cols / 2, rows / 2);
      }
      const data = octx.getImageData(0, 0, cols, rows).data;
      let s = "";
      for (let y = 0; y < rows; y++) {
        for (let x = 0; x < cols; x++) {
          const i = (y * cols + x) * 4;
          let lum = (0.299 * data[i] + 0.587 * data[i+1] + 0.114 * data[i+2]) / 255;
          lum = Math.max(0, Math.min(1, (lum - 0.5) * contrast + 0.5));
          if (invChk.checked) lum = 1 - lum;
          const idx = Math.min(ramp.length - 1, Math.floor((1 - lum) * (ramp.length - 1)));
          s += ramp[idx];
        }
        s += "\n";
      }
      out.textContent = s;
    }

    fileIn.addEventListener("change", (e) => {
      const f = e.target.files?.[0]; if (!f) return;
      const img = new Image(), u = URL.createObjectURL(f);
      img.onload = () => { loadedImg = img; URL.revokeObjectURL(u); render(); setStatus(`Converted ${f.name} to ASCII!`); };
      img.src = u;
    });
    [textIn, rampSel, colSel, colsIn, conIn, invChk].forEach((el) => el.addEventListener("input", render));
    render();

    document.getElementById("ascii-copy-text").addEventListener("click", () => copyText(out.textContent, "Copied ASCII art text!"));
    document.getElementById("ascii-dl-png").addEventListener("click", () => {
      const lines = out.textContent.trimEnd().split("\n");
      const c = document.createElement("canvas"); c.width = 1000; c.height = Math.max(300, lines.length * 16 + 60);
      const cx = c.getContext("2d"); cx.fillStyle = "#050505"; cx.fillRect(0, 0, c.width, c.height);
      cx.fillStyle = colorMap[colSel.value] || "#9bff59"; cx.font = "13px ui-monospace, monospace";
      lines.forEach((l, i) => cx.fillText(l, 24, 38 + i * 16));
      downloadCanvas(c, "vantyx-ascii.png");
      setStatus("Exported ASCII PNG!");
    });
    document.getElementById("ascii-copy-prompt").addEventListener("click", () => {
      copyText(`Build a browser ASCII renderer using character ramp "${rampSel.value}", ${colsIn.value} columns, contrast ${conIn.value}, accent ${colorMap[colSel.value]}, supporting live text and local image upload with PNG export.`, "Copied ASCII prompt!");
    });
  };

  // =========================================================
  // 5. DOT GLOBE (3D Fibonacci Sphere + Continent Mask + SVG)
  // =========================================================
  initMap["dot-globe"] = () => {
    const canvas = document.getElementById("globe-canvas");
    const ctx = canvas.getContext("2d");
    const modeSel = document.getElementById("globe-mode");
    const countIn = document.getElementById("globe-count");
    const sizeIn = document.getElementById("globe-size");
    const speedIn = document.getElementById("globe-speed");
    const colorIn = document.getElementById("globe-color");
    const colorPick = document.getElementById("globe-color-pick");
    bindColor(colorPick, colorIn);

    let rotY = 0.6, rotX = 0.25, drag = null, points = [];
    // Approximate real Earth land blobs (lat, lon, rLat, rLon)
    const land = [
      [48,-102,22,26],[23,-100,11,14],[62,-42,10,16], // N America + Greenland
      [-14,-58,22,14],[-38,-66,14,7], // S America
      [50,14,12,18],[62,18,8,12], // Europe
      [14,18,18,22],[-14,24,18,12], // Africa
      [44,85,22,42],[24,78,14,12],[36,138,8,6],[58,108,14,30],[22,105,12,12], // Asia
      [-25,134,12,18], // Australia
    ];
    const isLand = (lat, lon) => land.some(([la, lo, rla, rlo]) => {
      const dl = Math.min(Math.abs(lon - lo), 360 - Math.abs(lon - lo));
      const d = ((lat - la) / rla) ** 2 + (dl / rlo) ** 2;
      return d < 1.0 + 0.18 * Math.sin(lat * 0.35 + lon * 0.22);
    });
    const rebuild = () => {
      const n = Number(countIn.value);
      points = [];
      const golden = Math.PI * (3 - Math.sqrt(5));
      for (let i = 0; i < n; i++) {
        const y = 1 - (i / (n - 1)) * 2;
        const r = Math.sqrt(Math.max(0, 1 - y * y));
        const th = golden * i;
        const x = Math.cos(th) * r, z = Math.sin(th) * r;
        const lat = Math.asin(y) * 180 / Math.PI;
        const lon = Math.atan2(z, x) * 180 / Math.PI;
        points.push({ x, y, z, land: isLand(lat, lon) });
      }
      document.getElementById("globe-count-val").textContent = String(n);
    };
    countIn.addEventListener("input", rebuild);
    rebuild();

    canvas.addEventListener("pointerdown", (e) => { drag = { x: e.clientX, y: e.clientY, rx: rotX, ry: rotY }; canvas.setPointerCapture?.(e.pointerId); });
    canvas.addEventListener("pointermove", (e) => {
      if (!drag) return;
      rotY = drag.ry + (e.clientX - drag.x) * 0.008;
      rotX = Math.max(-1.1, Math.min(1.1, drag.rx + (e.clientY - drag.y) * 0.008));
    });
    canvas.addEventListener("pointerup", () => (drag = null));

    const project = (pt, w, h, rad) => {
      const cy = Math.cos(rotY), sy = Math.sin(rotY), cx = Math.cos(rotX), sx = Math.sin(rotX);
      const x1 = pt.x * cy + pt.z * sy, z1 = -pt.x * sy + pt.z * cy;
      const y2 = pt.y * cx - z1 * sx, z2 = pt.y * sx + z1 * cx;
      return { sx: w / 2 + x1 * rad, sy: h / 2 - y2 * rad, z: z2, land: pt.land };
    };

    function draw() {
      if (activeTool === "dot-globe") {
        if (!drag) rotY += Number(speedIn.value) * 0.012;
        document.getElementById("globe-size-val").textContent = Number(sizeIn.value).toFixed(1);
        document.getElementById("globe-speed-val").textContent = Number(speedIn.value).toFixed(1);
        const w = canvas.width, h = canvas.height, rad = Math.min(w, h) * 0.4;
        const rgb = hexRgb(colorIn.value);
        ctx.fillStyle = "#050507"; ctx.fillRect(0, 0, w, h);
        const aura = ctx.createRadialGradient(w/2, h/2, rad*0.3, w/2, h/2, rad*1.25);
        aura.addColorStop(0, `rgba(${rgb[0]},${rgb[1]},${rgb[2]},0.16)`);
        aura.addColorStop(1, "transparent");
        ctx.fillStyle = aura; ctx.fillRect(0, 0, w, h);
        if (modeSel.value === "sphere") {
          const sp = ctx.createRadialGradient(w/2 - rad*0.3, h/2 - rad*0.3, rad*0.1, w/2, h/2, rad);
          sp.addColorStop(0, "rgba(255,255,255,0.12)");
          sp.addColorStop(1, "rgba(0,0,0,0.65)");
          ctx.beginPath(); ctx.arc(w/2, h/2, rad, 0, Math.PI*2); ctx.fillStyle = sp; ctx.fill();
        }
        ctx.strokeStyle = "rgba(255,255,255,0.09)"; ctx.beginPath(); ctx.arc(w/2, h/2, rad, 0, Math.PI*2); ctx.stroke();

        const projected = points.map((p) => project(p, w, h, rad)).sort((a, b) => a.z - b.z);
        const sz = Number(sizeIn.value);
        for (const p of projected) {
          const front = (p.z + 1) / 2;
          const op = p.land ? 0.25 + front * 0.75 : 0.05 + front * 0.14;
          if (modeSel.value === "glyphs") {
            ctx.fillStyle = p.land ? `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${op.toFixed(2)})` : `rgba(255,255,255,${op.toFixed(2)})`;
            ctx.font = `${Math.round(sz * 4.2)}px ui-monospace, monospace`;
            ctx.fillText(p.land ? (p.z > 0.2 ? "#" : "+") : "·", p.sx, p.sy);
          } else {
            ctx.fillStyle = p.land ? `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${op.toFixed(2)})` : `rgba(200,205,215,${op.toFixed(2)})`;
            ctx.beginPath(); ctx.arc(p.sx, p.sy, sz * (0.65 + front * 0.55) * (p.land ? 1.15 : 0.7), 0, Math.PI*2); ctx.fill();
          }
        }
      }
      requestAnimationFrame(draw);
    }
    requestAnimationFrame(draw);

    document.getElementById("globe-dl-png").addEventListener("click", () => { downloadCanvas(canvas, "vantyx-dot-globe.png"); setStatus("Exported dot globe PNG!"); });
    document.getElementById("globe-dl-svg").addEventListener("click", () => {
      const w = 600, h = 600, rad = 240, sz = Number(sizeIn.value);
      let circles = "";
      points.map((p) => project(p, w, h, rad)).filter((p) => p.z > -0.1).forEach((p) => {
        const op = p.land ? (0.35 + ((p.z+1)/2)*0.65).toFixed(2) : "0.14";
        circles += `<circle cx="${p.sx.toFixed(1)}" cy="${p.sy.toFixed(1)}" r="${(p.land ? sz*1.2 : sz*0.7).toFixed(1)}" fill="${p.land ? colorIn.value : "#ffffff"}" fill-opacity="${op}"/>`;
      });
      const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 600 600" width="600" height="600"><rect width="600" height="600" fill="#050507"/>${circles}</svg>`;
      downloadBlob(new Blob([svg], { type: "image/svg+xml" }), "vantyx-dot-globe.svg");
      setStatus("Exported dot globe SVG!");
    });
    document.getElementById("globe-copy-prompt").addEventListener("click", () => {
      copyText(`Build an interactive draggable 3D dotted Earth globe using ${countIn.value} Fibonacci points, "${modeSel.value}" render style, accent color ${colorIn.value}, soft radial atmosphere glow, smooth inertia spin (${speedIn.value}), and SVG/PNG export.`, "Copied dot globe prompt!");
    });
  };

  // =========================================================
  // 6. KINETIC TEXT ANIMATIONS
  // =========================================================
  initMap["text-anim"] = () => {
    const preview = document.getElementById("ta-preview");
    const textIn = document.getElementById("ta-text");
    const presetSel = document.getElementById("ta-preset");
    const durIn = document.getElementById("ta-dur");
    const stagIn = document.getElementById("ta-stag");
    const sizeIn = document.getElementById("ta-size");
    const replayBtn = document.getElementById("ta-replay");
    const glyphs = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789#@%";

    function play() {
      const text = textIn.value || "Design moves with intent.";
      const preset = presetSel.value;
      const dur = Number(durIn.value), stag = Number(stagIn.value), sz = Number(sizeIn.value);
      document.getElementById("ta-dur-val").textContent = `${dur}ms`;
      document.getElementById("ta-stag-val").textContent = `${stag}ms`;
      document.getElementById("ta-size-val").textContent = `${sz}px`;
      preview.style.fontSize = `${sz}px`;
      preview.className = `ta-preview ta-${preset}`;
      preview.style.setProperty("--ta-dur", `${dur}ms`);
      preview.innerHTML = "";
      if (preset === "scramble") {
        let step = 0;
        const max = text.length * 2;
        const timer = setInterval(() => {
          preview.textContent = text.split("").map((ch, i) => ch === " " ? " " : (i < step / 2 ? ch : glyphs[Math.floor(Math.random() * glyphs.length)])).join("");
          step++;
          if (step > max) { preview.textContent = text; clearInterval(timer); }
        }, Math.max(24, Math.floor(dur / Math.max(10, max))));
        return;
      }
      [...text].forEach((ch, i) => {
        const span = document.createElement("span");
        span.className = "ta-char";
        span.textContent = ch === " " ? "\u00a0" : ch;
        span.style.animationDelay = `${i * stag}ms`;
        preview.appendChild(span);
      });
    }
    [presetSel, durIn, stagIn, sizeIn].forEach((el) => el.addEventListener("input", play));
    textIn.addEventListener("input", play);
    replayBtn.addEventListener("click", play);
    play();

    document.getElementById("ta-copy-code").addEventListener("click", () => {
      copyText(`.ta-char { display: inline-block; animation: ta-${presetSel.value} ${durIn.value}ms cubic-bezier(0.2, 0.85, 0.25, 1.05) both; /* stagger ${stagIn.value}ms */ }`, "Copied kinetic text CSS!");
    });
    document.getElementById("ta-copy-prompt").addEventListener("click", () => {
      copyText(`Animate the headline "${textIn.value}" using a "${presetSel.value}" spring text reveal (duration ${durIn.value}ms, stagger ${stagIn.value}ms per character, font size ${sizeIn.value}px) with prefers-reduced-motion showing static text immediately.`, "Copied text animation prompt!");
    });
  };

  // =========================================================
  // 7. CUSTOM CURSORS PLAYGROUND
  // =========================================================
  initMap["cursors"] = () => {
    const stage = document.getElementById("cursor-stage");
    const canvas = document.getElementById("cursor-canvas");
    const ctx = canvas.getContext("2d");
    const fxSel = document.getElementById("cur-effect");
    const sizeIn = document.getElementById("cur-size");
    const lagIn = document.getElementById("cur-lag");
    const colorIn = document.getElementById("cur-color");
    const colorPick = document.getElementById("cur-color-pick");
    bindColor(colorPick, colorIn);

    let tx = 450, ty = 260, x = 450, y = 260, hoverLabel = "", trail = [], sparks = [];
    const syncPos = (e) => {
      const r = stage.getBoundingClientRect();
      tx = ((e.clientX - r.left) / r.width) * canvas.width;
      ty = ((e.clientY - r.top) / r.height) * canvas.height;
      const btn = e.target.closest("[data-cursor-label]");
      hoverLabel = btn ? btn.getAttribute("data-cursor-label") : "";
      if (fxSel.value === "spark") {
        for (let i = 0; i < 2; i++) sparks.push({ x: tx, y: ty, vx: (Math.random()-0.5)*3, vy: (Math.random()-0.5)*3, life: 1 });
      }
    };
    stage.addEventListener("pointermove", syncPos);
    stage.addEventListener("pointerleave", () => { hoverLabel = ""; });

    function loop() {
      if (activeTool === "cursors") {
        const lag = Number(lagIn.value), sz = Number(sizeIn.value), fx = fxSel.value;
        document.getElementById("cur-size-val").textContent = `${sz}px`;
        document.getElementById("cur-lag-val").textContent = lag.toFixed(2);
        const dx = tx - x, dy = ty - y;
        x += dx * lag; y += dy * lag;
        trail.unshift({ x, y }); if (trail.length > 14) trail.pop();
        const rgb = hexRgb(colorIn.value);
        ctx.clearRect(0, 0, canvas.width, canvas.height);

        if (fx === "spotlight") {
          const g = ctx.createRadialGradient(x, y, 4, x, y, sz * 6);
          g.addColorStop(0, `rgba(${rgb[0]},${rgb[1]},${rgb[2]},0.28)`); g.addColorStop(1, "transparent");
          ctx.fillStyle = g; ctx.fillRect(0, 0, canvas.width, canvas.height);
        } else if (fx === "crosshair") {
          ctx.strokeStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},0.45)`; ctx.lineWidth = 1;
          ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, canvas.height); ctx.moveTo(0, y); ctx.lineTo(canvas.width, y); ctx.stroke();
          ctx.beginPath(); ctx.arc(x, y, sz * 0.65, 0, Math.PI*2); ctx.stroke();
        } else if (fx === "blob") {
          trail.forEach((p, i) => {
            const k = 1 - i / trail.length;
            ctx.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${(k * 0.65).toFixed(2)})`;
            ctx.beginPath(); ctx.arc(p.x, p.y, sz * 0.6 * k, 0, Math.PI*2); ctx.fill();
          });
        } else if (fx === "spark") {
          sparks = sparks.filter((s) => s.life > 0);
          sparks.forEach((s) => {
            s.x += s.vx; s.y += s.vy; s.life -= 0.04;
            ctx.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${s.life.toFixed(2)})`;
            ctx.beginPath(); ctx.arc(s.x, s.y, 3.2 * s.life, 0, Math.PI*2); ctx.fill();
          });
          ctx.fillStyle = colorIn.value; ctx.beginPath(); ctx.arc(x, y, 5, 0, Math.PI*2); ctx.fill();
        } else if (fx === "squish") {
          const speed = Math.min(2.0, Math.hypot(dx, dy) / 28);
          const ang = Math.atan2(dy, dx);
          ctx.save(); ctx.translate(x, y); ctx.rotate(ang);
          ctx.fillStyle = colorIn.value;
          ctx.beginPath(); ctx.ellipse(0, 0, sz * (0.65 + speed * 0.45), sz * (0.65 - speed * 0.16), 0, 0, Math.PI*2); ctx.fill();
          ctx.restore();
        } else if (fx === "magnetic" && hoverLabel) {
          ctx.fillStyle = colorIn.value;
          ctx.beginPath(); ctx.roundRect(x - 44, y - 16, 88, 32, 16); ctx.fill();
          ctx.fillStyle = "#0a0f07"; ctx.font = "700 11px sans-serif"; ctx.textAlign = "center"; ctx.textBaseline = "middle";
          ctx.fillText(hoverLabel, x, y);
        } else {
          ctx.strokeStyle = colorIn.value; ctx.lineWidth = fx === "lens" ? 2.5 : 1.8;
          ctx.beginPath(); ctx.arc(x, y, hoverLabel ? sz * 1.1 : sz * 0.75, 0, Math.PI*2); ctx.stroke();
          if (fx === "lens") {
            ctx.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},0.16)`; ctx.fill();
          }
          ctx.fillStyle = colorIn.value; ctx.beginPath(); ctx.arc(tx, ty, 3.5, 0, Math.PI*2); ctx.fill();
        }
      }
      requestAnimationFrame(loop);
    }
    requestAnimationFrame(loop);

    document.getElementById("cur-copy-code").addEventListener("click", () => {
      copyText(`// Smooth ${fxSel.value} cursor (lag=${lagIn.value}, size=${sizeIn.value}px, color=${colorIn.value})\nlet x=0,y=0,tx=0,ty=0; addEventListener("pointermove",e=>{tx=e.clientX;ty=e.clientY;}); function loop(){x+=(tx-x)*${lagIn.value};y+=(ty-y)*${lagIn.value};el.style.transform=\`translate(\${x}px,\${y}px)\`;requestAnimationFrame(loop);} loop();`, "Copied cursor JS!");
    });
    document.getElementById("cur-copy-prompt").addEventListener("click", () => {
      copyText(`Add a desktop-only custom cursor using the "${fxSel.value}" effect (size ${sizeIn.value}px, color ${colorIn.value}, smoothing lag ${lagIn.value}) that disables automatically on touch devices and prefers-reduced-motion.`, "Copied cursor prompt!");
    });
  };

  // =========================================================
  // 8. HALFTONE & DITHER ART
  // =========================================================
  initMap["dither"] = () => {
    const canvas = document.getElementById("dither-canvas");
    const ctx = canvas.getContext("2d");
    const fileIn = document.getElementById("dith-file");
    const algoSel = document.getElementById("dith-algo");
    const palSel = document.getElementById("dith-palette");
    const scaleIn = document.getElementById("dith-scale");
    const conIn = document.getElementById("dith-con");
    let srcImg = null;
    const pals = {
      lime: ["#080a07", "#9bff59"],
      bw: ["#111111", "#f4f1ea"],
      gameboy: ["#0f380f", "#9bbc0f"],
      cyber: ["#140519", "#ff2e93"],
      amber: ["#120a03", "#f5b971"],
      arctic: ["#06131c", "#38bdf8"],
    };
    const bayer4 = [[0,8,2,10],[12,4,14,6],[3,11,1,9],[15,7,13,5]];

    function buildDemo(w, h) {
      const off = document.createElement("canvas"); off.width = w; off.height = h;
      const cx = off.getContext("2d");
      cx.fillStyle = "#08080a"; cx.fillRect(0, 0, w, h);
      const g = cx.createRadialGradient(w*0.42, h*0.35, w*0.04, w*0.5, h*0.5, w*0.42);
      g.addColorStop(0, "#ffffff"); g.addColorStop(0.55, "#787878"); g.addColorStop(1, "#090909");
      cx.fillStyle = g; cx.beginPath(); cx.arc(w/2, h/2, Math.min(w, h)*0.4, 0, Math.PI*2); cx.fill();
      return off;
    }

    function render() {
      const step = Number(scaleIn.value), contrast = Number(conIn.value);
      const [darkHex, lightHex] = pals[palSel.value] || pals.lime;
      const dk = hexRgb(darkHex), lt = hexRgb(lightHex);
      document.getElementById("dith-scale-val").textContent = `${step}px`;
      document.getElementById("dith-con-val").textContent = contrast.toFixed(2);
      const w = canvas.width, h = canvas.height;
      const gw = Math.ceil(w / step), gh = Math.ceil(h / step);
      const off = document.createElement("canvas"); off.width = gw; off.height = gh;
      const ox = off.getContext("2d");
      if (srcImg) ox.drawImage(srcImg, 0, 0, gw, gh);
      else ox.drawImage(buildDemo(gw, gh), 0, 0);
      const id = ox.getImageData(0, 0, gw, gh).data;
      const lum = new Float32Array(gw * gh);
      for (let i = 0; i < gw * gh; i++) {
        let v = (0.299*id[i*4] + 0.587*id[i*4+1] + 0.114*id[i*4+2]) / 255;
        lum[i] = Math.max(0, Math.min(1, (v - 0.5) * contrast + 0.5));
      }

      ctx.fillStyle = darkHex; ctx.fillRect(0, 0, w, h);
      const algo = algoSel.value;
      if (algo === "halftone") {
        ctx.fillStyle = lightHex;
        for (let y = 0; y < gh; y++) {
          for (let x = 0; x < gw; x++) {
            const v = lum[y * gw + x];
            if (v > 0.06) { ctx.beginPath(); ctx.arc(x*step + step/2, y*step + step/2, v * step * 0.58, 0, Math.PI*2); ctx.fill(); }
          }
        }
      } else if (algo === "lines") {
        ctx.fillStyle = lightHex;
        for (let y = 0; y < gh; y++) {
          for (let x = 0; x < gw; x++) {
            const v = lum[y * gw + x];
            const th = Math.max(0, v * step * 0.92);
            if (th > 0.4) ctx.fillRect(x*step, y*step + (step - th)/2, step, th);
          }
        }
      } else {
        if (algo === "floyd" || algo === "atkinson") {
          for (let y = 0; y < gh; y++) {
            for (let x = 0; x < gw; x++) {
              const i = y * gw + x, old = lum[i], nv = old > 0.5 ? 1 : 0, err = old - nv;
              lum[i] = nv;
              if (algo === "floyd") {
                if (x+1<gw) lum[i+1] += err * 7/16;
                if (y+1<gh) { if (x>0) lum[i+gw-1] += err * 3/16; lum[i+gw] += err * 5/16; if (x+1<gw) lum[i+gw+1] += err * 1/16; }
              } else {
                const e = err / 8;
                [[1,0],[2,0],[-1,1],[0,1],[1,1],[0,2]].forEach(([dx,dy]) => { if (x+dx>=0 && x+dx<gw && y+dy<gh) lum[(y+dy)*gw+x+dx] += e; });
              }
            }
          }
        }
        ctx.fillStyle = lightHex;
        for (let y = 0; y < gh; y++) {
          for (let x = 0; x < gw; x++) {
            const i = y * gw + x;
            const on = algo === "bayer" ? lum[i] > (bayer4[y % 4][x % 4] + 0.5) / 16 : lum[i] >= 0.5;
            if (on) ctx.fillRect(x * step, y * step, step, step);
          }
        }
      }
      void dk; void lt;
    }

    fileIn.addEventListener("change", (e) => {
      const f = e.target.files?.[0]; if (!f) return;
      const img = new Image(), u = URL.createObjectURL(f);
      img.onload = () => { srcImg = img; URL.revokeObjectURL(u); render(); setStatus(`Applied ${algoSel.value} dither to ${f.name}!`); };
      img.src = u;
    });
    [algoSel, palSel, scaleIn, conIn].forEach((el) => el.addEventListener("input", render));
    render();
    document.getElementById("dith-dl-png").addEventListener("click", () => { downloadCanvas(canvas, `vantyx-${algoSel.value}.png`); setStatus("Exported dither PNG!"); });
    document.getElementById("dith-copy-prompt").addEventListener("click", () => {
      copyText(`Render an interactive "${algoSel.value}" dither/halftone canvas filter with the "${palSel.value}" 2-tone palette, cell size ${scaleIn.value}px, contrast ${conIn.value}, local image upload, and PNG download.`, "Copied dither prompt!");
    });
  };

  // =========================================================
  // 9. PARTICLE FORMS (Morphing Spring Physics)
  // =========================================================
  initMap["particles"] = () => {
    const canvas = document.getElementById("part-canvas");
    const ctx = canvas.getContext("2d");
    const shapeSel = document.getElementById("part-shape");
    const wordIn = document.getElementById("part-word");
    const countIn = document.getElementById("part-count");
    const forceIn = document.getElementById("part-force");
    const sizeIn = document.getElementById("part-size");
    const colorIn = document.getElementById("part-color");
    const colorPick = document.getElementById("part-color-pick");
    bindColor(colorPick, colorIn);

    let pts = [], mx = -999, my = -999, t = 0;
    const sampleWord = (n, word) => {
      const off = document.createElement("canvas"); off.width = 480; off.height = 180;
      const ox = off.getContext("2d");
      ox.fillStyle = "#fff"; ox.textAlign = "center"; ox.textBaseline = "middle";
      ox.font = '900 104px "Bricolage Grotesque", sans-serif';
      ox.fillText((word || "VANTYX").toUpperCase(), 240, 90);
      const d = ox.getImageData(0, 0, 480, 180).data, hits = [];
      for (let y = 0; y < 180; y += 4) for (let x = 0; x < 480; x += 4) if (d[(y*480+x)*4+3] > 128) hits.push([x - 240, y - 90]);
      const out = [];
      for (let i = 0; i < n; i++) {
        const h = hits.length ? hits[Math.floor((i / n) * hits.length)] : [0, 0];
        out.push([h[0] * 1.5, h[1] * 1.5, (Math.random()-0.5)*20]);
      }
      return out;
    };
    const buildTargets = () => {
      const n = Number(countIn.value), s = shapeSel.value;
      document.getElementById("part-count-val").textContent = String(n);
      const targets = s === "word" ? sampleWord(n, wordIn.value) : Array.from({ length: n }, (_, i) => {
        const u = i / n, a = u * Math.PI * 2;
        if (s === "sphere") {
          const y = 1 - u * 2, r = Math.sqrt(Math.max(0, 1 - y * y)), th = i * 2.39996;
          return [Math.cos(th)*r*180, y*180, Math.sin(th)*r*180];
        } else if (s === "torus") {
          const v = (i % 40) / 40 * Math.PI * 2, r = 155 + Math.cos(v)*55;
          return [Math.cos(a*8)*r, Math.sin(v)*55, Math.sin(a*8)*r];
        } else if (s === "galaxy") {
          const arm = (i % 4) * (Math.PI / 2), rad = Math.pow(u, 0.7) * 240;
          return [Math.cos(arm + rad*0.025)*rad, (Math.random()-0.5)*26, Math.sin(arm + rad*0.025)*rad];
        } else if (s === "helix") {
          const side = i % 2 === 0 ? 1 : -1, y = (u - 0.5) * 340, ang = u * Math.PI * 8;
          return [Math.cos(ang)*110*side, y, Math.sin(ang)*110*side];
        } else {
          const cols = Math.round(Math.sqrt(n));
          const ix = i % cols, iy = Math.floor(i / cols);
          return [(ix - cols/2)*16, Math.sin(ix*0.35 + iy*0.35)*36, (iy - cols/2)*16];
        }
      });
      while (pts.length < n) pts.push({ x: canvas.width / 2 + (Math.random()-0.5)*400, y: canvas.height / 2 + (Math.random()-0.5)*300, vx: 0, vy: 0, tx: 0, ty: 0, tz: 0 });
      pts = pts.slice(0, n);
      pts.forEach((p, i) => { p.tx = targets[i][0]; p.ty = targets[i][1]; p.tz = targets[i][2]; });
    };
    [shapeSel, wordIn, countIn].forEach((el) => el.addEventListener("input", buildTargets));
    buildTargets();
    canvas.addEventListener("pointermove", (e) => {
      const r = canvas.getBoundingClientRect();
      mx = ((e.clientX - r.left) / r.width) * canvas.width;
      my = ((e.clientY - r.top) / r.height) * canvas.height;
    });
    canvas.addEventListener("pointerleave", () => { mx = -999; my = -999; });

    function draw() {
      if (activeTool === "particles") {
        t += 0.008;
        const w = canvas.width, h = canvas.height, cy = Math.cos(t), sy = Math.sin(t);
        const force = Number(forceIn.value), ps = Number(sizeIn.value), rgb = hexRgb(colorIn.value);
        document.getElementById("part-force-val").textContent = force.toFixed(1);
        document.getElementById("part-size-val").textContent = ps.toFixed(1);
        ctx.fillStyle = "rgba(5,5,7,0.34)"; ctx.fillRect(0, 0, w, h);
        for (const p of pts) {
          const rx = p.tx * cy + p.tz * sy, rz = -p.tx * sy + p.tz * cy;
          const persp = 620 / (620 - rz * 0.6);
          const gx = w/2 + rx * persp, gy = h/2 + p.ty * persp;
          p.vx += (gx - p.x) * 0.06; p.vy += (gy - p.y) * 0.06;
          const dx = p.x - mx, dy = p.y - my, d = Math.hypot(dx, dy);
          if (d < 120 && d > 0.1) { const f = ((120 - d) / 120) * 6.5 * force; p.vx += (dx / d) * f; p.vy += (dy / d) * f; }
          p.vx *= 0.84; p.vy *= 0.84; p.x += p.vx; p.y += p.vy;
          const a = Math.max(0.2, Math.min(1, 0.55 + rz / 380));
          ctx.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${a.toFixed(2)})`;
          ctx.beginPath(); ctx.arc(p.x, p.y, ps * persp * 0.85, 0, Math.PI*2); ctx.fill();
        }
      }
      requestAnimationFrame(draw);
    }
    requestAnimationFrame(draw);
    document.getElementById("part-dl-png").addEventListener("click", () => { downloadCanvas(canvas, `vantyx-particles-${shapeSel.value}.png`); setStatus("Exported particles PNG!"); });
    document.getElementById("part-copy-prompt").addEventListener("click", () => {
      copyText(`Build an interactive pointer-repelling particle sculpture that morphs smoothly into a "${shapeSel.value}" form using ${countIn.value} glowing particles (${colorIn.value}, size ${sizeIn.value}px, repel force ${forceIn.value}) with spring damping and reduced-motion static render.`, "Copied particle prompt!");
    });
  };

  // =========================================================
  // 10. IMAGE COMPRESSOR (100% Private In-Browser WebP/JPEG)
  // =========================================================
  initMap["compressor"] = () => {
    const fileIn = document.getElementById("comp-file");
    const fmtSel = document.getElementById("comp-format");
    const qualIn = document.getElementById("comp-qual");
    const maxwIn = document.getElementById("comp-maxw");
    const origImg = document.getElementById("comp-orig-img");
    const outImg = document.getElementById("comp-out-img");
    const origMeta = document.getElementById("comp-orig-meta");
    const outMeta = document.getElementById("comp-out-meta");
    const placeholder = document.getElementById("comp-placeholder");
    const savingsEl = document.getElementById("comp-savings");
    const dlBtn = document.getElementById("comp-dl-btn");
    let srcBitmap = null, origSize = 0, outBlob = null, baseName = "image";

    const fmtBytes = (b) => b >= 1048576 ? (b / 1048576).toFixed(2) + " MB" : (b / 1024).toFixed(1) + " KB";
    function compress() {
      const q = Number(qualIn.value), maxW = Number(maxwIn.value);
      document.getElementById("comp-qual-val").textContent = `${q}%`;
      document.getElementById("comp-maxw-val").textContent = `${maxW}px`;
      if (!srcBitmap) return;
      const scale = Math.min(1, maxW / srcBitmap.width);
      const cw = Math.max(1, Math.round(srcBitmap.width * scale));
      const ch = Math.max(1, Math.round(srcBitmap.height * scale));
      const c = document.createElement("canvas"); c.width = cw; c.height = ch;
      c.getContext("2d").drawImage(srcBitmap, 0, 0, cw, ch);
      c.toBlob((blob) => {
        if (!blob) return;
        outBlob = blob;
        if (outImg.dataset.objUrl) URL.revokeObjectURL(outImg.dataset.objUrl);
        const u = URL.createObjectURL(blob);
        outImg.dataset.objUrl = u; outImg.src = u; outImg.hidden = false;
        outMeta.textContent = `Compressed (${cw}×${ch}): ${fmtBytes(blob.size)}`;
        const diff = origSize > 0 ? Math.round(((origSize - blob.size) / origSize) * 100) : 0;
        savingsEl.textContent = diff >= 0 ? `Saved ${diff}% (${fmtBytes(origSize)} → ${fmtBytes(blob.size)})` : `Size changed: ${fmtBytes(origSize)} → ${fmtBytes(blob.size)}`;
        dlBtn.disabled = false;
      }, fmtSel.value, q / 100);
    }

    const loadImgFromUrl = (url, size, name) => {
      const img = new Image();
      img.onload = () => {
        srcBitmap = img; origSize = size; baseName = name.replace(/\.[^.]+$/, "");
        placeholder.hidden = true; origImg.src = url; origImg.hidden = false;
        origMeta.textContent = `Original (${img.width}×${img.height}): ${fmtBytes(size)}`;
        compress();
      };
      img.src = url;
    };
    fileIn.addEventListener("change", (e) => {
      const f = e.target.files?.[0]; if (!f) return;
      loadImgFromUrl(URL.createObjectURL(f), f.size, f.name);
    });
    document.getElementById("comp-demo-btn").addEventListener("click", () => {
      const c = document.createElement("canvas"); c.width = 1600; c.height = 900;
      const cx = c.getContext("2d");
      const g = cx.createLinearGradient(0, 0, 1600, 900);
      g.addColorStop(0, "#05070e"); g.addColorStop(0.5, "#193524"); g.addColorStop(1, "#090414");
      cx.fillStyle = g; cx.fillRect(0, 0, 1600, 900);
      for (let i = 0; i < 40; i++) {
        cx.fillStyle = `hsla(${100 + i*5}, 85%, 65%, 0.16)`;
        cx.beginPath(); cx.arc(Math.random()*1600, Math.random()*900, 80 + Math.random()*220, 0, Math.PI*2); cx.fill();
      }
      c.toBlob((b) => b && loadImgFromUrl(URL.createObjectURL(b), b.size, "sample-artwork.png"), "image/png");
    });
    [fmtSel, qualIn, maxwIn].forEach((el) => el.addEventListener("input", compress));
    dlBtn.addEventListener("click", () => {
      if (!outBlob) return;
      const ext = fmtSel.value === "image/webp" ? "webp" : fmtSel.value === "image/jpeg" ? "jpg" : "png";
      downloadBlob(outBlob, `${baseName}-optimized.${ext}`);
      setStatus(`Downloaded ${baseName}-optimized.${ext}!`);
    });
  };

  // Boot from hash or default tab
  const initialHash = location.hash.replace(/^#/, "");
  switchTool(initialHash || "gradients", false);
})();
"####;
