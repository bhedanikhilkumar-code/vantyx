use crate::catalog::{CatalogQuery, CatalogStore};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};

const PROTOCOL_VERSION: &str = "2024-11-05";

pub fn run_stdio_server(store: &CatalogStore) -> io::Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut writer = stdout.lock();

    for line in stdin.lock().lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(req) = serde_json::from_str::<Value>(trimmed) else {
            let err = json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": "Parse error" }
            });
            writeln!(writer, "{err}")?;
            writer.flush()?;
            continue;
        };

        if let Some(resp) = handle_request(store, &req) {
            writeln!(writer, "{resp}")?;
            writer.flush()?;
        }
    }
    Ok(())
}

pub fn handle_request(store: &CatalogStore, req: &Value) -> Option<Value> {
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let id = req.get("id").cloned();

    // Notifications have no `id` and expect no response
    let id = id?;

    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {
                "tools": { "listChanged": false }
            },
            "serverInfo": {
                "name": "vantyx",
                "version": store.version
            }
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(tools_list()),
        "tools/call" => {
            let params = req.get("params").unwrap_or(&Value::Null);
            call_tool(store, params)
        }
        _ => Err((-32601, format!("Method not found: {method}"))),
    };

    Some(match result {
        Ok(val) => json!({ "jsonrpc": "2.0", "id": id, "result": val }),
        Err((code, msg)) => json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": msg } }),
    })
}

fn tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "vantyx_stats",
                "description": "Return Vantyx catalog statistics (total designs, templates, components, categories, verified prompts).",
                "inputSchema": {
                    "type": "object",
                    "properties": {},
                    "additionalProperties": false
                }
            },
            {
                "name": "vantyx_list_categories",
                "description": "List all active Vantyx categories with item counts.",
                "inputSchema": {
                    "type": "object",
                    "properties": {},
                    "additionalProperties": false
                }
            },
            {
                "name": "vantyx_search_prompts",
                "description": "Search and filter Vantyx website templates and UI component prompts.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "q": { "type": "string", "description": "Diacritic-insensitive search query." },
                        "type": { "type": "string", "enum": ["All", "Template", "Component"] },
                        "category": { "type": "string", "description": "Category name, e.g. SaaS, 3D, Buttons, Portfolio." },
                        "access": { "type": "string", "enum": ["All", "Free", "Premium"] },
                        "sort": { "type": "string", "enum": ["Featured", "Recent", "Popular"] },
                        "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 10 }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "vantyx_get_prompt",
                "description": "Retrieve the full verified 8-section prompt, color palette, typography, and hash for a design slug.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "slug": { "type": "string", "description": "Design slug, e.g. midway-mall or liquid-button." }
                    },
                    "required": ["slug"],
                    "additionalProperties": false
                }
            },
            {
                "name": "vantyx_download_prompt",
                "description": "Return a ready-to-save plain-text prompt document with metadata header.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "slug": { "type": "string", "description": "Design slug." }
                    },
                    "required": ["slug"],
                    "additionalProperties": false
                }
            }
        ]
    })
}

fn call_tool(store: &CatalogStore, params: &Value) -> Result<Value, (i32, String)> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or((-32602, "Missing tool name".to_string()))?;
    let args = params.get("arguments").unwrap_or(&Value::Null);

    let text = match name {
        "vantyx_stats" => serde_json::to_string_pretty(&store.stats()).unwrap_or_default(),
        "vantyx_list_categories" => {
            let page = store.query(&CatalogQuery::default(), false);
            serde_json::to_string_pretty(&page.category_list).unwrap_or_default()
        }
        "vantyx_search_prompts" => {
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .unwrap_or(10)
                .clamp(1, 100) as usize;
            let query = CatalogQuery {
                q: args.get("q").and_then(Value::as_str).map(ToString::to_string),
                item_type: args.get("type").and_then(Value::as_str).map(ToString::to_string),
                category: args.get("category").and_then(Value::as_str).map(ToString::to_string),
                access: args.get("access").and_then(Value::as_str).map(ToString::to_string),
                sort: args.get("sort").and_then(Value::as_str).map(ToString::to_string),
                page: Some(10),
                ..Default::default()
            };
            let page = store.query(&query, false);
            let matches: Vec<Value> = page
                .items
                .into_iter()
                .take(limit)
                .map(|i| {
                    json!({
                        "slug": i.id,
                        "title": i.title,
                        "type": i.item_type,
                        "category": i.category,
                        "access": i.access,
                        "promptScore": i.prompt_score,
                        "visualVerified": i.visual_verified,
                        "visualScore": i.visual_score,
                        "accent": i.accent,
                        "urlPath": format!("/templates/{}", i.id)
                    })
                })
                .collect();
            serde_json::to_string_pretty(&json!({
                "totalMatching": page.total,
                "returned": matches.len(),
                "items": matches
            }))
            .unwrap_or_default()
        }
        "vantyx_get_prompt" => {
            let slug = args
                .get("slug")
                .and_then(Value::as_str)
                .ok_or((-32602, "Missing required argument: slug".to_string()))?;
            let Some(item) = store.get_by_slug(slug) else {
                return Ok(json!({
                    "isError": true,
                    "content": [{ "type": "text", "text": format!("Design not found: {slug}") }]
                }));
            };
            serde_json::to_string_pretty(&json!({
                "slug": item.id,
                "title": item.title,
                "type": item.item_type,
                "categories": item.categories,
                "access": item.access,
                "palette": { "bg": item.bg_tone, "surface": item.surface_tone, "accent": item.accent },
                "typography": { "heading": item.heading_font, "body": item.body_font },
                "promptScore": item.prompt_score,
                "promptVerified": item.prompt_verified,
                "visualVerified": item.visual_verified,
                "visualScore": item.visual_score,
                "visualNotes": item.visual_notes,
                "promptHash": item.prompt_hash,
                "prompt": item.prompt
            }))
            .unwrap_or_default()
        }
        "vantyx_download_prompt" => {
            let slug = args
                .get("slug")
                .and_then(Value::as_str)
                .ok_or((-32602, "Missing required argument: slug".to_string()))?;
            let Some(item) = store.get_by_slug(slug) else {
                return Ok(json!({
                    "isError": true,
                    "content": [{ "type": "text", "text": format!("Design not found: {slug}") }]
                }));
            };
            store.format_download_document(item)
        }
        _ => return Err((-32602, format!("Unknown tool: {name}"))),
    };

    Ok(json!({
        "content": [{ "type": "text", "text": text }]
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_store() -> CatalogStore {
        CatalogStore::from_json_str(include_str!("../data/catalog.json")).unwrap()
    }

    #[test]
    fn mcp_initialize_and_list_tools() {
        let store = test_store();
        let init = handle_request(&store, &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize" })).unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "vantyx");
        assert_eq!(init["result"]["protocolVersion"], PROTOCOL_VERSION);

        let list = handle_request(&store, &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" })).unwrap();
        assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 5);
    }

    #[test]
    fn mcp_search_and_get_prompt_work() {
        let store = test_store();
        let search = handle_request(
            &store,
            &json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {
                    "name": "vantyx_search_prompts",
                    "arguments": { "type": "Component", "limit": 5 }
                }
            }),
        )
        .unwrap();
        let text = search["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("\"totalMatching\": 871"));

        let get = handle_request(
            &store,
            &json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "tools/call",
                "params": {
                    "name": "vantyx_get_prompt",
                    "arguments": { "slug": "midway-mall" }
                }
            }),
        )
        .unwrap();
        let ptxt = get["result"]["content"][0]["text"].as_str().unwrap();
        assert!(ptxt.contains("Midway Mall"));
        assert!(ptxt.contains("### 8."));
    }
}
