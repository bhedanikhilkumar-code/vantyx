/// Embedded progressive-enhancement client script served at `/static/app.js`.
pub const APP_JS: &str = r####"(() => {
  const LIKES_KEY = "vantyx:liked:v1";

  function readLikes() {
    try {
      const parsed = JSON.parse(localStorage.getItem(LIKES_KEY) || "[]");
      return new Set(Array.isArray(parsed) ? parsed.filter((v) => typeof v === "string") : []);
    } catch {
      return new Set();
    }
  }

  function writeLikes(set) {
    try {
      localStorage.setItem(LIKES_KEY, JSON.stringify([...set]));
    } catch {}
    syncLikesUI();
  }

  function syncLikesUI() {
    const liked = readLikes();
    const label = document.getElementById("header-liked-label");
    if (label) label.textContent = liked.size > 0 ? `Liked (${liked.size})` : "Liked";
    document.querySelectorAll("[data-like-btn]").forEach((btn) => {
      const id = btn.getAttribute("data-item-id");
      const base = Number(btn.getAttribute("data-base-likes") || "0");
      const on = !!id && liked.has(id);
      btn.classList.toggle("is-selected", on);
      btn.setAttribute("aria-pressed", String(on));
      const countEl = btn.querySelector("[data-like-count]");
      if (countEl) countEl.textContent = String(base + (on ? 1 : 0));
    });
  }

  document.addEventListener("click", (e) => {
    const btn = e.target.closest("[data-like-btn]");
    if (!btn) return;
    e.preventDefault();
    e.stopPropagation();
    const id = btn.getAttribute("data-item-id");
    if (!id) return;
    const liked = readLikes();
    if (liked.has(id)) liked.delete(id);
    else liked.add(id);
    writeLikes(liked);
  });

  // Liked page loader via Rust /api/catalog?ids=...
  const likedGrid = document.getElementById("liked-grid");
  const likedEmpty = document.getElementById("liked-empty");
  if (likedGrid && likedEmpty) {
    const liked = [...readLikes()];
    if (!liked.length) {
      likedEmpty.hidden = false;
    } else {
      fetch("/api/catalog?ids=" + encodeURIComponent(liked.join(",")))
        .then((r) => r.json())
        .then((data) => {
          const items = Array.isArray(data.items) ? data.items : [];
          if (!items.length) {
            likedEmpty.hidden = false;
            return;
          }
          likedGrid.innerHTML = items
            .map((item) => {
              const img = (item.media || []).find((m) => m.mime.startsWith("image/"));
              return `
                <article class="design-card">
                  <a href="/templates/${encodeURIComponent(item.id)}">
                    <div class="thumbnail" style="--card-bg:${item.bgTone};--card-accent:${item.accent}">
                      ${img ? `<img class="catalog-media" src="${img.url}" alt="${item.title} preview" loading="lazy" width="1600" height="900" onerror="this.style.display='none'" />` : ""}
                      <div class="catalog-media-fallback"><span>${item.title}</span><small>${item.category}</small></div>
                      ${item.isNew ? `<span class="card-new-badge">New</span>` : ""}
                    </div>
                    <div class="card-info">
                      <div class="card-meta"><h3>${item.title}</h3><span class="card-category">${item.category}</span></div>
                      <span class="access-badge ${item.access === "Premium" ? "premium" : "free"}">${item.access}</span>
                    </div>
                  </a>
                  <button type="button" class="card-likes" data-like-btn data-item-id="${item.itemId}" data-base-likes="${item.likes}" aria-pressed="true">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="2"><path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/></svg>
                    <span data-like-count>${item.likes + 1}</span>
                  </button>
                </article>`;
            })
            .join("");
          syncLikesUI();
        })
        .catch(() => {
          likedEmpty.hidden = false;
        });
    }
  }

  // Cmd/Ctrl+K search shortcut & mobile search dialog
  const navSearch = document.getElementById("nav-search");
  const searchDialog = document.getElementById("search-dialog");
  const mobileSearchBtn = document.getElementById("mobile-search-btn");
  const searchDialogClose = document.getElementById("search-dialog-close");
  mobileSearchBtn?.addEventListener("click", () => searchDialog?.showModal());
  searchDialogClose?.addEventListener("click", () => searchDialog?.close());

  document.addEventListener("keydown", (e) => {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      if (window.matchMedia("(max-width: 999px)").matches && searchDialog) searchDialog.showModal();
      else navSearch?.focus();
    }
    if (e.key === "Escape") {
      if (overflowMenu) overflowMenu.hidden = true;
      moreBtn?.setAttribute("aria-expanded", "false");
      if (mobileNav) mobileNav.hidden = true;
      mobileMenuBtn?.setAttribute("aria-expanded", "false");
    }
  });

  // Mobile menu toggle
  const mobileMenuBtn = document.getElementById("mobile-menu-btn");
  const mobileNav = document.getElementById("mobile-navigation");
  mobileMenuBtn?.addEventListener("click", (e) => {
    e.stopPropagation();
    const open = mobileNav.hidden;
    mobileNav.hidden = !open;
    mobileMenuBtn.setAttribute("aria-expanded", String(open));
  });

  // Dynamic ResizeObserver category overflow into "+" popover
  const zone = document.getElementById("category-zone");
  const strip = document.getElementById("category-strip");
  const moreWrap = document.getElementById("category-more-wrap");
  const moreBtn = document.getElementById("category-more-btn");
  const overflowMenu = document.getElementById("category-overflow-menu");
  if (zone && strip && moreWrap && moreBtn && overflowMenu) {
    const allBtns = Array.from(strip.querySelectorAll("button"));
    const layoutStrip = () => {
      overflowMenu.innerHTML = "";
      allBtns.forEach((b) => (b.hidden = false));
      moreWrap.hidden = true;
      const available = Math.max(200, zone.parentElement.clientWidth - 150);
      let used = 0;
      const hiddenBtns = [];
      allBtns.forEach((b, i) => {
        const w = b.getBoundingClientRect().width + 4;
        if (i < 5 && used + w <= available) {
          used += w;
        } else if (i >= 5 || used + w > available) {
          b.hidden = true;
          hiddenBtns.push(b);
        }
      });
      if (hiddenBtns.length) {
        moreWrap.hidden = false;
        hiddenBtns.forEach((orig) => {
          const item = document.createElement("button");
          item.type = "button";
          item.setAttribute("role", "menuitem");
          item.innerHTML = orig.innerHTML;
          item.addEventListener("click", () => {
            const form = zone.closest("form");
            if (!form) return;
            const input = document.createElement("input");
            input.type = "hidden";
            input.name = "category";
            input.value = orig.value;
            form.appendChild(input);
            form.submit();
          });
          overflowMenu.appendChild(item);
        });
      }
    };
    moreBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      const open = overflowMenu.hidden;
      overflowMenu.hidden = !open;
      moreBtn.setAttribute("aria-expanded", String(open));
    });
    document.addEventListener("click", (e) => {
      if (!moreWrap.contains(e.target)) {
        overflowMenu.hidden = true;
        moreBtn.setAttribute("aria-expanded", "false");
      }
      if (mobileNav && !mobileNav.contains(e.target) && e.target !== mobileMenuBtn) {
        mobileNav.hidden = true;
        mobileMenuBtn?.setAttribute("aria-expanded", "false");
      }
    });
    window.addEventListener("resize", layoutStrip);
    layoutStrip();
  }

  // Auto-hiding header & collapsing brand wordmark
  const header = document.getElementById("site-header");
  const brand = document.getElementById("site-brand");
  const hero = document.querySelector("main .hero, main .library-hero");
  let lastY = window.scrollY;
  window.addEventListener(
    "scroll",
    () => {
      const y = Math.max(0, window.scrollY);
      header?.classList.toggle("is-scrolled", y >= 24);
      const heroBottom = hero ? hero.getBoundingClientRect().bottom + y : 240;
      brand?.classList.toggle("is-collapsed", y >= heroBottom - 80);
      const delta = y - lastY;
      if (Math.abs(delta) >= 6) {
        if (y > 460 && delta > 0) header?.classList.add("is-hidden");
        else if (delta < 0) header?.classList.remove("is-hidden");
        lastY = y;
      }
    },
    { passive: true }
  );

  // Subtle interactive pointer parallax on hero cubes
  const heroEl = document.getElementById("hero");
  const cubes = Array.from(document.querySelectorAll("#chrome-stage .css-cube"));
  if (heroEl && cubes.length && !window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    heroEl.addEventListener("pointermove", (e) => {
      if (e.pointerType === "touch") return;
      const r = heroEl.getBoundingClientRect();
      const nx = (e.clientX - r.left) / r.width - 0.5;
      const ny = (e.clientY - r.top) / r.height - 0.5;
      cubes.forEach((cube, i) => {
        const depth = ((i % 4) + 1) * 9;
        cube.style.transform = `translate(calc(-50% + ${(-nx * depth).toFixed(1)}px), calc(-50% + ${(-ny * depth).toFixed(1)}px)) rotate(${(i * 19) % 45 - 20}deg)`;
      });
    });
  }

  // Wordmark spotlight tracking
  const wordmark = document.getElementById("wordmark-stage");
  wordmark?.addEventListener("pointermove", (e) => {
    const r = wordmark.getBoundingClientRect();
    wordmark.style.setProperty("--mx", `${e.clientX - r.left}px`);
    wordmark.style.setProperty("--my", `${e.clientY - r.top}px`);
  });

  // Detail desktop/mobile preview toggle
  const previewWrap = document.getElementById("detail-preview");
  document.querySelectorAll("[data-preview-mode]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const mode = btn.getAttribute("data-preview-mode");
      document.querySelectorAll("[data-preview-mode]").forEach((b) => b.setAttribute("aria-pressed", String(b === btn)));
      if (previewWrap) {
        previewWrap.classList.toggle("mobile", mode === "mobile");
        previewWrap.classList.toggle("desktop", mode !== "mobile");
      }
    });
  });

  // Copy full prompt button
  const copyBtn = document.getElementById("copy-prompt-btn");
  const copyStatus = document.getElementById("copy-status");
  copyBtn?.addEventListener("click", async () => {
    const target = document.getElementById(copyBtn.getAttribute("data-copy-target"));
    const text = target?.textContent || "";
    try {
      await navigator.clipboard.writeText(text);
      copyBtn.textContent = "Copied!";
      if (copyStatus) copyStatus.textContent = "Full verified prompt copied to clipboard.";
      setTimeout(() => (copyBtn.textContent = "Copy full prompt"), 2000);
    } catch {
      if (copyStatus) copyStatus.textContent = "Clipboard unavailable — use Download .txt.";
    }
  });

  // Lazy video preview fade-in when card enters viewport
  if ("IntersectionObserver" in window && !window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    const vio = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          const v = entry.target;
          if (entry.isIntersecting) {
            if (!v.src && v.dataset.src) v.src = v.dataset.src;
            v.play().then(() => v.classList.add("is-playing")).catch(() => {});
          } else {
            v.pause();
          }
        });
      },
      { rootMargin: "120px" }
    );
    document.querySelectorAll("video[data-src]").forEach((v) => vio.observe(v));
  }

  syncLikesUI();
})();
"####;
