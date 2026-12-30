//! Fenn views (plain JSON trees). Fenn draws all of this in its own native style.

use serde_json::{json, Value};

use crate::keys::{key_name, CATEGORIES, KB_HEIGHT, KB_WIDTH, KEYCAPS};
use crate::Rule;

pub struct UiState<'a> {
    pub enabled: bool,
    pub rules: &'a [Rule],
    pub selected: usize,
    pub pending_from: Option<u32>,
    pub catalog_cat: usize,
    pub armed: bool,
    pub hook_ok: bool,
    pub hook_error: &'a str,
    pub tile_size: &'a str,
    pub keyboards: &'a [String],
    pub layout_name: &'a str,
}

fn plural(n: usize) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}

fn rule_label(rule: &Rule) -> String {
    format!("{} -> {}", key_name(rule.from), key_name(rule.to))
}

/// The tile in Fenn's grid. Fits small, wide and large tiles; the layout message
/// tells us which one the user has.
pub fn tile(s: &UiState) -> Value {
    let active = s.enabled && s.hook_ok;
    let color = if active { "accent" } else { "dim" };
    let n = s.rules.len();
    let state_text = if !s.hook_ok {
        "Hook error".to_string()
    } else if s.enabled {
        format!("On · {n} rule{}", plural(n))
    } else {
        format!("Off · {n} rule{}", plural(n))
    };
    let tip = format!(
        "Key Remapper: {} · {n} rule{} · {}",
        if s.enabled { "on" } else { "off" },
        plural(n),
        s.layout_name
    );

    match s.tile_size {
        "small" => json!({
            "type": "column", "align": "center", "justify": "center", "gap": 0, "tooltip": tip,
            "children": [
                {"type": "icon", "icon": "keyboard", "size": 22, "color": color},
                {"type": "text", "text": n.to_string(), "size": "small", "color": color}
            ]
        }),
        "large" => json!({
            "type": "column", "align": "center", "justify": "center", "gap": 4, "tooltip": tip,
            "children": [
                {"type": "icon", "icon": "keyboard", "size": 34, "color": color},
                {"type": "text", "text": state_text, "size": "body", "bold": true,
                 "color": if active { "accent" } else { "text" }},
                {"type": "text", "text": s.layout_name, "size": "small", "color": "dim"}
            ]
        }),
        _ => json!({
            "type": "row", "align": "center", "gap": 8, "tooltip": tip,
            "children": [
                {"type": "icon", "icon": "keyboard", "size": 26, "color": color},
                {"type": "column", "gap": 0, "children": [
                    {"type": "text", "text": "Key Remapper", "size": "small", "color": "dim"},
                    {"type": "text", "text": state_text, "size": "body", "bold": true, "color": color}
                ]}
            ]
        }),
    }
}

/// The page: header, hook status, the pick prompt, the on-screen keyboard,
/// the rule list, the All keys catalog and a short footer.
///
/// Layout notes (Fenn's renderer):
/// - the page is one scrolling column and has no unfilled spacer, which would
///   stretch against the viewport and overlap what follows;
/// - wrapped text lives directly in a column/card, never inside a row, because
///   a wrapping row child makes the row grow to fill the page;
/// - after a `spacer` in a row there is exactly one fixed node.
pub fn page(s: &UiState) -> Value {
    let active = s.enabled && s.hook_ok;
    let n = s.rules.len();
    let steelseries = s
        .keyboards
        .iter()
        .any(|name| name.to_ascii_lowercase().contains("steelseries"));
    let mut children: Vec<Value> = Vec::new();

    // Header: icon + title/status column, spacer, one toggle.
    let (status_text, status_color) = if !s.hook_ok {
        ("Hook unavailable", "yellow")
    } else if s.enabled {
        ("Remapping on", "accent")
    } else {
        ("Paused", "dim")
    };
    children.push(json!({
        "type": "row", "align": "center", "gap": 10,
        "children": [
            {"type": "icon", "icon": "keyboard", "size": 26, "color": if active { "accent" } else { "dim" }},
            {"type": "column", "gap": 0, "children": [
                {"type": "text", "text": "Key Remapper", "size": "title"},
                {"type": "text", "text": status_text, "size": "small", "bold": true, "color": status_color}
            ]},
            {"type": "spacer"},
            {"type": "toggle", "id": "enabled", "value": s.enabled, "tooltip": "Turn every remap on or off"}
        ]
    }));

    // Status card: hook state, rule count, detected keyboards and layout.
    let mut status: Vec<Value> = Vec::new();
    if !s.hook_ok {
        status.push(json!({
            "type": "row", "align": "center", "gap": 6,
            "children": [
                {"type": "icon", "icon": "warning-circle", "size": 16, "color": "yellow"},
                {"type": "text", "text": "Keyboard hook is not active", "bold": true, "color": "yellow"}
            ]
        }));
        if !s.hook_error.is_empty() {
            status.push(json!({"type": "text", "text": s.hook_error, "size": "small", "color": "yellow", "wrap": true}));
        }
    } else {
        status.push(json!({
            "type": "row", "align": "center", "gap": 6,
            "children": [
                {"type": "icon", "icon": "shield-check", "size": 16, "color": if active { "accent" } else { "dim" }},
                {"type": "text", "text": "Hook active", "bold": true, "color": "text"},
                {"type": "spacer"},
                {"type": "text", "text": format!("{n} rule{}", plural(n)), "size": "small", "color": "dim"}
            ]
        }));
        // Remaps are system-wide, so every keyboard is covered at once. Raw input
        // often lists one keyboard under several interfaces (or a mouse's keyboard
        // collection), so the page does not count or list them; it says what
        // actually matters. The detected names still drive the SteelSeries note.
        status.push(json!({
            "type": "text",
            "text": format!("Works with every keyboard · {} layout", s.layout_name),
            "size": "small", "color": "dim", "wrap": true
        }));
        if steelseries {
            status.push(json!({
                "type": "text",
                "text": "The SteelSeries logo / Fn key is handled inside the keyboard and never sends a key to Windows, so it cannot be remapped. Pick another key.",
                "size": "small", "color": "dim", "wrap": true
            }));
        }
    }
    children.push(json!({"type": "card", "padding": 10, "gap": 4, "children": status}));

    // Pick card: one short title row with the Listen/Cancel button, then the
    // wrapping prompt on its own line.
    let selecting = s.pending_from.is_some() || s.armed;
    let (pick_icon, pick_title, prompt) = match s.pending_from {
        Some(src) => (
            "crosshair",
            "Choose the new key",
            format!(
                "{} is selected as the key to change. Click its new key on the on-screen keyboard or in All keys, or press it on your keyboard.",
                key_name(src)
            ),
        ),
        None if s.armed => (
            "crosshair",
            "Press a key",
            "Press the key you want to remap on your keyboard, or click it on the on-screen keyboard or in All keys below."
                .to_string(),
        ),
        None => (
            "cursor-click",
            "Pick a key to remap",
            "Click a key on the keyboard or in All keys, then choose its new key the same way. Or press Listen and press the key on your physical keyboard."
                .to_string(),
        ),
    };
    let pick_button = if selecting {
        json!({"type": "button", "id": "cancel_select", "label": "Cancel", "icon": "x",
               "tooltip": "Stop choosing a key (Esc)"})
    } else {
        json!({"type": "button", "id": "arm", "label": "Listen", "icon": "crosshair", "primary": true,
               "tooltip": "Press a key on your physical keyboard to pick it"})
    };
    children.push(json!({
        "type": "card", "padding": 12, "gap": 6,
        "children": [
            {"type": "row", "align": "center", "gap": 8, "children": [
                {"type": "icon", "icon": pick_icon, "size": 18,
                 "color": if selecting { "accent" } else { "dim" }},
                {"type": "text", "text": pick_title, "bold": true,
                 "color": if selecting { "accent" } else { "text" }},
                {"type": "spacer"},
                pick_button
            ]},
            {"type": "text", "text": prompt, "size": "small",
             "color": if selecting { "accent" } else { "dim" }, "wrap": true}
        ]
    }));

    children.push(keyboard_canvas(s));

    // Legend: no spacer, everything sits together on the left.
    children.push(json!({
        "type": "row", "align": "center", "gap": 6,
        "children": [
            {"type": "icon", "icon": "circle", "size": 9, "color": "accent", "fill": true},
            {"type": "text", "text": "Remapped key", "size": "small", "color": "dim"},
            {"type": "text", "text": "·", "size": "small", "color": "faint"},
            {"type": "icon", "icon": "circle", "size": 9, "color": "teal", "fill": true},
            {"type": "text", "text": "New key", "size": "small", "color": "dim"},
            {"type": "text", "text": "·", "size": "small", "color": "faint"},
            {"type": "text", "text": "One key in, one key out", "size": "small", "color": "faint"}
        ]
    }));

    children.push(rules_section(s));
    children.push(catalog_section(s));

    children.push(json!({"type": "divider"}));
    children.push(json!({
        "type": "text",
        "text": "Remaps apply system-wide while Key Remapper is on. Elevated windows (Task Manager, admin apps) ignore them unless Fenn is running as administrator.",
        "size": "small", "color": "faint", "wrap": true
    }));
    children.push(json!({
        "type": "text",
        "text": "If a key does nothing in Listen, the keyboard handles it itself (for example, the SteelSeries logo/Fn key) and Windows cannot remap it.",
        "size": "small", "color": "faint", "wrap": true
    }));
    children.push(json!({"type": "spacer", "size": 2}));

    // One top-level scrolling column with a stable id: Fenn keeps the scroll
    // position across redraws, so picking a key doesn't jump back to the top.
    json!({"type": "column", "id": "page", "gap": 10, "scroll": true, "children": children})
}

/// The current remaps: chips to select one, with remove and clear actions.
fn rules_section(s: &UiState) -> Value {
    let n = s.rules.len();
    let mut body: Vec<Value> = Vec::new();
    body.push(json!({
        "type": "row", "align": "center", "gap": 8,
        "children": [
            {"type": "icon", "icon": "arrows-left-right", "size": 18,
             "color": if n > 0 { "accent" } else { "dim" }},
            {"type": "text", "text": "Your remaps", "bold": true},
            {"type": "spacer"},
            {"type": "text", "text": format!("{n} rule{}", plural(n)), "size": "small", "color": "faint"}
        ]
    }));
    if s.rules.is_empty() {
        body.push(json!({
            "type": "text",
            "text": "No remaps yet. Pick a key on the keyboard or in All keys, then choose what it should become. When remapping is on, the new key is sent system-wide.",
            "size": "small", "color": "dim", "wrap": true
        }));
    } else {
        let labels: Vec<String> = s.rules.iter().map(rule_label).collect();
        let current = s.selected.min(n - 1);
        body.push(
            json!({"type": "chips", "id": "rules", "options": labels, "selected": current,
                         "tooltip": "Select a rule"}),
        );
        body.push(json!({
            "type": "row", "align": "center", "gap": 8,
            "children": [
                {"type": "button", "id": "remove", "label": "Remove selected", "icon": "trash"},
                {"type": "spacer"},
                {"type": "button", "id": "clear", "label": "Clear all", "icon": "broom"}
            ]
        }));
    }
    json!({"type": "card", "padding": 12, "gap": 8, "children": body})
}

/// Every key Windows knows, split into tabs. Buttons send `pick:<vk>` and work
/// for both steps of a remap, so a key that is missing from the physical
/// keyboard (Print Screen, Pause, F13-F24, numpad, media...) can still be picked.
fn catalog_section(s: &UiState) -> Value {
    let selected = s.catalog_cat.min(CATEGORIES.len().saturating_sub(1));
    let category = &CATEGORIES[selected];
    let options: Vec<&str> = CATEGORIES.iter().map(|c| c.label).collect();
    let picking = s.pending_from.is_some() || s.armed;

    let mut buttons: Vec<Value> = Vec::with_capacity(category.keys.len());
    for &vk in category.keys {
        let pending = s.pending_from == Some(vk);
        let is_source = s.rules.iter().any(|r| r.from == vk);
        let is_target = s.rules.iter().any(|r| r.to == vk);
        let name = key_name(vk);
        let (icon, tooltip) = if pending {
            (
                Some("check"),
                format!(
                    "{name} is the key being changed · click another key to choose what it becomes"
                ),
            )
        } else if is_source {
            (
                Some("arrow-right"),
                format!(
                    "{name} is remapped to {} · click to choose it again",
                    rule_target(s, vk)
                ),
            )
        } else if is_target {
            (
                Some("arrow-bend-down-right"),
                format!("{name} is used as a new key · click to choose it"),
            )
        } else {
            (
                None,
                format!("{name} · click to choose it as the key to change or as its new key"),
            )
        };

        let mut button = json!({
            "type": "button",
            "id": format!("pick:{vk}"),
            "label": name,
        });
        if let Some(obj) = button.as_object_mut() {
            if pending {
                obj.insert("primary".into(), json!(true));
            }
            if let Some(icon) = icon {
                obj.insert("icon".into(), json!(icon));
            }
            obj.insert("tooltip".into(), json!(tooltip));
        }
        buttons.push(button);
    }

    let count_text = format!("{} keys", category.keys.len());
    json!({
        "type": "card",
        "padding": 12,
        "gap": 8,
        "children": [
            {"type": "row", "align": "center", "gap": 8, "children": [
                {"type": "icon", "icon": "list-bullets", "size": 18,
                 "color": if picking { "accent" } else { "dim" }},
                {"type": "text", "text": "All keys", "bold": true,
                 "color": if picking { "accent" } else { "text" }},
                {"type": "spacer"},
                {"type": "text", "text": count_text, "size": "small", "color": "faint"}
            ]},
            {"type": "text",
             "text": "Pick any key here as the key to change or as its new key, including keys your keyboard does not have.",
             "size": "small", "color": "dim", "wrap": true},
            {"type": "chips", "id": "catalog", "options": options, "selected": selected,
             "tooltip": "Browse all key groups"},
            {"type": "grid", "columns": category.columns, "gap": 6, "children": buttons}
        ]
    })
}

fn rule_target(s: &UiState, from: u32) -> String {
    s.rules
        .iter()
        .find(|r| r.from == from)
        .map(|r| key_name(r.to))
        .unwrap_or_default()
}

fn keyboard_canvas(s: &UiState) -> Value {
    let mut shapes: Vec<Value> = Vec::with_capacity(KEYCAPS.len() * 2 + 1);

    // Subtle backing plate so the keyboard reads as one object.
    shapes.push(json!({
        "type": "rect", "x": 0.0, "y": 0.0, "w": KB_WIDTH, "h": KB_HEIGHT,
        "radius": 10.0, "fill": "#80808010"
    }));

    for key in KEYCAPS.iter() {
        let selected = s.pending_from == Some(key.vk);
        let is_source = s.rules.iter().any(|r| r.from == key.vk);
        let is_target = s.rules.iter().any(|r| r.to == key.vk);

        let (fill, stroke, stroke_width, text_color, bold) = if selected {
            ("accent", "accent", 1.5, "on_accent", true)
        } else if is_source {
            ("#80808014", "accent", 1.6, "accent", true)
        } else if is_target {
            ("#80808014", "teal", 1.2, "teal", true)
        } else {
            ("#8080801F", "#80808038", 1.0, "text", false)
        };

        shapes.push(json!({
            "type": "rect", "x": key.x, "y": key.y, "w": key.w, "h": key.h, "radius": 6.0,
            "fill": fill, "stroke": stroke, "width": stroke_width
        }));

        if !key.label.is_empty() {
            let chars = key.label.chars().count();
            let size = if chars <= 2 {
                13
            } else if chars <= 4 {
                11
            } else {
                10
            };
            shapes.push(json!({
                "type": "text",
                "x": key.x + key.w / 2.0,
                "y": key.y + key.h / 2.0,
                "text": key.label,
                "size": size,
                "color": text_color,
                "anchor": "center",
                "bold": bold
            }));
        }
    }

    json!({
        "type": "canvas", "id": "kb", "width": KB_WIDTH, "height": KB_HEIGHT,
        "tooltip": "Click a key to remap it", "shapes": shapes
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn steelseries() -> [String; 1] {
        ["SteelSeries keyboard".to_string()]
    }

    fn no_keyboards() -> [String; 0] {
        []
    }

    fn sample_rules() -> [Rule; 2] {
        [
            Rule {
                from: 0xA5,
                to: 0x2C,
            },
            Rule {
                from: 0x78,
                to: 0x2C,
            },
        ]
    }

    /// Fenn's renderer is fragile in a few specific shapes. Check every view
    /// against those rules so a layout tweak can't bring the big gaps back.
    fn check_fenn_constraints(node: &Value, ids: &mut HashSet<String>, path: &str) {
        let Some(obj) = node.as_object() else {
            return;
        };
        if let Some(id) = obj.get("id").and_then(Value::as_str) {
            assert!(ids.insert(id.to_string()), "duplicate control id {id}");
        }
        if obj.get("type").and_then(Value::as_str) == Some("row") {
            let children = obj
                .get("children")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            for child in children {
                if child.get("type").and_then(Value::as_str) == Some("text")
                    && child.get("wrap").and_then(Value::as_bool) == Some(true)
                {
                    assert_ne!(
                        obj.get("align").and_then(Value::as_str),
                        Some("center"),
                        "{path}: wrapped text inside a centered row"
                    );
                }
            }
            if let Some(pos) = children.iter().position(|c| {
                c.get("type").and_then(Value::as_str) == Some("spacer") && c.get("size").is_none()
            }) {
                assert!(
                    children.len() - pos - 1 <= 1,
                    "{path}: more than one node after a spacer in a row"
                );
            }
        }
        let Some(children) = obj.get("children").and_then(Value::as_array) else {
            return;
        };
        for (i, child) in children.iter().enumerate() {
            check_fenn_constraints(child, ids, &format!("{path}/{i}"));
        }
    }

    fn state<'a>(
        rules: &'a [Rule],
        keyboards: &'a [String],
        pending_from: Option<u32>,
        armed: bool,
        hook_ok: bool,
        catalog_cat: usize,
    ) -> UiState<'a> {
        UiState {
            enabled: true,
            rules,
            selected: 0,
            pending_from,
            catalog_cat,
            armed,
            hook_ok,
            hook_error: if hook_ok {
                ""
            } else {
                "Keyboard hook could not start"
            },
            tile_size: "wide",
            keyboards,
            layout_name: "English (UK)",
        }
    }

    fn find_text(node: &Value, needle: &str) -> bool {
        match node {
            Value::Object(map) => {
                if map.get("type").and_then(Value::as_str) == Some("text")
                    && map
                        .get("text")
                        .and_then(Value::as_str)
                        .is_some_and(|t| t.contains(needle))
                {
                    return true;
                }
                map.values().any(|v| find_text(v, needle))
            }
            Value::Array(items) => items.iter().any(|v| find_text(v, needle)),
            _ => false,
        }
    }

    #[test]
    fn every_view_respects_fenn_layout_constraints() {
        let rules = sample_rules();
        let empty: [Rule; 0] = [];
        let steelseries = steelseries();
        let none: [String; 0] = no_keyboards();
        let scenarios = [
            state(&rules, &steelseries, None, false, true, 0),
            state(&rules, &steelseries, Some(0xA5), false, true, 0),
            state(&empty, &none, None, true, true, 4),
            state(&empty, &none, None, false, false, 5),
        ];
        for s in &scenarios {
            let view = page(s);
            let mut ids = HashSet::new();
            check_fenn_constraints(&view, &mut ids, "page");
            assert_eq!(view["type"], "column");
            assert_eq!(view["scroll"], true);
            assert_eq!(view["id"], "page");
            // No unfilled spacer directly in the scrolling column.
            for child in view["children"].as_array().unwrap() {
                if child["type"] == "spacer" {
                    assert!(
                        child.get("size").is_some(),
                        "an unfilled spacer in the scrolling column stretches and overlaps content"
                    );
                }
            }
            // Every page carries these controls exactly once.
            for required in ["enabled", "kb", "catalog"] {
                assert!(ids.contains(required), "missing control {required}");
            }
            assert!(ids.contains("arm") ^ ids.contains("cancel_select"));
            for size in ["small", "wide", "large"] {
                let mut st = state(&rules, &steelseries, None, false, true, 0);
                st.tile_size = size;
                let mut tile_ids = HashSet::new();
                check_fenn_constraints(&tile(&st), &mut tile_ids, "tile");
            }
        }
    }

    #[test]
    fn page_prompts_and_sections_follow_state() {
        let rules = sample_rules();
        let steelseries = steelseries();
        let s = state(&rules, &steelseries, None, false, true, 0);
        let view = page(&s);
        assert!(find_text(&view, "Pick a key to remap"));
        assert!(find_text(
            &view,
            "Works with every keyboard · English (UK) layout"
        ));
        assert!(!find_text(&view, "Detected hardware"));
        assert!(find_text(&view, "Your remaps"));
        assert!(find_text(&view, "2 rules"));
        assert!(find_text(&view, "SteelSeries logo / Fn key"));
        assert!(view["children"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["type"] == "card"));
        // The rule controls sit before the All keys catalog card.
        let serialized = view.to_string();
        assert!(
            serialized.find("\"text\":\"Your remaps\"").unwrap()
                < serialized.find("\"text\":\"All keys\"").unwrap()
        );

        // Pending source: names the key in the prompt and swaps Listen for Cancel.
        let p = state(&rules, &steelseries, Some(0xA5), true, true, 0);
        let pending = page(&p);
        assert!(find_text(
            &pending,
            "Right Alt is selected as the key to change"
        ));
        assert!(pending.to_string().contains("cancel_select"));
        assert!(!pending.to_string().contains("\"id\":\"arm\""));

        // Hook failure replaces the status with a warning.
        let none: [String; 0] = no_keyboards();
        let broken = state(&rules, &none, None, false, false, 0);
        let warn = page(&broken);
        assert!(find_text(&warn, "Keyboard hook is not active"));
        assert!(find_text(&warn, "Keyboard hook could not start"));

        // No SteelSeries hint when the keyboard is something else.
        let other = ["Logitech keyboard".to_string()];
        let plain = state(&rules, &other, None, false, true, 0);
        assert!(!find_text(&page(&plain), "SteelSeries logo / Fn"));
    }
}
