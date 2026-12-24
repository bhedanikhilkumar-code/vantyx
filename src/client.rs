/// Embedded progressive-enhancement client script served at `/static/app.js`.
pub const APP_JS: &str = r####"(() => {
  const LIKES_KEY = "vantyx:liked:v1";
  const RETURN_KEY = "vantyx:return:v1";
  const BANNER_KEY = "vantyx:banner-dismissed:v1";
  const lang = document.documentElement.dataset.lang === "pt" ? "pt" : "en";
  const say = (en, pt) => (lang === "pt" ? pt : en);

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
    if (label) {
      const base = say("Liked", "Curtidos");
      label.textContent = liked.size > 0 ? `${base} (${liked.size})` : base;
    }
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
    const rememberLink = e.target.closest("[data-remember-card]");
    if (rememberLink) {
      try {
        sessionStorage.setItem(
          RETURN_KEY,
          JSON.stringify({ id: rememberLink.getAttribute("data-remember-card"), y: window.scrollY, url: location.pathname + location.search })
        );
      } catch {}
    }

    const btn = e.target.closest("[data-like-btn]");
    if (!btn) return;
    e.preventDefault();
    e.stopPropagation();
    const id = btn.getAttribute("data-item-id");
    if (!id) return;
    const liked = readLikes();
    const added = !liked.has(id);
    if (added) liked.add(id);
    else liked.delete(id);
    writeLikes(liked);
    if (btn.getAttribute("data-like-variant") === "detail") {
      const fb = document.getElementById("favorite-feedback");
      if (fb) {
        fb.textContent = added
          ? say("Added to your liked designs.", "Adicionado aos seus designs curtidos.")
          : say("Removed from your liked designs.", "Removido dos seus designs curtidos.");
      }
    }
  });

  // Restore scroll/focus position when returning to catalog
  try {
    const rawRet = sessionStorage.getItem(RETURN_KEY);
    if (rawRet) {
      const ret = JSON.parse(rawRet);
      if (ret && ret.url === location.pathname + location.search && Number.isFinite(ret.y)) {
        sessionStorage.removeItem(RETURN_KEY);
        requestAnimationFrame(() => {
          document.getElementById("catalog-item-" + ret.id)?.focus({ preventScroll: true });
          window.scrollTo({ top: Math.max(0, ret.y), behavior: "instant" });
        });
      }
    }
  } catch {}

  // Dismissible announcement marquee bar
  const banner = document.getElementById("announcement-bar");
  const bannerClose = document.getElementById("announcement-close");
  try {
    if (sessionStorage.getItem(BANNER_KEY) === "1" && banner) banner.hidden = true;
  } catch {}
  bannerClose?.addEventListener("click", () => {
    if (banner) banner.hidden = true;
    try { sessionStorage.setItem(BANNER_KEY, "1"); } catch {}
  });

  // Shared card renderer for live filtering, infinite load-more, and liked page
  function escapeHtml(s) {
    return String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  }

  function renderCardHtml(item, idx, fromUrl) {
    const img = (item.media || []).find((m) => m.mime.startsWith("image/"));
    const vid = (item.media || []).find((m) => m.mime.startsWith("video/"));
    const href = `/templates/${encodeURIComponent(item.id)}?from=${encodeURIComponent(fromUrl)}${lang === "pt" ? "&lang=pt" : ""}`;
    const accessHtml =
      item.access === "Premium"
        ? `<span class="access-badge premium"><svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M11.56 3.27a.5.5 0 0 1 .88 0l2.95 5.6a1 1 0 0 0 1.52.3L21.18 5.5a.5.5 0 0 1 .8.52l-2.83 10.25a1 1 0 0 1-.96.73H5.81a1 1 0 0 1-.96-.73L2.02 6.02a.5.5 0 0 1 .8-.52l4.27 3.67a1 1 0 0 0 1.52-.3Z"/><path d="M5 21h14"/></svg><span>Premium</span></span>`
        : `<span class="access-badge free">${say("Free", "Grátis")}</span>`;
    return `
      <article class="design-card card-shape-${idx % 5}" data-item-id="${escapeHtml(item.itemId)}" data-slug="${escapeHtml(item.id)}">
        <a id="catalog-item-${escapeHtml(item.id)}" href="${href}" data-remember-card="${escapeHtml(item.id)}" aria-label="View ${escapeHtml(item.title)}">
          <div class="thumbnail" style="--card-bg:${escapeHtml(item.bgTone)};--card-accent:${escapeHtml(item.accent)}">
            ${img ? `<img class="catalog-media" src="${escapeHtml(img.url)}" alt="${escapeHtml(item.title)} preview" loading="${idx < 4 ? "eager" : "lazy"}" width="1600" height="900" decoding="async" onerror="this.style.display='none'" />` : ""}
            ${vid ? `<video class="catalog-media catalog-media-video" muted playsinline loop preload="none" width="1600" height="900" data-src="${escapeHtml(vid.url)}" aria-hidden="true"></video>` : ""}
            <div class="catalog-media-fallback" aria-hidden="true"><span>${escapeHtml(item.title)}</span><small>${escapeHtml(item.category)}</small></div>
            ${item.isNew ? `<span class="card-new-badge">New</span>` : ""}
            <span class="thumbnail-hover" aria-hidden="true"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M7 7h10v10M7 17 17 7"/></svg></span>
          </div>
          <div class="card-info">
            <div class="card-meta"><h3>${escapeHtml(item.title)}</h3><span class="card-category">${escapeHtml(item.category)}</span></div>
            ${accessHtml}
          </div>
        </a>
        <button type="button" class="card-likes" data-like-btn data-item-id="${escapeHtml(item.itemId)}" data-base-likes="${item.likes}" aria-pressed="false" aria-label="Like ${escapeHtml(item.title)}">
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/></svg>
          <span data-like-count>${item.likes}</span>
        </button>
      </article>`;
  }

  let videoObserver;
  function observeVideos(root = document) {
    if (!("IntersectionObserver" in window) || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    if (!videoObserver) {
      videoObserver = new IntersectionObserver(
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
        { rootMargin: "140px" }
      );
    }
    root.querySelectorAll("video[data-src]").forEach((v) => videoObserver.observe(v));
  }

  // Live debounced catalog state engine (no full reload!)
  const toolbar = document.getElementById("catalog-toolbar");
  const grid = document.getElementById("catalog-grid");
  const summary = document.getElementById("catalog-summary");
  const loadMoreWrap = document.getElementById("load-more-wrap");
  const catalogMore = document.getElementById("catalog-more");
  const catalogEmpty = document.getElementById("catalog-empty");
  const libSearchInput = document.getElementById("library-catalog-search");
  const navSearch = document.getElementById("nav-search");

  if (toolbar && grid) {
    const basePath = toolbar.dataset.basePath || "/library";
    const isHome = toolbar.dataset.home === "1";
    const paramsNow = new URLSearchParams(location.search);
    const state = {
      q: paramsNow.get("q") || "",
      type: paramsNow.get("type") || "All",
      category: paramsNow.get("category") || "All designs",
      access: paramsNow.get("access") || "All",
      sort: paramsNow.get("sort") || "Featured",
      page: Number(paramsNow.get("page") || "1") || 1,
    };

    let ctrl;
    let debounceTimer;
    let loadingMore = false;

    function buildQs(includePage = true) {
      const p = new URLSearchParams();
      if (lang === "pt") p.set("lang", "pt");
      if (state.q.trim()) p.set("q", state.q.trim());
      if (state.type !== "All") p.set("type", state.type);
      if (state.category !== "All designs") p.set("category", state.category);
      if (state.access !== "All") p.set("access", state.access);
      if (state.sort !== "Featured") p.set("sort", state.sort);
      if (includePage && state.page > 1) p.set("page", String(state.page));
      return p.toString();
    }

    function syncToolbarUI(categoryList) {
      toolbar.querySelectorAll("[data-filter-type]").forEach((b) => {
        b.setAttribute("aria-pressed", String(b.getAttribute("data-filter-type") === state.type));
      });
      const sortSel = document.getElementById("sort-select");
      if (sortSel) sortSel.value = state.sort;
      const accSel = document.getElementById("access-select");
      if (accSel) accSel.value = state.access;
      if (libSearchInput && libSearchInput.value !== state.q) libSearchInput.value = state.q;
      if (navSearch && navSearch.value !== state.q) navSearch.value = state.q;

      const strip = document.getElementById("category-strip");
      if (strip && Array.isArray(categoryList)) {
        strip.innerHTML = categoryList
          .map(
            (c) =>
              `<button type="submit" name="category" value="${escapeHtml(c.name)}" data-filter-cat="${escapeHtml(c.name)}" aria-pressed="${c.selected}"><span>${escapeHtml(c.name === "All designs" ? say("All", "Todas") : c.label)}</span><small class="category-count">${c.count}</small></button>`
          )
          .join("");
        layoutCategoryStrip();
      }
    }

    async function refreshCatalog(replaceUrl = true) {
      if (ctrl) ctrl.abort();
      ctrl = new AbortController();
      const qs = buildQs(true);
      const nextUrl = basePath + (qs ? "?" + qs : "");
      if (replaceUrl) history.replaceState(history.state, "", nextUrl);
      grid.classList.add("catalog-pending");
      grid.setAttribute("aria-busy", "true");
      if (summary) summary.textContent = say("Updating results…", "Atualizando resultados…");

      try {
        const res = await fetch(`/api/catalog?${qs}${qs ? "&" : ""}home=${isHome ? "1" : "0"}`, {
          cache: "no-store",
          signal: ctrl.signal,
        });
        if (!res.ok) throw new Error("fetch failed");
        const data = await res.json();
        grid.innerHTML = data.items.map((it, i) => renderCardHtml(it, i, nextUrl)).join("");
        syncToolbarUI(data.category_list);
        syncLikesUI();
        observeVideos(grid);
        if (summary) summary.textContent = `${data.items.length} items loaded, ${data.total} matching.`;
        if (catalogEmpty) catalogEmpty.hidden = data.total !== 0;

        if (catalogMore) {
          if (isHome && data.total > data.items.length) {
            catalogMore.hidden = false;
            catalogMore.innerHTML = `<a class="button secondary" href="/library${qs ? "?" + qs : ""}">${say(`Explore all ${data.total} prompts`, `Explorar todos os ${data.total} prompts`)}</a>`;
          } else {
            catalogMore.hidden = true;
          }
        }
        if (loadMoreWrap) {
          if (!isHome && data.hasMore) {
            loadMoreWrap.hidden = false;
            loadMoreWrap.dataset.nextPage = String(data.page + 1);
            loadMoreWrap.dataset.total = String(data.total);
            const nextQs = buildQs(false) + (buildQs(false) ? "&" : "") + `page=${data.page + 1}`;
            loadMoreWrap.innerHTML = `<a class="button secondary small" id="load-more-btn" href="/library?${nextQs}">Load more (${data.items.length}/${data.total})</a>`;
          } else {
            loadMoreWrap.hidden = true;
          }
        }
      } catch (err) {
        if (err && err.name === "AbortError") return;
      } finally {
        grid.classList.remove("catalog-pending");
        grid.setAttribute("aria-busy", "false");
        loadingMore = false;
      }
    }

    toolbar.addEventListener("submit", (e) => {
      e.preventDefault();
      const submitter = e.submitter;
      if (submitter?.name === "type") state.type = submitter.value;
      if (submitter?.name === "category") state.category = submitter.value;
      state.page = 1;
      refreshCatalog();
    });

    document.getElementById("sort-select")?.addEventListener("change", (e) => {
      state.sort = e.target.value;
      state.page = 1;
      refreshCatalog();
    });
    document.getElementById("access-select")?.addEventListener("change", (e) => {
      state.access = e.target.value;
      state.page = 1;
      refreshCatalog();
    });
    document.getElementById("clear-filters-btn")?.addEventListener("click", (e) => {
      e.preventDefault();
      state.q = "";
      state.type = "All";
      state.category = "All designs";
      state.access = "All";
      state.sort = "Featured";
      state.page = 1;
      refreshCatalog();
    });

    // 250ms debounced search
    const onSearchInput = (val) => {
      state.q = val.slice(0, 120);
      state.page = 1;
      clearTimeout(debounceTimer);
      debounceTimer = setTimeout(() => refreshCatalog(), 250);
    };
    libSearchInput?.addEventListener("input", (e) => onSearchInput(e.target.value));
    if (isHome) {
      navSearch?.addEventListener("input", (e) => onSearchInput(e.target.value));
    }

    // Auto IntersectionObserver infinite Load More on /library
    if (!isHome && loadMoreWrap && "IntersectionObserver" in window) {
      const lmObserver = new IntersectionObserver(
        (entries) => {
          if (entries.some((e) => e.isIntersecting) && !loadMoreWrap.hidden && !loadingMore) {
            const nextP = Number(loadMoreWrap.dataset.nextPage || "0");
            if (nextP > state.page) {
              loadingMore = true;
              state.page = nextP;
              refreshCatalog();
            }
          }
        },
        { rootMargin: "240px 0px" }
      );
      lmObserver.observe(loadMoreWrap);
      loadMoreWrap.addEventListener("click", (e) => {
        const a = e.target.closest("a");
        if (!a) return;
        e.preventDefault();
        const nextP = Number(loadMoreWrap.dataset.nextPage || "0");
        if (nextP > state.page) {
          state.page = nextP;
          refreshCatalog();
        }
      });
    }

    window.__vantyxApplyCategory = (catName) => {
      state.category = catName;
      state.page = 1;
      refreshCatalog();
    };
  }

  // Dynamic ResizeObserver category overflow menu
  const zone = document.getElementById("category-zone");
  const stripEl = document.getElementById("category-strip");
  const moreWrap = document.getElementById("category-more-wrap");
  const moreBtn = document.getElementById("category-more-btn");
  const overflowMenu = document.getElementById("category-overflow-menu");
  function layoutCategoryStrip() {
    if (!zone || !stripEl || !moreWrap || !moreBtn || !overflowMenu) return;
    const allBtns = Array.from(stripEl.querySelectorAll("button"));
    overflowMenu.innerHTML = "";
    allBtns.forEach((b) => (b.hidden = false));
    moreWrap.hidden = true;
    const available = Math.max(200, (zone.parentElement?.clientWidth || 600) - 150);
    let used = 0;
    const hiddenBtns = [];
    allBtns.forEach((b, i) => {
      const w = b.getBoundingClientRect().width + 4;
      if (i < 5 && used + w <= available) used += w;
      else {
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
          overflowMenu.hidden = true;
          moreBtn.setAttribute("aria-expanded", "false");
          if (window.__vantyxApplyCategory) {
            window.__vantyxApplyCategory(orig.value);
          }
        });
        overflowMenu.appendChild(item);
      });
    }
  }
  moreBtn?.addEventListener("click", (e) => {
    e.stopPropagation();
    const open = overflowMenu.hidden;
    overflowMenu.hidden = !open;
    moreBtn.setAttribute("aria-expanded", String(open));
  });
  if (zone) {
    window.addEventListener("resize", layoutCategoryStrip);
    layoutCategoryStrip();
  }

  // Liked page loader via /api/catalog?ids=...
  const likedGrid = document.getElementById("liked-grid");
  const likedEmpty = document.getElementById("liked-empty");
  if (likedGrid && likedEmpty) {
    const liked = [...readLikes()];
    if (!liked.length) {
      likedEmpty.hidden = false;
    } else {
      fetch("/api/catalog?ids=" + encodeURIComponent(liked.join(",")) + "&page=5")
        .then((r) => r.json())
        .then((data) => {
          const items = Array.isArray(data.items) ? data.items : [];
          if (!items.length) {
            likedEmpty.hidden = false;
            return;
          }
          likedGrid.innerHTML = items.map((it, i) => renderCardHtml(it, i, "/liked")).join("");
          observeVideos(likedGrid);
          syncLikesUI();
        })
        .catch(() => {
          likedEmpty.hidden = false;
        });
    }
  }

  // Cmd/Ctrl+K search shortcut & native dialog light-dismiss fallback
  const searchDialog = document.getElementById("search-dialog");
  const mobileSearchBtn = document.getElementById("mobile-search-btn");
  const searchDialogClose = document.getElementById("search-dialog-close");
  mobileSearchBtn?.addEventListener("click", () => searchDialog?.showModal());
  searchDialogClose?.addEventListener("click", () => searchDialog?.close());
  if (searchDialog && !("closedBy" in HTMLDialogElement.prototype)) {
    const outside = (e) => {
      const r = searchDialog.getBoundingClientRect();
      return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
    };
    let downOut = false;
    searchDialog.addEventListener("pointerdown", (e) => (downOut = outside(e)));
    searchDialog.addEventListener("pointerup", (e) => {
      if (downOut && outside(e)) searchDialog.close();
    });
  }

  const mobileMenuBtn = document.getElementById("mobile-menu-btn");
  const mobileNav = document.getElementById("mobile-navigation");
  mobileMenuBtn?.addEventListener("click", (e) => {
    e.stopPropagation();
    const open = mobileNav.hidden;
    mobileNav.hidden = !open;
    mobileMenuBtn.setAttribute("aria-expanded", String(open));
  });

  document.addEventListener("keydown", (e) => {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      if (window.matchMedia("(max-width: 999px)").matches && searchDialog) searchDialog.showModal();
      else (libSearchInput || navSearch)?.focus();
    }
    if (e.key === "Escape") {
      if (overflowMenu) overflowMenu.hidden = true;
      moreBtn?.setAttribute("aria-expanded", "false");
      if (mobileNav) mobileNav.hidden = true;
      mobileMenuBtn?.setAttribute("aria-expanded", "false");
    }
    if (e.key === "Tab") {
      document.getElementById("site-header")?.classList.remove("is-hidden");
    }
  });
  document.addEventListener("click", (e) => {
    if (moreWrap && !moreWrap.contains(e.target)) {
      if (overflowMenu) overflowMenu.hidden = true;
      moreBtn?.setAttribute("aria-expanded", "false");
    }
    if (mobileNav && !mobileNav.contains(e.target) && e.target !== mobileMenuBtn) {
      mobileNav.hidden = true;
      mobileMenuBtn?.setAttribute("aria-expanded", "false");
    }
  });

  // Auto-hiding header & collapsing wordmark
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
      if (Math.abs(delta) >= 4) {
        if (y > 460 && delta > 0) header?.classList.add("is-hidden");
        else if (delta < 0) header?.classList.remove("is-hidden");
        lastY = y;
      }
    },
    { passive: true }
  );

  // Interactive pointer parallax on default chrome cubes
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
        cube.style.transform = `translate(calc(-50% + ${(-nx * depth).toFixed(1)}px), calc(-50% + ${(-ny * depth).toFixed(1)}px)) rotate(${((i * 19) % 45) - 20}deg)`;
      });
    });
  }

  // Interactive ?hero=rocks floating stone canvas stage with drag rotation & glow
  const rocksCanvas = document.getElementById("rocks-canvas");
  if (rocksCanvas && heroEl) {
    const ctx = rocksCanvas.getContext("2d");
    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
    const stones = [
      { x: 0.13, y: 0.2, r: 0.085, d: 0.65, a: -0.3 },
      { x: 0.4, y: 0.1, r: 0.048, d: 0.5, a: 0.7 },
      { x: 0.66, y: 0.14, r: 0.075, d: 0.68, a: -0.55 },
      { x: 0.87, y: 0.32, r: 0.09, d: 0.82, a: 0.28 },
      { x: 0.14, y: 0.55, r: 0.095, d: 0.9, a: -0.6 },
      { x: 0.78, y: 0.74, r: 0.11, d: 0.95, a: -0.35 },
      { x: 0.28, y: 0.78, r: 0.08, d: 0.74, a: 0.2 },
      { x: 0.5, y: 0.88, r: 0.055, d: 0.62, a: 1.1 },
    ];
    let w = 0, h = 0, angle = 0, wanted = 0, dragX = null, origin = 0, mx = -999, my = -999;
    const resize = () => {
      const r = heroEl.getBoundingClientRect();
      w = r.width;
      h = r.height;
      const dpr = Math.min(1.6, window.devicePixelRatio || 1);
      rocksCanvas.width = Math.max(1, Math.round(w * dpr));
      rocksCanvas.height = Math.max(1, Math.round(h * dpr));
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    };
    const draw = (t) => {
      if (!ctx || !w || !h) return;
      angle += (wanted - angle) * 0.08;
      ctx.clearRect(0, 0, w, h);
      const base = Math.min(w, h);
      for (const [i, s] of stones.entries()) {
        const p = reduced.matches ? 0 : Math.sin(t / 1400 + i * 1.4);
        const cx = w * s.x + base * (p * 0.015 + angle * s.d * 0.14);
        const cy = h * s.y + base * (reduced.matches ? 0 : Math.cos(t / 1600 + i) * 0.015);
        const rad = base * s.r;
        const dist = Math.hypot(mx - cx, my - cy);
        const glow = Math.max(0, 1 - dist / (rad * 2.8));
        ctx.save();
        ctx.translate(cx, cy);
        ctx.rotate(s.a + p * 0.05 + angle * s.d * 0.3);
        ctx.beginPath();
        for (let k = 0; k < 7; k++) {
          const th = (k / 7) * Math.PI * 2;
          const rr = rad * (0.78 + 0.22 * Math.sin(k * 2.3 + i));
          const px = Math.cos(th) * rr;
          const py = Math.sin(th) * rr;
          if (k === 0) ctx.moveTo(px, py);
          else ctx.lineTo(px, py);
        }
        ctx.closePath();
        const grad = ctx.createRadialGradient(-rad * 0.3, -rad * 0.3, 4, 0, 0, rad * 1.1);
        grad.addColorStop(0, glow > 0.05 ? `rgba(155, 255, 89, ${(0.18 + glow * 0.32).toFixed(2)})` : "#2e2f36");
        grad.addColorStop(0.55, glow > 0.05 ? `rgba(91, 154, 206, ${(0.16 + glow * 0.24).toFixed(2)})` : "#15161a");
        grad.addColorStop(1, "#070709");
        ctx.fillStyle = grad;
        ctx.globalAlpha = 0.45 + s.d * 0.45;
        ctx.fill();
        ctx.strokeStyle = glow > 0.05 ? "rgba(180, 255, 210, 0.38)" : "rgba(255,255,255,0.08)";
        ctx.lineWidth = 1;
        ctx.stroke();
        ctx.restore();
      }
      if (!reduced.matches) requestAnimationFrame(draw);
    };
    heroEl.addEventListener("pointermove", (e) => {
      const r = heroEl.getBoundingClientRect();
      mx = e.clientX - r.left;
      my = e.clientY - r.top;
      if (dragX !== null) wanted = Math.max(-1.2, Math.min(1.2, origin + (e.clientX - dragX) / 220));
    });
    heroEl.addEventListener("pointerdown", (e) => {
      if (e.target.closest("a,button")) return;
      origin = wanted;
      dragX = e.clientX;
      heroEl.classList.add("rocks-dragging");
      heroEl.setPointerCapture?.(e.pointerId);
    });
    heroEl.addEventListener("lostpointercapture", () => {
      dragX = null;
      heroEl.classList.remove("rocks-dragging");
    });
    window.addEventListener("resize", resize);
    resize();
    requestAnimationFrame(draw);
  }

  // Closing CTA ambient motion toggle
  const motionToggle = document.getElementById("closing-motion-toggle");
  const mosaic = document.getElementById("closing-mosaic");
  motionToggle?.addEventListener("click", () => {
    const paused = mosaic?.classList.toggle("is-paused") || false;
    motionToggle.setAttribute("aria-pressed", String(paused));
    motionToggle.setAttribute("aria-label", paused ? "Play background motion" : "Pause background motion");
    motionToggle.textContent = paused ? "▶" : "❚❚";
  });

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

  // Copy full prompt & Copy link buttons
  const copyBtn = document.getElementById("copy-prompt-btn");
  const copyLinkBtn = document.getElementById("copy-link-btn");
  const copyStatus = document.getElementById("copy-status");
  copyBtn?.addEventListener("click", async () => {
    const target = document.getElementById(copyBtn.getAttribute("data-copy-target"));
    try {
      await navigator.clipboard.writeText(target?.textContent || "");
      copyBtn.textContent = say("Copied!", "Copiado!");
      if (copyStatus) copyStatus.textContent = say("Full verified prompt copied to clipboard.", "Prompt copiado para a área de transferência.");
      setTimeout(() => (copyBtn.textContent = say("Copy full prompt", "Copiar prompt")), 2000);
    } catch {
      if (copyStatus) copyStatus.textContent = say("Clipboard unavailable — use Download .txt.", "Área de transferência indisponível.");
    }
  });
  copyLinkBtn?.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(location.href);
      if (copyStatus) copyStatus.textContent = say("Direct link copied!", "Link direto copiado!");
    } catch {
      if (copyStatus) copyStatus.textContent = say("Could not copy link.", "Não foi possível copiar o link.");
    }
  });

  // Contact form char counters + async POST /api/contact
  const contactForm = document.getElementById("contact-form");
  if (contactForm) {
    const bindCounter = (field, counterId, max) => {
      const el = contactForm.elements[field];
      const out = document.getElementById(counterId);
      el?.addEventListener("input", () => {
        if (out) out.textContent = `${el.value.length}/${max}`;
      });
    };
    bindCounter("name", "count-name", 100);
    bindCounter("email", "count-email", 254);
    bindCounter("message", "count-message", 4000);

    contactForm.addEventListener("submit", async (e) => {
      e.preventDefault();
      const fb = document.getElementById("contact-feedback");
      const btn = document.getElementById("contact-submit-btn");
      if (btn) btn.disabled = true;
      try {
        const res = await fetch("/api/contact", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            name: contactForm.elements.name.value,
            email: contactForm.elements.email.value,
            topic: contactForm.elements.topic.value,
            message: contactForm.elements.message.value,
          }),
        });
        const data = await res.json();
        if (!res.ok) {
          if (fb) {
            fb.className = "contact-feedback is-error";
            fb.textContent = data.error || "Please review the fields.";
          }
        } else {
          if (fb) {
            fb.className = "contact-feedback is-ok";
            fb.textContent = data.message;
          }
          contactForm.reset();
        }
      } catch {
        if (fb) {
          fb.className = "contact-feedback is-error";
          fb.textContent = "Could not send message. Please retry.";
        }
      } finally {
        if (btn) btn.disabled = false;
      }
    });
  }

  observeVideos(document);
  syncLikesUI();
})();
"####;
