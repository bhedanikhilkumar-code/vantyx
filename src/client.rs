/// Embedded progressive-enhancement client script served at `/static/app.js`.
pub const APP_JS: &str = r####"(() => {
  const VX_BASE = window.__VANTYX_BASE__ || "";
  const VX_STATIC = !!window.__VANTYX_STATIC__;
  const vxRoute = (p) => VX_BASE + p + (VX_STATIC && !p.endsWith("/") ? "/" : "");
  const vxRelPath = () => {
    const p = location.pathname;
    if (VX_BASE && p.startsWith(VX_BASE)) {
      const r = p.slice(VX_BASE.length);
      return r.startsWith("/") ? r : "/" + r;
    }
    return p;
  };
  const LIKES_KEY = "vantyx:liked:v1";
  const RETURN_KEY = "vantyx:return:v1";
  const SEARCH_FOCUS_KEY = "vantyx:search-focus:v1";
  const BANNER_KEY = "vantyx:banner-dismissed:v1";
  const lang = document.documentElement.dataset.lang === "pt" ? "pt" : "en";
  const say = (en, pt) => (lang === "pt" ? pt : en);

  function normalizeQuery(input) {
    return String(input || "")
      .normalize("NFC")
      .replace(/[\u0000-\u001f\u007f]/g, " ")
      .replace(/\s+/g, " ")
      .trim()
      .slice(0, 120);
  }

  function readSingleParam(params, key) {
    const all = params.getAll(key);
    return all.length === 1 ? all[0] : undefined;
  }

  function parseCatalogState(search) {
    const params = new URLSearchParams(search || "");
    const t = readSingleParam(params, "type");
    const a = readSingleParam(params, "access");
    const c = readSingleParam(params, "category");
    const s = readSingleParam(params, "sort");
    const p = readSingleParam(params, "page");
    return {
      q: normalizeQuery(readSingleParam(params, "q") || ""),
      type: t === "Template" || t === "Component" ? t : "All",
      category: c && c.length <= 60 && !/[<>\x00-\x1f\x7f]/.test(c) ? c : "All designs",
      access: a === "Free" || a === "Premium" ? a : "All",
      sort: s === "Recent" || s === "Popular" ? s : "Featured",
      page: p && /^[1-9][0-9]{0,5}$/.test(p) ? Number(p) : 1,
    };
  }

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
      const lblEl = btn.querySelector("[data-like-label]");
      if (lblEl) {
        lblEl.textContent = on
          ? say("Liked", "Curtido")
          : say("Like design", "Curtir design");
      }
    });
  }

  // Keep active query parameters & hash when switching EN/PT language
  function syncLangLinks() {
    document.querySelectorAll('a[href="?lang=pt"], a[href="?lang=en"]').forEach((a) => {
      const target = a.getAttribute("href") === "?lang=pt" ? "pt" : "en";
      const p = new URLSearchParams(location.search);
      if (target === "pt") p.set("lang", "pt");
      else p.delete("lang");
      const qs = p.toString();
      a.setAttribute("href", location.pathname + (qs ? "?" + qs : "") + location.hash);
    });
  }
  syncLangLinks();

  document.addEventListener("click", (e) => {
    const rememberLink = e.target.closest("[data-remember-card]");
    if (rememberLink) {
      try {
        sessionStorage.setItem(
          RETURN_KEY,
          JSON.stringify({
            id: rememberLink.getAttribute("data-remember-card"),
            y: window.scrollY,
            url: location.pathname + location.search,
          })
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

  function restoreReturnScroll() {
    try {
      const rawRet = sessionStorage.getItem(RETURN_KEY);
      if (!rawRet) return;
      const ret = JSON.parse(rawRet);
      if (ret && ret.url === location.pathname + location.search && Number.isFinite(ret.y)) {
        sessionStorage.removeItem(RETURN_KEY);
        requestAnimationFrame(() => {
          document.getElementById("catalog-item-" + ret.id)?.focus({ preventScroll: true });
          window.scrollTo({ top: Math.max(0, ret.y), behavior: "instant" });
        });
      }
    } catch {}
  }

  restoreReturnScroll();
  window.addEventListener("pageshow", restoreReturnScroll);

  // Restore search input focus & caret position across navigations
  try {
    const focusId = sessionStorage.getItem(SEARCH_FOCUS_KEY);
    if (focusId) {
      sessionStorage.removeItem(SEARCH_FOCUS_KEY);
      const el = document.getElementById(focusId);
      if (el instanceof HTMLInputElement && el.value) {
        el.focus();
        el.setSelectionRange(el.value.length, el.value.length);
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
    measureHeaderBounds();
  });

  function escapeHtml(s) {
    return String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  }

  function renderCardHtml(item, idx, fromUrl) {
    const img = (item.media || []).find((m) => m.mime.startsWith("image/"));
    const vid = (item.media || []).find((m) => m.mime.startsWith("video/"));
    const href = `${vxRoute("/templates/" + encodeURIComponent(item.id))}?from=${encodeURIComponent(fromUrl)}${lang === "pt" ? "&lang=pt" : ""}`;
    const accessHtml =
      item.access === "Premium"
        ? `<span class="access-badge premium"><svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M11.56 3.27a.5.5 0 0 1 .88 0l2.95 5.6a1 1 0 0 0 1.52.3L21.18 5.5a.5.5 0 0 1 .8.52l-2.83 10.25a1 1 0 0 1-.96.73H5.81a1 1 0 0 1-.96-.73L2.02 6.02a.5.5 0 0 1 .8-.52l4.27 3.67a1 1 0 0 0 1.52-.3Z"/><path d="M5 21h14"/></svg><span>Premium</span></span>`
        : `<span class="access-badge free">${say("Free", "Grátis")}</span>`;
    return `
      <article class="design-card card-shape-${idx % 5}" data-item-id="${escapeHtml(item.itemId)}" data-slug="${escapeHtml(item.id)}">
        <a id="catalog-item-${escapeHtml(item.id)}" href="${href}" data-remember-card="${escapeHtml(item.id)}" aria-label="View ${escapeHtml(item.title)}${item.isNew ? ", New" : ""}">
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
        <button type="button" class="card-quick-view" data-quick-view data-slug="${escapeHtml(item.id)}" data-title="${escapeHtml(item.title)}" aria-label="Quick view ${escapeHtml(item.title)}">Quick view</button>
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

  // Exact header auto-hide threshold aligned to the bottom of the 2nd grid row
  const header = document.getElementById("site-header");
  const brand = document.getElementById("site-brand");
  let heroBottom = Infinity;
  let hideThreshold = Infinity;
  let lastY = window.scrollY;
  let headerRaf = 0;

  function computeHideThreshold(cards) {
    const valid = cards.filter((r) => Number.isFinite(r.top) && Number.isFinite(r.bottom));
    if (!valid.length) return Infinity;
    const minTop = Math.min(...valid.map((r) => r.top));
    const secondRowTop = Math.min(...valid.filter((r) => r.top > minTop + 2).map((r) => r.top));
    if (!Number.isFinite(secondRowTop)) return Infinity;
    return Math.max(...valid.filter((r) => Math.abs(r.top - secondRowTop) <= 2).map((r) => r.bottom));
  }

  function measureHeaderBounds() {
    const hero = document.querySelector("main .hero, main .library-hero");
    const gridEl = document.querySelector("#library > .catalog-grid");
    heroBottom = hero ? hero.getBoundingClientRect().bottom + window.scrollY : Infinity;
    if (gridEl && gridEl.children.length > 0) {
      const rects = Array.from(gridEl.children).map((el) => {
        const r = el.getBoundingClientRect();
        return { top: r.top + window.scrollY, bottom: r.bottom + window.scrollY };
      });
      hideThreshold = computeHideThreshold(rects);
    } else {
      hideThreshold = Infinity;
    }
  }

  function updateHeader() {
    headerRaf = 0;
    if (!header) return;
    const y = Math.max(0, window.scrollY);
    const h = header.getBoundingClientRect().height;
    const delta = y - lastY;
    if (Math.abs(delta) >= 4) lastY = y;
    header.classList.toggle("is-scrolled", y >= 24);
    brand?.classList.toggle("is-collapsed", y >= heroBottom - h);
    const focusedInside = header.contains(document.activeElement);
    const dialogOpen = !!document.querySelector("dialog[open]");
    const menuOpen = document.getElementById("mobile-navigation")?.hidden === false;
    if (menuOpen || focusedInside || dialogOpen || y <= hideThreshold - h || delta <= -4) {
      header.classList.remove("is-hidden");
    } else if (delta >= 4) {
      header.classList.add("is-hidden");
    }
  }

  function scheduleHeader() {
    if (!headerRaf) headerRaf = requestAnimationFrame(updateHeader);
  }
  measureHeaderBounds();
  document.fonts?.ready.then(measureHeaderBounds);
  window.addEventListener("scroll", scheduleHeader, { passive: true });
  window.addEventListener("resize", () => {
    measureHeaderBounds();
    scheduleHeader();
  });

  // Live debounced catalog engine with popstate sync, reqSeq guard, and retry alert
  const toolbar = document.getElementById("catalog-toolbar");
  const grid = document.getElementById("catalog-grid");
  const summary = document.getElementById("catalog-summary");
  const errorBox = document.getElementById("catalog-error");
  const retryBtn = document.getElementById("catalog-retry-btn");
  const loadMoreWrap = document.getElementById("load-more-wrap");
  const catalogMore = document.getElementById("catalog-more");
  const catalogEmpty = document.getElementById("catalog-empty");
  const libSearchInput = document.getElementById("library-catalog-search");
  const navSearch = document.getElementById("nav-search");

  let activeCategory = "All designs";
  let overflowIndex = 0;

  function setOverflowOpen(open) {
    const moreBtn = document.getElementById("category-more-btn");
    const overflowMenu = document.getElementById("category-overflow-menu");
    if (!moreBtn || !overflowMenu) return;
    overflowMenu.hidden = !open;
    moreBtn.setAttribute("aria-expanded", String(open));
    if (open) {
      const opts = Array.from(overflowMenu.querySelectorAll('[role="option"]'));
      if (opts.length) {
        overflowIndex = Math.max(0, opts.findIndex((el) => el.getAttribute("aria-selected") === "true"));
        setOverflowActive(opts, overflowIndex);
      }
      overflowMenu.style.transform = "";
      const mr = overflowMenu.getBoundingClientRect();
      let mdx = 0;
      if (mr.left < 12) mdx = 12 - mr.left;
      else if (mr.right > window.innerWidth - 12) mdx = (window.innerWidth - 12) - mr.right;
      if (mdx !== 0) overflowMenu.style.transform = `translateX(${mdx.toFixed(1)}px)`;
    }
  }

  function setOverflowActive(opts, idx) {
    opts.forEach((o, i) => o.classList.toggle("option-active", i === idx));
    const cur = opts[idx];
    if (cur) {
      const menu = document.getElementById("category-overflow-menu");
      if (menu) {
        if (cur.offsetTop < menu.scrollTop) menu.scrollTop = cur.offsetTop;
        else if (cur.offsetTop + cur.offsetHeight > menu.scrollTop + menu.clientHeight) {
          menu.scrollTop = cur.offsetTop + cur.offsetHeight - menu.clientHeight;
        }
      }
    }
  }

  // True width-measured ResizeObserver CategoryStrip (fits as many as genuinely fit)
  function layoutCategoryStrip() {
    const zone = document.getElementById("category-zone");
    const stripEl = document.getElementById("category-strip");
    const moreWrap = document.getElementById("category-more-wrap");
    const overflowMenu = document.getElementById("category-overflow-menu");
    if (!zone || !stripEl || !moreWrap || !overflowMenu) return;

    const allBtns = Array.from(stripEl.querySelectorAll("button"));
    overflowMenu.innerHTML = "";
    allBtns.forEach((b) => (b.hidden = false));
    moreWrap.hidden = true;

    const toolbarCenter = zone.parentElement;
    const sortWrap = toolbarCenter?.querySelector(".select-control");
    const sortW = sortWrap ? sortWrap.getBoundingClientRect().width + 14 : 130;
    const available = Math.max(120, (toolbarCenter?.clientWidth || 640) - sortW - 18);
    const moreBtnW = 42;
    const gap = 3;

    const widths = allBtns.map((b) => b.getBoundingClientRect().width);
    const totalW = widths.reduce((sum, w) => sum + w, 0) + Math.max(0, widths.length - 1) * gap;
    let fitCount = allBtns.length;
    if (totalW > available) {
      let used = 0;
      fitCount = 0;
      for (const w of widths) {
        const next = used + (fitCount > 0 ? gap : 0) + w;
        if (next + gap + moreBtnW > available) break;
        used = next;
        fitCount++;
      }
    }

    const hiddenBtns = [];
    allBtns.forEach((b, i) => {
      if (i >= fitCount) {
        b.hidden = true;
        hiddenBtns.push(b);
      }
    });

    const selectedInOverflow = hiddenBtns.some((b) => b.value === activeCategory && activeCategory !== "All designs");
    moreWrap.classList.toggle("has-selection", selectedInOverflow);

    if (hiddenBtns.length) {
      moreWrap.hidden = false;
      hiddenBtns.forEach((orig, i) => {
        const item = document.createElement("button");
        item.type = "button";
        item.id = `overflow-cat-${i}`;
        item.setAttribute("role", "option");
        item.setAttribute("aria-selected", String(orig.value === activeCategory));
        item.className = "select-option";
        item.dataset.value = orig.value;
        item.dataset.label = (orig.querySelector("span")?.textContent || "").toLowerCase();
        item.innerHTML = orig.innerHTML + (orig.value === activeCategory ? `<span class="select-check" aria-hidden="true">✓</span>` : "");
        item.addEventListener("pointermove", () => {
          overflowIndex = i;
          setOverflowActive(Array.from(overflowMenu.querySelectorAll('[role="option"]')), i);
        });
        item.addEventListener("click", () => {
          setOverflowOpen(false);
          if (window.__vantyxApplyCategory) window.__vantyxApplyCategory(orig.value);
        });
        overflowMenu.appendChild(item);
      });
    }
  }

  const moreBtn = document.getElementById("category-more-btn");
  const overflowMenu = document.getElementById("category-overflow-menu");
  const moreWrap = document.getElementById("category-more-wrap");
  moreBtn?.addEventListener("click", (e) => {
    e.stopPropagation();
    setOverflowOpen(overflowMenu?.hidden === true);
  });
  moreBtn?.addEventListener("keydown", (e) => {
    if (!overflowMenu) return;
    const opts = Array.from(overflowMenu.querySelectorAll('[role="option"]'));
    const isOpen = !overflowMenu.hidden;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      if (!isOpen) setOverflowOpen(true);
      else if (opts.length) {
        overflowIndex = (overflowIndex + (e.key === "ArrowDown" ? 1 : -1) + opts.length) % opts.length;
        setOverflowActive(opts, overflowIndex);
      }
    } else if (isOpen && (e.key === "Home" || e.key === "End")) {
      e.preventDefault();
      overflowIndex = e.key === "Home" ? 0 : Math.max(0, opts.length - 1);
      setOverflowActive(opts, overflowIndex);
    } else if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      if (isOpen && opts[overflowIndex]) opts[overflowIndex].click();
      else setOverflowOpen(true);
    } else if (e.key === "Escape" && isOpen) {
      e.preventDefault();
      setOverflowOpen(false);
    } else if (isOpen && e.key.length === 1) {
      const found = opts.findIndex((o) => (o.dataset.label || "").startsWith(e.key.toLowerCase()));
      if (found >= 0) {
        e.preventDefault();
        overflowIndex = found;
        setOverflowActive(opts, overflowIndex);
      }
    }
  });

  if (toolbar && grid) {
    const basePath = toolbar.dataset.basePath || "/library";
    const isHome = toolbar.dataset.home === "1";
    let state = parseCatalogState(location.search);
    activeCategory = state.category;

    let ctrl;
    let debounceTimer;
    let loadingMore = false;
    let reqSeq = 0;

    // Cache category icon SVGs from SSR strip so live updates preserve every icon
    const categoryIcons = new Map();
    const captureCategoryIcons = (root) => {
      root?.querySelectorAll("[data-filter-cat]").forEach((btn) => {
        const name = btn.getAttribute("data-filter-cat");
        const svg = btn.querySelector("svg");
        if (name && svg && !categoryIcons.has(name)) {
          categoryIcons.set(name, svg.outerHTML);
        }
      });
    };
    const defaultCatIcon = `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M12.6 2.6A2 2 0 0 0 11.2 2H4a2 2 0 0 0-2 2v7.2a2 2 0 0 0 .6 1.4l8.7 8.7a2.4 2.4 0 0 0 3.4 0l6.6-6.6a2.4 2.4 0 0 0 0-3.4Z"/></svg>`;
    const getCatIcon = (name) => categoryIcons.get(name) || defaultCatIcon;
    captureCategoryIcons(document.getElementById("category-strip"));

    // Custom accessible combobox controller for Sort, Access, and mobile Category
    const comboboxes = Array.from(toolbar.querySelectorAll("[data-combobox]"));
    const closeAllComboboxes = (except = null) => {
      comboboxes.forEach((box) => {
        if (box === except) return;
        const trig = box.querySelector('[role="combobox"]');
        const list = box.querySelector('[role="listbox"]');
        trig?.setAttribute("aria-expanded", "false");
        if (list) list.hidden = true;
      });
    };

    const clampPopover = (list) => {
      if (!list) return;
      list.style.transform = "";
      list.style.maxWidth = `${Math.max(160, window.innerWidth - 24)}px`;
      const r = list.getBoundingClientRect();
      const pad = 12;
      let dx = 0;
      if (r.left < pad) dx = pad - r.left;
      else if (r.right > window.innerWidth - pad) dx = (window.innerWidth - pad) - r.right;
      if (dx !== 0) list.style.transform = `translateX(${dx.toFixed(1)}px)`;
    };

    const setComboActive = (list, idx) => {
      const opts = Array.from(list.querySelectorAll('[role="option"]'));
      opts.forEach((o, i) => o.classList.toggle("option-active", i === idx));
      const cur = opts[idx];
      if (cur) {
        if (cur.offsetTop < list.scrollTop) list.scrollTop = cur.offsetTop;
        else if (cur.offsetTop + cur.offsetHeight > list.scrollTop + list.clientHeight) {
          list.scrollTop = cur.offsetTop + cur.offsetHeight - list.clientHeight;
        }
      }
    };

    const syncComboboxValue = (box, value) => {
      if (!box) return;
      const trig = box.querySelector('[role="combobox"]');
      const list = box.querySelector('[role="listbox"]');
      if (!trig || !list) return;
      const opts = Array.from(list.querySelectorAll('[role="option"]'));
      let matched = null;
      opts.forEach((opt) => {
        const isSel = opt.getAttribute("data-combo-value") === value;
        opt.setAttribute("aria-selected", String(isSel));
        if (isSel) matched = opt;
      });
      if (matched) {
        const iconSlot = trig.querySelector("[data-combo-icon]");
        const labelSlot = trig.querySelector("[data-combo-label]");
        const optIcon = matched.querySelector(".select-option-icon");
        const optLabel = matched.children[1]?.textContent || value;
        if (iconSlot && optIcon) iconSlot.innerHTML = optIcon.innerHTML;
        if (labelSlot) labelSlot.textContent = optLabel;
      }
    };

    const applyComboSelection = (name, value) => {
      if (name === "sort") state.sort = value;
      else if (name === "access") state.access = value;
      else if (name === "category") state.category = value;
      state.page = 1;
      closeAllComboboxes();
      setOverflowOpen(false);
      refreshCatalog("push");
    };

    comboboxes.forEach((box) => {
      const name = box.getAttribute("data-combobox");
      const trig = box.querySelector('[role="combobox"]');
      const list = box.querySelector('[role="listbox"]');
      if (!trig || !list) return;
      let activeIdx = 0;

      const openList = (open) => {
        if (open) {
          closeAllComboboxes(box);
          setOverflowOpen(false);
        }
        list.hidden = !open;
        trig.setAttribute("aria-expanded", String(open));
        if (open) {
          const opts = Array.from(list.querySelectorAll('[role="option"]'));
          activeIdx = Math.max(0, opts.findIndex((o) => o.getAttribute("aria-selected") === "true"));
          setComboActive(list, activeIdx);
          clampPopover(list);
        } else {
          list.style.transform = "";
        }
      };

      trig.addEventListener("click", (e) => {
        e.stopPropagation();
        openList(list.hidden);
      });

      trig.addEventListener("keydown", (e) => {
        const opts = Array.from(list.querySelectorAll('[role="option"]'));
        const isOpen = !list.hidden;
        if (e.key === "ArrowDown" || e.key === "ArrowUp") {
          e.preventDefault();
          if (!isOpen) openList(true);
          else if (opts.length) {
            activeIdx = (activeIdx + (e.key === "ArrowDown" ? 1 : -1) + opts.length) % opts.length;
            setComboActive(list, activeIdx);
          }
        } else if (isOpen && (e.key === "Home" || e.key === "End")) {
          e.preventDefault();
          activeIdx = e.key === "Home" ? 0 : Math.max(0, opts.length - 1);
          setComboActive(list, activeIdx);
        } else if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          if (isOpen && opts[activeIdx]) {
            applyComboSelection(name, opts[activeIdx].getAttribute("data-combo-value"));
          } else {
            openList(true);
          }
        } else if (e.key === "Escape" && isOpen) {
          e.preventDefault();
          openList(false);
        } else if (e.key === "Tab" && isOpen) {
          openList(false);
        } else if (isOpen && e.key.length === 1) {
          const ch = e.key.toLowerCase();
          const found = opts.findIndex((o) => (o.children[1]?.textContent || "").trim().toLowerCase().startsWith(ch));
          if (found >= 0) {
            e.preventDefault();
            activeIdx = found;
            setComboActive(list, activeIdx);
          }
        }
      });

      list.addEventListener("pointermove", (e) => {
        const opt = e.target.closest('[role="option"]');
        if (!opt) return;
        const opts = Array.from(list.querySelectorAll('[role="option"]'));
        const idx = opts.indexOf(opt);
        if (idx >= 0) {
          activeIdx = idx;
          setComboActive(list, idx);
        }
      });

      list.addEventListener("click", (e) => {
        const opt = e.target.closest('[role="option"]');
        if (!opt) return;
        e.stopPropagation();
        applyComboSelection(name, opt.getAttribute("data-combo-value"));
        trig.focus();
      });
    });

    function buildQs(includePage = true) {
      const p = new URLSearchParams();
      if (lang === "pt") p.set("lang", "pt");
      if (state.q) p.set("q", state.q);
      if (state.type !== "All") p.set("type", state.type);
      if (state.category !== "All designs") p.set("category", state.category);
      if (state.access !== "All") p.set("access", state.access);
      if (state.sort !== "Featured") p.set("sort", state.sort);
      if (includePage && state.page > 1) p.set("page", String(state.page));
      return p.toString();
    }

    function syncToolbarUI(categoryList) {
      activeCategory = state.category;
      toolbar.querySelectorAll("[data-filter-type]").forEach((b) => {
        b.setAttribute("aria-pressed", String(b.getAttribute("data-filter-type") === state.type));
      });
      syncComboboxValue(toolbar.querySelector('[data-combobox="sort"]'), state.sort);
      syncComboboxValue(toolbar.querySelector('[data-combobox="access"]'), state.access);
      if (libSearchInput && libSearchInput.value !== state.q) libSearchInput.value = state.q;
      if (navSearch && navSearch.value !== state.q) navSearch.value = state.q;

      const strip = document.getElementById("category-strip");
      const mobileList = document.getElementById("mobile-cat-listbox");
      if (Array.isArray(categoryList)) {
        if (strip) {
          strip.innerHTML = categoryList
            .map((c) => {
              const lbl = c.name === "All designs" ? say("All", "Todas") : c.label;
              const icon = getCatIcon(c.name);
              return `<button type="submit" name="category" value="${escapeHtml(c.name)}" data-filter-cat="${escapeHtml(c.name)}" aria-pressed="${c.selected}">${icon}<span>${escapeHtml(lbl)}</span><small class="category-count">${c.count}</small></button>`;
            })
            .join("");
          layoutCategoryStrip();
        }
        if (mobileList) {
          mobileList.innerHTML = categoryList
            .map((c) => {
              const lbl = c.name === "All designs" ? say("All", "Todas") : c.label;
              const icon = getCatIcon(c.name);
              return `<button type="button" class="select-option" role="option" data-combo-value="${escapeHtml(c.name)}" aria-selected="${c.selected}"><span class="select-option-icon">${icon}</span><span>${escapeHtml(lbl)}</span><small class="category-count">${c.count}</small></button>`;
            })
            .join("");
        }
      }
      syncComboboxValue(toolbar.querySelector('[data-combobox="category"]'), state.category);
    }

    async function refreshCatalog(historyMode = "push") {
      if (ctrl) ctrl.abort();
      ctrl = new AbortController();
      const mySeq = ++reqSeq;
      const qs = buildQs(true);
      const nextUrl = basePath + (qs ? "?" + qs : "");
      if (nextUrl !== location.pathname + location.search && historyMode !== "none") {
        history[historyMode === "replace" ? "replaceState" : "pushState"](history.state, "", nextUrl);
      }
      grid.classList.add("catalog-pending");
      grid.setAttribute("aria-busy", "true");
      if (errorBox) errorBox.hidden = true;
      if (summary) summary.textContent = say("Updating results…", "Atualizando resultados…");

      try {
        let data;
        if (typeof window.__VANTYX_FETCH_CATALOG__ === "function") {
          data = await window.__VANTYX_FETCH_CATALOG__(qs, isHome);
        } else {
          const signal = typeof AbortSignal.any === "function" && typeof AbortSignal.timeout === "function"
            ? AbortSignal.any([ctrl.signal, AbortSignal.timeout(12000)])
            : ctrl.signal;
          const res = await fetch(`${VX_BASE}/api/catalog?${qs}${qs ? "&" : ""}home=${isHome ? "1" : "0"}`, {
            cache: "no-store",
            signal,
          });
          if (!res.ok) throw new Error("fetch failed");
          data = await res.json();
        }
        if (mySeq !== reqSeq || ctrl.signal.aborted) return;

        grid.innerHTML = data.items.map((it, i) => renderCardHtml(it, i, nextUrl)).join("");
        syncToolbarUI(data.category_list);
        syncLangLinks();
        syncLikesUI();
        observeVideos(grid);
        measureHeaderBounds();
        if (summary) summary.textContent = say(`${data.items.length} items loaded, ${data.total} matching.`, `${data.items.length} itens carregados, ${data.total} encontrados.`);
        if (catalogEmpty) catalogEmpty.hidden = data.total !== 0;

        if (catalogMore) {
          if (isHome && data.total > data.items.length) {
            catalogMore.hidden = false;
            catalogMore.innerHTML = `<a class="button secondary" href="${vxRoute("/library")}${qs ? "?" + qs : ""}">${say(`Explore all ${data.total} prompts`, `Explorar todos os ${data.total} prompts`)}</a>`;
          } else {
            catalogMore.hidden = true;
          }
        }
        if (loadMoreWrap) {
          if (!isHome && data.hasMore) {
            loadMoreWrap.hidden = false;
            loadMoreWrap.dataset.nextPage = String(data.page + 1);
            loadMoreWrap.dataset.total = String(data.total);
            const baseQs = buildQs(false);
            const nextQs = baseQs + (baseQs ? "&" : "") + `page=${data.page + 1}`;
            loadMoreWrap.innerHTML = `<a class="button secondary small" id="load-more-btn" href="${vxRoute("/library")}?${nextQs}">Load more (${data.items.length}/${data.total})</a>`;
          } else {
            loadMoreWrap.hidden = true;
          }
        }
      } catch (err) {
        if (err && err.name === "AbortError") return;
        if (mySeq === reqSeq) {
          if (errorBox) errorBox.hidden = false;
          if (summary) summary.textContent = say("Library unavailable", "Biblioteca indisponível");
        }
      } finally {
        if (mySeq === reqSeq) {
          grid.classList.remove("catalog-pending");
          grid.setAttribute("aria-busy", "false");
          loadingMore = false;
        }
      }
    }

    retryBtn?.addEventListener("click", () => refreshCatalog("none"));

    window.addEventListener("popstate", () => {
      clearTimeout(debounceTimer);
      closeAllComboboxes();
      setOverflowOpen(false);
      state = parseCatalogState(location.search);
      syncLangLinks();
      refreshCatalog("none");
      restoreReturnScroll();
    });

    toolbar.addEventListener("submit", (e) => {
      e.preventDefault();
      clearTimeout(debounceTimer);
      const submitter = e.submitter;
      if (submitter?.name === "type") state.type = submitter.value;
      if (submitter?.name === "category") state.category = submitter.value;
      state.page = 1;
      closeAllComboboxes();
      refreshCatalog("push");
    });

    document.querySelector("[data-live-search-form]")?.addEventListener("submit", (e) => {
      e.preventDefault();
      clearTimeout(debounceTimer);
      state.q = normalizeQuery(libSearchInput?.value || "");
      state.page = 1;
      closeAllComboboxes();
      refreshCatalog("push");
    });

    const clearAllFilters = (e) => {
      e?.preventDefault();
      clearTimeout(debounceTimer);
      state = { q: "", type: "All", category: "All designs", access: "All", sort: "Featured", page: 1 };
      if (libSearchInput) libSearchInput.value = "";
      if (navSearch) navSearch.value = "";
      closeAllComboboxes();
      setOverflowOpen(false);
      refreshCatalog("push");
    };
    document.getElementById("clear-filters-btn")?.addEventListener("click", clearAllFilters);
    document.addEventListener("click", (e) => {
      if (e.target.closest("[data-empty-clear]")) clearAllFilters(e);
    });

    window.__vantyxCloseComboboxes = closeAllComboboxes;

    // Save focus key before navigating from nav search bar
    document.querySelector("[data-nav-search-form]")?.addEventListener("submit", () => {
      try {
        if (document.activeElement?.id) sessionStorage.setItem(SEARCH_FOCUS_KEY, document.activeElement.id);
      } catch {}
    });

    // 250ms debounced search
    const onSearchInput = (val) => {
      const nextQ = normalizeQuery(val);
      clearTimeout(debounceTimer);
      if (nextQ === state.q) return;
      state.q = nextQ;
      state.page = 1;
      debounceTimer = setTimeout(() => refreshCatalog("replace"), 250);
    };
    libSearchInput?.addEventListener("input", (e) => onSearchInput(e.target.value));
    if (isHome) navSearch?.addEventListener("input", (e) => onSearchInput(e.target.value));

    if (!isHome && loadMoreWrap && "IntersectionObserver" in window) {
      const lmObserver = new IntersectionObserver(
        (entries) => {
          if (entries.some((e) => e.isIntersecting) && !loadMoreWrap.hidden && !loadingMore) {
            const nextP = Number(loadMoreWrap.dataset.nextPage || "0");
            if (nextP > state.page) {
              loadingMore = true;
              state.page = nextP;
              refreshCatalog("replace");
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
          refreshCatalog("replace");
        }
      });
    }

    window.__vantyxApplyCategory = (catName) => {
      state.category = catName;
      state.page = 1;
      refreshCatalog("push");
    };

    // Hydrate filtered URL params automatically in static hosting mode (e.g. GitHub Pages)
    if (VX_STATIC && location.search && (state.q || state.type !== "All" || state.category !== "All designs" || state.access !== "All" || state.sort !== "Featured" || state.page > 1)) {
      refreshCatalog("none");
    }
  }

  if (document.getElementById("category-zone")) {
    const ro = typeof ResizeObserver === "function" ? new ResizeObserver(layoutCategoryStrip) : null;
    const zoneEl = document.getElementById("category-zone");
    if (zoneEl?.parentElement) ro?.observe(zoneEl.parentElement);
    window.addEventListener("resize", layoutCategoryStrip);
    document.fonts?.ready.then(layoutCategoryStrip);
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
      const likesQs = "ids=" + encodeURIComponent(liked.join(",")) + "&page=5";
      const loader = typeof window.__VANTYX_FETCH_CATALOG__ === "function"
        ? window.__VANTYX_FETCH_CATALOG__(likesQs, false)
        : fetch(`${VX_BASE}/api/catalog?${likesQs}`).then((r) => r.json());
      loader
        .then((data) => {
          const items = Array.isArray(data.items) ? data.items : [];
          if (!items.length) {
            likedEmpty.hidden = false;
            return;
          }
          likedGrid.innerHTML = items.map((it, i) => renderCardHtml(it, i, vxRoute("/liked"))).join("");
          observeVideos(likedGrid);
          syncLikesUI();
        })
        .catch(() => {
          likedEmpty.hidden = false;
        });
    }
  }

  // Cmd/Ctrl+K search shortcut & native dialog light-dismiss fallback
  const bindDialogLightDismiss = (dlg) => {
    if (!dlg || "closedBy" in HTMLDialogElement.prototype) return;
    const outside = (e) => {
      const r = dlg.getBoundingClientRect();
      return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
    };
    let downOut = false;
    dlg.addEventListener("pointerdown", (e) => (downOut = outside(e)));
    dlg.addEventListener("pointerup", (e) => {
      if (downOut && outside(e)) dlg.close();
    });
  };

  const searchDialog = document.getElementById("search-dialog");
  const mobileSearchBtn = document.getElementById("mobile-search-btn");
  const searchDialogClose = document.getElementById("search-dialog-close");
  mobileSearchBtn?.addEventListener("click", () => searchDialog?.showModal());
  searchDialogClose?.addEventListener("click", () => searchDialog?.close());
  bindDialogLightDismiss(searchDialog);

  // Privacy choices dialog
  const privacyDialog = document.getElementById("privacy-dialog");
  const privacyOpenBtn = document.getElementById("privacy-open-btn");
  const privacyCloseBtn = document.getElementById("privacy-dialog-close");
  const privacyStatus = document.getElementById("privacy-status");
  privacyOpenBtn?.addEventListener("click", () => {
    if (privacyStatus) privacyStatus.textContent = "";
    privacyDialog?.showModal();
  });
  privacyCloseBtn?.addEventListener("click", () => privacyDialog?.close());
  bindDialogLightDismiss(privacyDialog);

  document.getElementById("privacy-clear-likes")?.addEventListener("click", () => {
    try { localStorage.removeItem(LIKES_KEY); } catch {}
    syncLikesUI();
    const lg = document.getElementById("liked-grid");
    const le = document.getElementById("liked-empty");
    if (lg && le) {
      lg.innerHTML = "";
      le.hidden = false;
    }
    if (privacyStatus) {
      privacyStatus.textContent = say("Saved liked designs cleared.", "Designs curtidos removidos.");
    }
  });
  document.getElementById("privacy-reset-banner")?.addEventListener("click", () => {
    try { sessionStorage.removeItem(BANNER_KEY); } catch {}
    if (banner) banner.hidden = false;
    measureHeaderBounds();
    if (privacyStatus) {
      privacyStatus.textContent = say("Announcement banner restored.", "Banner restaurado.");
    }
  });

  // Live .nav-current highlight for #how-it-works links
  const mainNav = document.getElementById("main-nav");
  if (mainNav) {
    const syncHashNav = () => {
      if (vxRelPath() === "/" && location.hash === "#how-it-works") {
        mainNav.querySelectorAll("a[data-nav]").forEach((a) => {
          a.classList.toggle("nav-current", a.getAttribute("data-nav") === "how-it-works");
        });
      }
    };
    syncHashNav();
    window.addEventListener("hashchange", syncHashNav);
    document.querySelectorAll('a[href$="#how-it-works"]').forEach((link) => {
      link.addEventListener("click", () => {
        if (vxRelPath() === "/") {
          mainNav.querySelectorAll("a[data-nav]").forEach((a) => {
            a.classList.toggle("nav-current", a.getAttribute("data-nav") === "how-it-works");
          });
        }
      });
    });
  }

  const mobileMenuBtn = document.getElementById("mobile-menu-btn");
  const mobileNav = document.getElementById("mobile-navigation");
  const positionMobileNav = () => {
    if (!mobileNav || mobileNav.hidden || !header) return;
    const bottom = Math.max(0, Math.round(header.getBoundingClientRect().bottom));
    mobileNav.style.top = `${bottom + 8}px`;
  };
  mobileMenuBtn?.addEventListener("click", (e) => {
    e.stopPropagation();
    const open = mobileNav.hidden;
    mobileNav.hidden = !open;
    mobileMenuBtn.setAttribute("aria-expanded", String(open));
    if (open) {
      window.__vantyxCloseComboboxes?.();
      setOverflowOpen(false);
      positionMobileNav();
    }
  });
  window.addEventListener("scroll", positionMobileNav, { passive: true });
  window.addEventListener("resize", () => {
    positionMobileNav();
    if (overflowMenu && !overflowMenu.hidden) {
      overflowMenu.style.transform = "";
      const mr = overflowMenu.getBoundingClientRect();
      let mdx = 0;
      if (mr.left < 12) mdx = 12 - mr.left;
      else if (mr.right > window.innerWidth - 12) mdx = (window.innerWidth - 12) - mr.right;
      if (mdx !== 0) overflowMenu.style.transform = `translateX(${mdx.toFixed(1)}px)`;
    }
  });

  document.addEventListener("keydown", (e) => {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      if (window.matchMedia("(max-width: 999px)").matches && searchDialog) searchDialog.showModal();
      else (libSearchInput || navSearch)?.focus();
    }
    if (e.key === "Escape") {
      setOverflowOpen(false);
      window.__vantyxCloseComboboxes?.();
      if (mobileNav) mobileNav.hidden = true;
      mobileMenuBtn?.setAttribute("aria-expanded", "false");
    }
    if (e.key === "Tab") {
      header?.classList.remove("is-hidden");
    }
  });
  document.addEventListener("click", (e) => {
    if (moreWrap && !moreWrap.contains(e.target)) setOverflowOpen(false);
    if (!e.target.closest("[data-combobox]")) window.__vantyxCloseComboboxes?.();
    if (mobileNav && !mobileNav.contains(e.target) && e.target !== mobileMenuBtn) {
      mobileNav.hidden = true;
      mobileMenuBtn?.setAttribute("aria-expanded", "false");
    }
  });

  // Interactive pointer parallax on true 3D isometric chrome cubes
  const heroEl = document.getElementById("hero");
  const cubes = Array.from(document.querySelectorAll("#chrome-stage .css-cube"));
  if (heroEl && cubes.length && !window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    heroEl.addEventListener("pointermove", (e) => {
      if (e.pointerType === "touch") return;
      const r = heroEl.getBoundingClientRect();
      const nx = (e.clientX - r.left) / r.width - 0.5;
      const ny = (e.clientY - r.top) / r.height - 0.5;
      cubes.forEach((cube, i) => {
        const depth = ((i % 4) + 1) * 10;
        const rx = 24 - ny * (10 + (i % 3) * 4);
        const ry = -34 + nx * (14 + (i % 3) * 4);
        const rz = 12 + (i % 5) * 3 - 6;
        cube.style.transform = `translate3d(${(-nx * depth).toFixed(1)}px, ${(-ny * depth).toFixed(1)}px, 0) rotateX(${rx.toFixed(1)}deg) rotateY(${ry.toFixed(1)}deg) rotate(${rz.toFixed(1)}deg)`;
      });
    });
  }

  // Interactive ?hero=rocks floating stone canvas stage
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
  const pauseSvg = `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><rect x="14" y="3" width="5" height="18" rx="1"/><rect x="5" y="3" width="5" height="18" rx="1"/></svg>`;
  const playSvg = `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><polygon points="6 3 20 12 6 21 6 3"/></svg>`;
  motionToggle?.addEventListener("click", () => {
    const paused = mosaic?.classList.toggle("is-paused") || false;
    motionToggle.setAttribute("aria-pressed", String(paused));
    motionToggle.setAttribute("aria-label", paused ? "Play background motion" : "Pause background motion");
    motionToggle.innerHTML = paused ? playSvg : pauseSvg;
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
      const orig = copyLinkBtn.innerHTML;
      copyLinkBtn.textContent = say("Copied!", "Copiado!");
      if (copyStatus) copyStatus.textContent = say("Direct link copied!", "Link direto copiado!");
      setTimeout(() => (copyLinkBtn.innerHTML = orig), 2000);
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
      if (VX_STATIC) {
        const name = contactForm.elements.name.value.trim();
        const email = contactForm.elements.email.value.trim();
        const message = contactForm.elements.message.value.trim();
        if (!name || !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email) || !message) {
          if (fb) {
            fb.className = "contact-feedback is-error";
            fb.textContent = "Please fill in a valid name, email, and message.";
          }
        } else {
          if (fb) {
            fb.className = "contact-feedback is-ok";
            fb.textContent = "Validated locally! Static GitHub Pages preview has no backend — open an issue on GitHub or run `vantyx` locally for live API submission.";
          }
          contactForm.reset();
        }
        if (btn) btn.disabled = false;
        return;
      }
      try {
        const res = await fetch(`${VX_BASE}/api/contact`, {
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
