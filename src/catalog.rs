use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use unicode_normalization::UnicodeNormalization;

pub const PAGE_SIZE: usize = 20;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CatalogMedia {
    pub url: String,
    pub mime: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogItem {
    pub id: String,
    pub item_id: String,
    pub title: String,
    pub description: String,
    #[serde(rename = "type")]
    pub item_type: String,
    pub category: String,
    pub categories: Vec<String>,
    pub access: String,
    #[serde(default)]
    pub is_new: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    pub editorial_order: usize,
    #[serde(default)]
    pub media: Vec<CatalogMedia>,
    #[serde(default)]
    pub likes: usize,
    pub accent: String,
    pub bg_tone: String,
    pub surface_tone: String,
    pub heading_font: String,
    pub body_font: String,
    pub prompt: String,
    pub prompt_score: u8,
    pub prompt_verified: bool,
    pub prompt_hash: String,
    #[serde(default)]
    pub visual_verified: bool,
    #[serde(default)]
    pub visual_score: u8,
    #[serde(default)]
    pub visual_notes: String,
}

impl CatalogItem {
    pub fn image_url(&self) -> Option<&str> {
        self.media
            .iter()
            .find(|m| m.mime.starts_with("image/"))
            .map(|m| m.url.as_str())
    }

    pub fn video_url(&self) -> Option<&str> {
        self.media
            .iter()
            .find(|m| m.mime.starts_with("video/"))
            .map(|m| m.url.as_str())
    }

    pub fn categories_joined(&self) -> String {
        self.categories.join(", ")
    }

    pub fn is_premium(&self) -> bool {
        self.access == "Premium"
    }

    pub fn card_shape(&self, idx: &usize) -> usize {
        idx % 5
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawCatalog {
    pub name: String,
    pub version: String,
    pub base_categories: Vec<String>,
    pub sort_orders: HashMap<String, Vec<String>>,
    pub items: Vec<CatalogItem>,
}

#[derive(Debug, Clone)]
pub struct CatalogStore {
    pub name: String,
    pub version: String,
    pub base_categories: Vec<String>,
    pub items: Vec<CatalogItem>,
    sort_ranks: HashMap<String, HashMap<String, usize>>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct CatalogQuery {
    pub q: Option<String>,
    #[serde(rename = "type")]
    pub item_type: Option<String>,
    pub category: Option<String>,
    pub access: Option<String>,
    pub sort: Option<String>,
    pub page: Option<usize>,
    pub home: Option<u8>,
    pub ids: Option<String>,
    pub lang: Option<String>,
    pub hero: Option<String>,
    pub from: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NormalizedState {
    pub q: String,
    #[serde(rename = "type")]
    pub item_type: String,
    pub category: String,
    pub access: String,
    pub sort: String,
    pub page: usize,
}

impl NormalizedState {
    pub fn to_query_string_with_lang(&self, lang: &str) -> String {
        let mut pairs = Vec::new();
        if lang == "pt" {
            pairs.push("lang=pt".to_string());
        }
        if !self.q.is_empty() {
            pairs.push(format!("q={}", url_encode(&self.q)));
        }
        if self.item_type != "All" {
            pairs.push(format!("type={}", url_encode(&self.item_type)));
        }
        if self.category != "All designs" {
            pairs.push(format!("category={}", url_encode(&self.category)));
        }
        if self.access != "All" {
            pairs.push(format!("access={}", url_encode(&self.access)));
        }
        if self.sort == "Recent" || self.sort == "Popular" {
            pairs.push(format!("sort={}", url_encode(&self.sort)));
        }
        if self.page > 1 {
            pairs.push(format!("page={}", self.page));
        }
        pairs.join("&")
    }

    pub fn to_query_string(&self) -> String {
        self.to_query_string_with_lang("en")
    }

    pub fn href(&self, base: &str) -> String {
        let qs = self.to_query_string();
        if qs.is_empty() {
            base.to_string()
        } else {
            format!("{base}?{qs}")
        }
    }

    pub fn next_page_href(&self, base: &str) -> String {
        let mut next = self.clone();
        next.page += 1;
        next.href(base)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CategoryCount {
    pub name: String,
    pub label: String,
    pub count: usize,
    pub selected: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogPage {
    pub items: Vec<CatalogItem>,
    pub total: usize,
    pub pages: usize,
    pub page: usize,
    pub has_more: bool,
    pub counts: HashMap<String, usize>,
    pub category_list: Vec<CategoryCount>,
    pub state: NormalizedState,
}

#[derive(Debug, Clone, Serialize)]
pub struct CatalogStats {
    pub total: usize,
    pub free: usize,
    pub premium: usize,
    pub templates: usize,
    pub components: usize,
    pub categories: usize,
    pub verified: usize,
    pub visual_verified: usize,
}

impl CatalogStore {
    pub fn from_json_str(json: &str) -> Result<Self, serde_json::Error> {
        let raw: RawCatalog = serde_json::from_str(json)?;
        let mut sort_ranks = HashMap::new();
        for (key, list) in &raw.sort_orders {
            let map: HashMap<String, usize> = list
                .iter()
                .enumerate()
                .map(|(idx, id)| (id.clone(), idx))
                .collect();
            sort_ranks.insert(key.clone(), map);
        }
        Ok(Self {
            name: raw.name,
            version: raw.version,
            base_categories: raw.base_categories,
            items: raw.items,
            sort_ranks,
        })
    }

    pub fn stats(&self) -> CatalogStats {
        let mut cats = HashSet::new();
        for item in &self.items {
            for c in &item.categories {
                cats.insert(c.as_str());
            }
        }
        CatalogStats {
            total: self.items.len(),
            free: self.items.iter().filter(|i| i.access == "Free").count(),
            premium: self.items.iter().filter(|i| i.access == "Premium").count(),
            templates: self.items.iter().filter(|i| i.item_type == "Template").count(),
            components: self.items.iter().filter(|i| i.item_type == "Component").count(),
            categories: cats.len(),
            verified: self.items.iter().filter(|i| i.prompt_verified).count(),
            visual_verified: self.items.iter().filter(|i| i.visual_verified).count(),
        }
    }

    pub fn get_by_slug(&self, slug: &str) -> Option<&CatalogItem> {
        self.items.iter().find(|i| i.id == slug)
    }

    pub fn all_verified_count(&self) -> usize {
        self.items.iter().filter(|i| i.prompt_verified).count()
    }

    pub fn all_visual_verified_count(&self) -> usize {
        self.items.iter().filter(|i| i.visual_verified).count()
    }

    pub fn sort_rank(&self, sort: &str, id: &str) -> usize {
        let fallback = self
            .items
            .iter()
            .find(|i| i.id == id)
            .map(|i| 10_000 + i.editorial_order)
            .unwrap_or(99_999);
        self.sort_ranks
            .get(sort)
            .and_then(|m| m.get(id).copied())
            .unwrap_or(fallback)
    }

    pub fn related(&self, target: &CatalogItem, limit: usize) -> Vec<CatalogItem> {
        let mut same_cat = Vec::new();
        let mut same_type = Vec::new();
        let mut rest = Vec::new();

        for item in &self.items {
            if item.id == target.id {
                continue;
            }
            if item.categories.iter().any(|c| target.categories.contains(c)) {
                same_cat.push(item.clone());
            } else if item.item_type == target.item_type {
                same_type.push(item.clone());
            } else {
                rest.push(item.clone());
            }
        }
        same_cat.extend(same_type);
        same_cat.extend(rest);
        same_cat.truncate(limit);
        same_cat
    }

    pub fn normalize_state(&self, query: &CatalogQuery) -> NormalizedState {
        let q = normalize_query(query.q.as_deref().unwrap_or(""));
        let item_type = match query.item_type.as_deref() {
            Some("Template") => "Template",
            Some("Component") => "Component",
            _ => "All",
        }
        .to_string();
        let access = match query.access.as_deref() {
            Some("Free") => "Free",
            Some("Premium") => "Premium",
            _ => "All",
        }
        .to_string();
        let sort = match query.sort.as_deref() {
            Some("Recent") => "Recent",
            Some("Popular") => "Popular",
            _ => "Featured",
        }
        .to_string();
        let category = match query.category.as_deref() {
            Some(c)
                if !c.is_empty()
                    && c.chars().count() <= 60
                    && !c.chars().any(|ch| ch.is_control() || ch == '<' || ch == '>') =>
            {
                c.to_string()
            }
            _ => "All designs".to_string(),
        };
        let page = query.page.unwrap_or(1).max(1);
        NormalizedState {
            q,
            item_type,
            category,
            access,
            sort,
            page,
        }
    }

    pub fn query(&self, raw_query: &CatalogQuery, home: bool) -> CatalogPage {
        let state = self.normalize_state(raw_query);

        // Enforce strict sort fallback & safe page bounds matching client-session logic
        let id_filter: Option<HashSet<&str>> = raw_query.ids.as_deref().map(|csv| {
            csv.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect()
        });

        let pool: Vec<&CatalogItem> = match &id_filter {
            Some(set) => self
                .items
                .iter()
                .filter(|i| set.contains(i.id.as_str()) || set.contains(i.item_id.as_str()))
                .collect(),
            None => self.items.iter().collect(),
        };

        let tokens: Vec<String> = fold_text(&state.q)
            .split_whitespace()
            .map(ToString::to_string)
            .collect();

        // Cross-filter counts: apply all filters EXCEPT category
        let mut counts: HashMap<String, usize> = self
            .base_categories
            .iter()
            .map(|c| (c.clone(), 0))
            .collect();
        let mut matched_no_cat = Vec::new();
        for item in &pool {
            if state.item_type != "All" && item.item_type != state.item_type {
                continue;
            }
            if state.access != "All" && item.access != state.access {
                continue;
            }
            if !tokens.is_empty() {
                let mut hay = String::new();
                hay.push_str(&item.title);
                hay.push(' ');
                hay.push_str(&item.categories.join(" "));
                hay.push(' ');
                hay.push_str(&item.item_type);
                hay.push(' ');
                hay.push_str(&item.description);
                hay.push(' ');
                hay.push_str(&item.tags.join(" "));
                let folded = fold_text(&hay);
                if !tokens.iter().all(|t| folded.contains(t.as_str())) {
                    continue;
                }
            }
            matched_no_cat.push(*item);
        }

        counts.insert("All designs".to_string(), matched_no_cat.len());
        for item in &matched_no_cat {
            for cat in &item.categories {
                *counts.entry(cat.clone()).or_insert(0) += 1;
            }
        }

        // Apply category filter
        let mut filtered: Vec<CatalogItem> = matched_no_cat
            .into_iter()
            .filter(|item| {
                state.category == "All designs" || item.categories.contains(&state.category)
            })
            .cloned()
            .collect();

        // Exact Featured / Recent / Popular sorting
        let ranks = self.sort_ranks.get(&state.sort);
        filtered.sort_by_key(|item| {
            ranks
                .and_then(|m| m.get(&item.id).copied())
                .unwrap_or(10_000 + item.editorial_order)
        });

        let total = filtered.len();
        let pages = (total.div_ceil(PAGE_SIZE)).max(1);
        let page = if home { 1 } else { state.page.min(pages) };
        let take = page * PAGE_SIZE;
        let items: Vec<CatalogItem> = filtered.into_iter().take(take).collect();
        let has_more = !home && items.len() < total;

        // Build ordered category list (base categories + any extra dynamic ones)
        let mut seen = HashSet::new();
        let mut ordered_names = Vec::new();
        for c in &self.base_categories {
            if seen.insert(c.clone()) {
                ordered_names.push(c.clone());
            }
        }
        let mut extras: Vec<String> = counts
            .keys()
            .filter(|k| !seen.contains(*k))
            .cloned()
            .collect();
        extras.sort();
        ordered_names.extend(extras);

        let category_list: Vec<CategoryCount> = ordered_names
            .into_iter()
            .filter_map(|name| {
                let count = *counts.get(&name).unwrap_or(&0);
                if name == "All designs" || count > 0 {
                    Some(CategoryCount {
                        label: if name == "All designs" {
                            "All".to_string()
                        } else {
                            name.clone()
                        },
                        selected: name == state.category,
                        name,
                        count,
                    })
                } else {
                    None
                }
            })
            .collect();

        CatalogPage {
            items,
            total,
            pages,
            page,
            has_more,
            counts,
            category_list,
            state: NormalizedState { page, ..state },
        }
    }

    pub fn format_download_document(&self, item: &CatalogItem) -> String {
        let status_label = if item.visual_verified {
            format!("Visually Tested ({}/100)", item.visual_score)
        } else if item.prompt_verified {
            "Structural Check Only (visual test pending)".to_string()
        } else {
            "Draft".to_string()
        };
        let notes_line = if item.visual_verified && !item.visual_notes.is_empty() {
            format!("Visual QA Notes: {}\n", item.visual_notes)
        } else {
            String::new()
        };
        format!(
            "# {title}\n\
             Type: {item_type}\n\
             Categories: {cats}\n\
             Original Tier: {access} (Unlocked Free in Vantyx)\n\
             Verification: {status_label}\n\
             {notes_line}\
             Hash: {hash}\n\
             Palette: bg {bg} | surface {surface} | accent {accent}\n\
             Fonts: {hf} / {bf}\n\n\
             ---\n\n\
             {prompt}\n",
            title = item.title,
            item_type = item.item_type,
            cats = item.categories_joined(),
            access = item.access,
            status_label = status_label,
            notes_line = notes_line,
            hash = item.prompt_hash,
            bg = item.bg_tone,
            surface = item.surface_tone,
            accent = item.accent,
            hf = item.heading_font,
            bf = item.body_font,
            prompt = item.prompt,
        )
    }

    pub fn explore_links(&self) -> Vec<String> {
        self.base_categories
            .iter()
            .skip(1)
            .cloned()
            .collect()
    }
}

pub fn normalize_query(input: &str) -> String {
    let cleaned: String = input
        .nfc()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(120)
        .collect()
}

pub fn fold_text(input: &str) -> String {
    input
        .nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect::<String>()
        .to_lowercase()
}

pub fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const CATALOG_JSON: &str = include_str!("../data/catalog.json");

    fn store() -> CatalogStore {
        CatalogStore::from_json_str(CATALOG_JSON).expect("catalog.json must parse cleanly")
    }

    #[test]
    fn all_prompts_pass_quality_verification() {
        let s = store();
        assert_eq!(s.items.len(), 2188, "expected 2188 catalog entries");

        let mut seen_hashes = HashSet::new();
        for item in &s.items {
            let p = &item.prompt;
            assert!(
                p.len() >= 1600,
                "prompt too short for {}: {} chars",
                item.id,
                p.len()
            );
            for sec in 1..=8 {
                assert!(
                    p.contains(&format!("### {sec}.")),
                    "missing section {sec} in {}",
                    item.id
                );
            }
            assert!(
                p.contains("prefers-reduced-motion"),
                "missing reduced-motion rule in {}",
                item.id
            );
            assert!(
                p.contains("1440px") && p.contains("390px"),
                "missing breakpoints in {}",
                item.id
            );
            assert!(
                p.contains("focus-visible") && p.contains("aria-label"),
                "missing a11y rules in {}",
                item.id
            );
            let low = p.to_lowercase();
            assert!(!low.contains("lorem ipsum"), "dummy copy in {}", item.id);
            assert!(!low.contains("todo:"), "todo stub in {}", item.id);
            assert!(
                item.prompt_verified,
                "prompt not marked structurally verified for {}",
                item.id
            );
            if item.visual_verified {
                assert!(
                    item.visual_score >= 80 && item.visual_score <= 100,
                    "invalid visual_score {} for {}",
                    item.visual_score,
                    item.id
                );
                assert!(
                    !item.visual_notes.trim().is_empty(),
                    "missing visual_notes for visually verified item {}",
                    item.id
                );
            }
            assert!(
                seen_hashes.insert(item.prompt_hash.clone()),
                "duplicate prompt hash for {}",
                item.id
            );
        }
    }

    #[test]
    fn search_is_diacritic_insensitive_and_multi_token() {
        let s = store();
        let q = CatalogQuery {
            q: Some("japánese toríi".to_string()),
            ..Default::default()
        };
        let res = s.query(&q, false);
        assert!(res.items.iter().any(|i| i.id == "secret-japanese-torii-gate"));
    }

    #[test]
    fn cross_filter_category_counts_and_pagination_work() {
        let s = store();
        let q = CatalogQuery {
            item_type: Some("Component".to_string()),
            ..Default::default()
        };
        let res = s.query(&q, false);
        assert_eq!(res.total, 871);
        assert_eq!(res.items.len(), PAGE_SIZE);
        assert!(res.has_more);

        let all = s.query(&CatalogQuery::default(), false);
        assert_eq!(all.total, 2188);
        assert_eq!(all.items.len(), PAGE_SIZE);
        assert!(all.has_more);
        assert_eq!(all.pages, 110);
    }

    #[test]
    fn sorting_orders_match_expected_distinct_ranks() {
        let s = store();
        let featured = s.query(
            &CatalogQuery {
                sort: Some("Featured".to_string()),
                ..Default::default()
            },
            false,
        );
        let recent = s.query(
            &CatalogQuery {
                sort: Some("Recent".to_string()),
                ..Default::default()
            },
            false,
        );
        let popular = s.query(
            &CatalogQuery {
                sort: Some("Popular".to_string()),
                ..Default::default()
            },
            false,
        );
        let f_ids: Vec<&str> = featured.items.iter().map(|i| i.id.as_str()).collect();
        let r_ids: Vec<&str> = recent.items.iter().map(|i| i.id.as_str()).collect();
        let p_ids: Vec<&str> = popular.items.iter().map(|i| i.id.as_str()).collect();
        assert_ne!(f_ids, r_ids);
        assert_ne!(f_ids, p_ids);
        assert_ne!(r_ids, p_ids);
    }

    #[test]
    fn query_normalization_strips_control_chars_and_caps_length() {
        let long = format!("  hello\n\tworld  {}", "a".repeat(200));
        let norm = normalize_query(&long);
        assert!(norm.starts_with("hello world "));
        assert_eq!(norm.chars().count(), 120);
        assert!(!norm.contains('\n') && !norm.contains('\t'));

        let s = store();
        let st = s.normalize_state(&CatalogQuery {
            category: Some("<script>alert(1)</script>".to_string()),
            sort: Some("Unknown".to_string()),
            page: Some(0),
            ..Default::default()
        });
        assert_eq!(st.category, "All designs");
        assert_eq!(st.sort, "Featured");
        assert_eq!(st.page, 1);
        assert!(st.to_query_string_with_lang("pt").starts_with("lang=pt"));
    }
}
