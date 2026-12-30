//! Key Remapper: a Fenn plugin that remaps keys system-wide.
//!
//! One lightweight process does everything:
//!   - main thread: Fenn protocol (stdin reader -> channel -> state + JSON views on stdout);
//!   - hook thread: WH_KEYBOARD_LL installed on its own message loop, doing the remapping.
//!
//! Nothing polls: the main thread sleeps on the channel and the hook thread sleeps
//! in GetMessageW, so an idle plugin costs 0% CPU.

mod keys;
mod ui;
mod win;

use std::fs;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::sync::atomic::AtomicU32;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use keys::{key_at, CATEGORIES};
use ui::UiState;
use win::HookState;

const VK_ESCAPE: u32 = 0x1B;
const MAX_RULES: usize = 200;

/// Messages funnelled into the main thread.
pub enum InMsg {
    /// A line from Fenn's stdin, already parsed.
    Fenn(Value),
    /// A physical key was pressed while we are waiting for one.
    Key(u32),
    /// stdin closed: Fenn is gone.
    StdinClosed,
    /// The hook could not be installed.
    HookError(String),
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug)]
struct Rule {
    from: u32,
    to: u32,
}

#[derive(Serialize, Deserialize, Default)]
struct Config {
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    rules: Vec<Rule>,
}

struct App {
    config_path: PathBuf,
    enabled: bool,
    rules: Vec<Rule>,
    selected: usize,
    /// Source key chosen in the current pick, waiting for its target key.
    pending_from: Option<u32>,
    /// Which tab of the "All keys" catalog is showing.
    catalog_cat: usize,
    /// True whenever the next physical key should be reported to the UI.
    armed: bool,
    page_open: bool,
    tile_size: String,
    hook_ok: bool,
    hook_error: String,
    keyboards: Vec<String>,
    layout_name: String,
    hook: Arc<Mutex<HookState>>,
}

fn main() {
    let data_dir = std::env::var_os("FENN_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("fenn-key-remapper"));
    let _ = fs::create_dir_all(&data_dir);
    let config_path = data_dir.join("config.json");

    let mut config = Config::default();
    match fs::read_to_string(&config_path) {
        Ok(text) => match serde_json::from_str::<Config>(&text) {
            Ok(parsed) => config = parsed,
            Err(err) => eprintln!("key-remapper: ignoring unreadable config: {err}"),
        },
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => eprintln!("key-remapper: could not read config: {err}"),
    }

    let hook: Arc<Mutex<HookState>> = Arc::new(Mutex::new(HookState::default()));

    let mut app = App {
        config_path,
        enabled: config.enabled,
        rules: sanitize_rules(config.rules),
        selected: 0,
        pending_from: None,
        catalog_cat: 0,
        armed: false,
        page_open: false,
        tile_size: "wide".to_string(),
        hook_ok: true,
        hook_error: String::new(),
        keyboards: win::detect_keyboards(),
        layout_name: win::active_layout_name(),
        hook: hook.clone(),
    };

    let (tx, rx) = mpsc::channel::<InMsg>();

    // stdin reader: parse Fenn's lines and hand them to the main thread.
    let tx_in = tx.clone();
    thread::spawn(move || {
        let stdin = io::stdin();
        let mut reader = stdin.lock();
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    match serde_json::from_str::<Value>(trimmed) {
                        Ok(value) => {
                            if tx_in.send(InMsg::Fenn(value)).is_err() {
                                break;
                            }
                        }
                        Err(err) => {
                            eprintln!("key-remapper: skipped non-JSON line from Fenn: {err}")
                        }
                    }
                }
            }
        }
        let _ = tx_in.send(InMsg::StdinClosed);
    });

    // Hook thread: installs WH_KEYBOARD_LL and runs its message loop.
    let hook_tid = Arc::new(AtomicU32::new(0));
    let hook_handle = win::spawn_hook(hook.clone(), tx.clone(), hook_tid.clone());

    app.sync_hook();
    app.draw();

    // Main loop: block until Fenn or the hook sends something. No polling.
    let mut running = true;
    while running {
        match rx.recv() {
            Ok(InMsg::Fenn(message)) => {
                if !app.handle_fenn(message) {
                    running = false;
                }
            }
            Ok(InMsg::Key(vk)) => {
                // Ignore a key that raced with the pick already finishing.
                if app.armed {
                    app.choose_key(vk, true);
                }
            }
            Ok(InMsg::StdinClosed) => running = false,
            Ok(InMsg::HookError(message)) => {
                eprintln!("key-remapper: {message}");
                app.hook_ok = false;
                app.hook_error = message;
                app.draw();
            }
            Err(_) => running = false,
        }
    }

    app.save();
    if let Some(handle) = hook_handle {
        win::stop_hook(handle, &hook_tid);
    }
}

fn sanitize_rules(raw: Vec<Rule>) -> Vec<Rule> {
    let mut out: Vec<Rule> = Vec::new();
    for rule in raw {
        if !(1..=255).contains(&rule.from) || !(1..=255).contains(&rule.to) || rule.from == rule.to
        {
            continue;
        }
        if let Some(existing) = out.iter_mut().find(|r| r.from == rule.from) {
            existing.to = rule.to;
        } else if out.len() < MAX_RULES {
            out.push(rule);
        }
    }
    out
}

impl App {
    fn ui_state(&self) -> UiState<'_> {
        UiState {
            enabled: self.enabled,
            rules: &self.rules,
            selected: self.selected,
            pending_from: self.pending_from,
            catalog_cat: self.catalog_cat,
            armed: self.armed,
            hook_ok: self.hook_ok,
            hook_error: &self.hook_error,
            tile_size: &self.tile_size,
            keyboards: &self.keyboards,
            layout_name: &self.layout_name,
        }
    }

    fn save(&self) {
        let config = Config {
            enabled: self.enabled,
            rules: self.rules.clone(),
        };
        let Ok(text) = serde_json::to_string_pretty(&config) else {
            return;
        };
        let tmp = self.config_path.with_extension("json.tmp");
        if let Err(err) = fs::write(&tmp, text) {
            eprintln!("key-remapper: could not write config: {err}");
            return;
        }
        if let Err(err) = fs::rename(&tmp, &self.config_path) {
            eprintln!("key-remapper: could not save config: {err}");
            let _ = fs::remove_file(&tmp);
        }
    }

    /// Pushes the current rules, on/off switch and capture flag to the hook thread.
    fn sync_hook(&self) {
        let mut hook = match self.hook.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        hook.enabled = self.enabled;
        let mut map = [0u32; 256];
        for rule in &self.rules {
            map[rule.from as usize] = rule.to;
        }
        hook.rules = map;
        hook.capture = self.armed || self.pending_from.is_some();
    }

    fn refresh_detection(&mut self) {
        self.keyboards = win::detect_keyboards();
        self.layout_name = win::active_layout_name();
    }

    fn draw(&self) {
        let state = self.ui_state();
        emit(&json!({"type": "tile", "view": ui::tile(&state)}));
        emit(&json!({"type": "page", "view": ui::page(&state)}));
        emit(&json!({"type": "active", "active": self.enabled && self.hook_ok}));
    }

    fn draw_tile(&self) {
        let state = self.ui_state();
        emit(&json!({"type": "tile", "view": ui::tile(&state)}));
        emit(&json!({"type": "active", "active": self.enabled && self.hook_ok}));
    }

    /// Handles one message from Fenn. Returns false when the plugin should exit.
    fn handle_fenn(&mut self, message: Value) -> bool {
        let kind = message.get("type").and_then(Value::as_str).unwrap_or("");
        match kind {
            "hello" => {
                // data_dir came from FENN_DATA_DIR; theme colors adapt by name.
                self.refresh_detection();
                self.draw();
            }
            "theme" => {
                // Views use theme color names, so Fenn's own repaint is enough.
            }
            "layout" => {
                if message.get("target").and_then(Value::as_str) == Some("tile") {
                    if let Some(size) = message.get("size").and_then(Value::as_str) {
                        if size != self.tile_size {
                            self.tile_size = size.to_string();
                            if self.page_open {
                                self.draw();
                            } else {
                                self.draw_tile();
                            }
                        }
                    }
                }
            }
            "page_open" => {
                self.page_open = true;
                self.refresh_detection();
                self.draw();
            }
            "page_close" => {
                self.page_open = false;
                if self.armed || self.pending_from.is_some() {
                    self.armed = false;
                    self.pending_from = None;
                    self.sync_hook();
                }
            }
            "event" => self.handle_event(&message),
            "shutdown" => return false,
            _ => {}
        }
        true
    }

    fn handle_event(&mut self, message: &Value) {
        let id = message.get("id").and_then(Value::as_str).unwrap_or("");
        let kind = message.get("kind").and_then(Value::as_str).unwrap_or("");
        let value = message.get("value");

        match id {
            "enabled" if kind == "change" => {
                if let Some(on) = value.and_then(Value::as_bool) {
                    if self.enabled != on {
                        self.enabled = on;
                        self.save();
                        self.sync_hook();
                        self.draw();
                    }
                }
            }
            "arm" if kind == "click" => {
                if !self.armed && self.pending_from.is_none() {
                    self.armed = true;
                    self.sync_hook();
                    self.draw();
                }
            }
            "cancel_select" if kind == "click" => {
                if self.armed || self.pending_from.is_some() {
                    self.armed = false;
                    self.pending_from = None;
                    self.sync_hook();
                    self.draw();
                }
            }
            "rules" if kind == "change" => {
                let index = value
                    .and_then(|v| v.get("index"))
                    .and_then(Value::as_u64)
                    .map(|i| i as usize);
                if let Some(index) = index {
                    if index < self.rules.len() && index != self.selected {
                        self.selected = index;
                        self.draw();
                    }
                }
            }
            "remove" if kind == "click" => {
                if !self.rules.is_empty() {
                    let index = self.selected.min(self.rules.len() - 1);
                    self.rules.remove(index);
                    self.selected = index.min(self.rules.len().saturating_sub(1));
                    self.save();
                    self.sync_hook();
                    self.draw();
                }
            }
            "clear" if kind == "click" => {
                if !self.rules.is_empty() {
                    self.rules.clear();
                    self.selected = 0;
                    self.save();
                    self.sync_hook();
                    self.draw();
                }
            }
            "kb" if kind == "click" => {
                let x = value.and_then(|v| v.get("x")).and_then(Value::as_f64);
                let y = value.and_then(|v| v.get("y")).and_then(Value::as_f64);
                if let (Some(x), Some(y)) = (x, y) {
                    if let Some(vk) = key_at(x as f32, y as f32) {
                        self.choose_key(vk, false);
                    }
                }
            }
            "catalog" if kind == "change" => {
                let index = value
                    .and_then(|v| v.get("index"))
                    .and_then(Value::as_u64)
                    .map(|i| i as usize);
                if let Some(index) = index {
                    if index < CATEGORIES.len() && index != self.catalog_cat {
                        self.catalog_cat = index;
                        self.draw();
                    }
                }
            }
            // Buttons in the "All keys" catalog: "pick:<virtual-key code>".
            _ if kind == "click" => {
                if let Some(vk) = id.strip_prefix("pick:").and_then(|s| s.parse::<u32>().ok()) {
                    self.choose_key(vk, false);
                }
            }
            _ => {}
        }
    }

    /// A key was chosen, either clicked on the on-screen keyboard (`physical == false`)
    /// or pressed on the real keyboard (`physical == true`). The first key is the
    /// source, the second its target.
    fn choose_key(&mut self, vk: u32, physical: bool) {
        if !(1..=255).contains(&vk) {
            return;
        }
        if let Some(source) = self.pending_from {
            // Esc on the real keyboard cancels; clicking Esc on screen can still map to Esc.
            if physical && vk == VK_ESCAPE {
                self.pending_from = None;
                self.armed = false;
                self.sync_hook();
                self.draw();
                return;
            }
            if vk != source {
                if let Some(existing) = self.rules.iter_mut().find(|r| r.from == source) {
                    existing.to = vk;
                    if let Some(index) = self.rules.iter().position(|r| r.from == source) {
                        self.selected = index;
                    }
                } else {
                    self.rules.push(Rule {
                        from: source,
                        to: vk,
                    });
                    self.selected = self.rules.len() - 1;
                }
            }
            self.pending_from = None;
            self.armed = false;
        } else {
            self.pending_from = Some(vk);
            self.armed = true;
        }
        self.save();
        self.sync_hook();
        self.draw();
    }
}

/// Writes one protocol line to stdout and flushes. Only the main thread calls this.
fn emit(value: &Value) {
    let stdout = io::stdout();
    let mut out = stdout.lock();
    if writeln!(out, "{value}").is_err() {
        return;
    }
    let _ = out.flush();
}
