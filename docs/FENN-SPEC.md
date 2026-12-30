# Key Remapper: Fenn specification and compliance record

Version 1.0.0. Target: Fenn 0.9 or newer, plugin protocol v1. This document is the
condensed specification this plugin is built against. The full upstream references
are in `docs/fenn/` (`protocol.md`, `components.md`, `icons.txt`).

## 1. Identity and surfaces

| Item | Value |
|---|---|
| Manifest id | `key-remapper` (fixed) |
| Name | `Key Remapper` |
| Mode | `live` (one long-running process) |
| Surfaces | Notch tile (small, wide, large) and page; no taskbar item |
| Page size | `[600, 520]` points |
| Binary | `bin/keyremapper.exe`, 320 KB, no runtime dependencies |

The plugin has no `[taskbar]` table, hotkey, file-drop handling or Python
requirements.

## 2. Folder layout

```text
Key Remapper 1.0.0/
  plugin.toml            Fenn manifest (the only file Fenn requires besides run)
  bin/keyremapper.exe    release executable
  README.md              user guide, runtime/data/network notes, setup
  CHANGELOG.md           release history
  LICENSE                MIT licence
  SHA256SUMS             file integrity hashes (no .txt, so Fenn's checker
                         does not mistake it for plugin data)
  .gitignore             excludes build output
  docs/FENN-SPEC.md      this specification and compliance record
  docs/fenn/             upstream Fenn references used for verification
  Cargo.toml, Cargo.lock, build.ps1, src/*.rs   source for rebuilding
```

Fenn reads `plugin.toml` from the plugin folder and starts `run`. Extra files are
ignored by Fenn and are included for documentation and reproducible builds.
Nothing in the folder is written at runtime; settings live in `FENN_DATA_DIR`.

## 3. Manifest (`plugin.toml`)

Only keys defined by Fenn are used; Fenn rejects unknown keys.

```toml
id = "key-remapper"
name = "Key Remapper"
icon = "keyboard"
size = "wide"
page_size = [600, 520]
run = ["bin/keyremapper.exe"]
description = "Visual key remapper: pick a key on the on-screen keyboard or press it on your keyboard, then choose what it becomes."
author = "Razvan"
version = "1.0.0"
```

- `id` matches `[a-z0-9_-]{1,48}` and is never changed.
- `icon = "keyboard"` is a valid name in `docs/fenn/icons.txt`.
- `run[0]` contains a path separator, so Fenn resolves it inside the plugin
  folder. No `PATH` lookup, Python or Node runtime is needed.
- `page_size` is within Fenn's limits; Fenn keeps the panel on-screen.
- `mode` is omitted, so it defaults to `live`. There are no taskbar keys.

## 4. Transport and lifecycle

- **stdout:** one complete JSON object per line, UTF-8, flushed after every line.
  Only the main thread writes to stdout. Diagnostics go to stderr only.
- **stdin:** one JSON object per line. A reader thread parses lines and forwards
  them through an `mpsc` channel to the main thread. Blank and malformed lines are
  skipped (malformed lines are logged to stderr).
- **Messages emitted:** `tile`, `page`, `active`. No other message types.
- **Messages accepted:** `hello`, `theme`, `layout`, `page_open`, `page_close`,
  `event`, `shutdown`. Unknown message types and unknown event ids are ignored.
- **Start:** the plugin reads the config, starts the input and hook threads, pushes
  the rules to the hook and prints the first `tile`, `page` and `active`.
- **Page open/close:** opening the page refreshes keyboard and layout detection
  and redraws; closing it cancels any pending pick and capture.
- **Shutdown:** `shutdown`, stdin EOF or a channel error ends the loop. The plugin
  saves the config, asks the hook thread to quit with `PostThreadMessageW(WM_QUIT)`
  and joins it. This completes well within Fenn's 0.4 s grace period.

| Incoming | Handling |
|---|---|
| `hello` | Refresh detection; redraw tile, page and `active`. |
| `theme` | No work: views use theme colour names. |
| `layout` | Store tile size (`small`/`wide`/`large`); redraw tile (and page if open). |
| `page_open` | Mark open, refresh detection, redraw. |
| `page_close` | Mark closed; cancel armed/pending pick if any. |
| `event` | Route by control id and kind (section 6). |
| `shutdown` | Save and exit. |

## 5. Outgoing views

- `tile`: responsive view chosen from the last `layout` size.
  - `small`: keyboard icon and rule count, centred.
  - `wide`: keyboard icon, title and `On/Off · n rule(s)`.
  - `large`: keyboard icon, state line and detected layout name.
  - Each variant has a tooltip with the state, rule count and layout.
- `page`: one scrolling `column` with `id: "page"`, `gap: 10`, `scroll: true`.
  Children in order: header row (title, status, `enabled` toggle), status card,
  pick card, keyboard `canvas` (`id: "kb"`), legend row, "Your remaps" card,
  "All keys" card, divider, footer notes and a fixed spacer.
- `active`: `true` only when remapping is on **and** the hook is running.
- Theme names used: `text`, `dim`, `faint`, `accent`, `on_accent`. Fixed colours
  have meaning: `yellow` (hook warning), `teal` (new key), and translucent grey
  hex fills/strokes for keycaps (`#80808010`, `#80808014`, `#8080801F`,
  `#80808038`).
- Icons used (all present in `docs/fenn/icons.txt`): `keyboard`, `shield-check`,
  `warning-circle`, `cursor-click`, `crosshair`, `x`, `circle`, `arrows-left-right`,
  `trash`, `broom`, `list-bullets`, `check`, `arrow-right`,
  `arrow-bend-down-right`.

### Fenn renderer constraints respected by the page

The following rules were established by inspecting Fenn's rendered page during
development and are enforced by unit tests:

1. One top-level `scroll: true` column with a stable `id`.
2. No unfilled `spacer` inside the scrolling column; use a fixed `size` instead.
3. Wrapped text is never placed inside a `row` with `align: "center"`; prompts and
   notes sit directly in a column or card.
4. A `row` has at most one fixed node after an unfilled `spacer`, and at most one
   unfilled `spacer`.
5. Every control `id` is unique within a view and stable across redraws.
6. Control values echo the plugin's real state (toggle, chips selected index).
7. Unknown icons are avoided; no symbol glyphs are used for controls.

## 6. Controls and events

| Control id | Type | Event | State / value | Effect |
|---|---|---|---|---|
| `enabled` | toggle | `change` | bool | Turn all remaps on/off; save; sync hook; redraw. |
| `arm` | button | `click` | - | Arm physical key capture (`Listen`). |
| `cancel_select` | button | `click` | - | Cancel capture or pending source. |
| `rules` | chips | `change` | `{index,label}` | Select a rule to highlight/remove. |
| `remove` | button | `click` | - | Remove selected rule; save; sync hook; redraw. |
| `clear` | button | `click` | - | Remove all rules; save; sync hook; redraw. |
| `kb` | canvas | `click` | `{x,y}` | Hit-test the on-screen keycaps; choose that virtual key. |
| `catalog` | chips | `change` | `{index,label}` | Switch the All keys tab (not persisted). |
| `pick:<vk>` | button | `click` | - | Choose decimal virtual-key code `vk` as source or target. |

Rules for the shared `choose_key(vk, physical)` handler:

- Valid virtual keys are 1 to 255; invalid ids or values are ignored.
- If there is no pending source, the chosen key becomes `pending_from` and capture
  stays armed. If a source is pending, the chosen key becomes its target.
- A physical Esc while choosing a target cancels the pick; clicking Esc on screen
  can still map to Esc.
- Choosing the same key as both source and target adds no rule. Choosing a new
  target for an existing source updates that rule in place.
- Every successful pick saves the config, pushes the rule table to the hook and
  redraws. Rules are capped at 200 and are unique by source key.

The catalog has six tabs and 160 unique virtual keys defined in `src/keys.rs`; the
Function tab is shown first. Each button has the id `pick:<vk>`. Source, target
and pending states change only the button's icon, `primary` flag and tooltip.

## 7. Persistence and data

- File: `%APPDATA%\Fenn\plugin-data\key-remapper\config.json` (`FENN_DATA_DIR`).
- Shape: `{"enabled": bool, "rules": [{"from": vk, "to": vk}, ...]}`.
- If `FENN_DATA_DIR` is unset (manual testing only), `%TEMP%\fenn-key-remapper`
  is used instead.
- Writes go to `config.json.tmp`, which is then renamed over the target. Errors
  are logged to stderr. A missing file is normal; unreadable JSON falls back to
  defaults with a message on stderr.
- On load, rules are sanitised: sources and targets must be 1 to 255, self-maps
  are dropped, duplicate sources keep the last target and at most 200 rules are
  kept.
- No data is stored in the plugin folder, and nothing is written outside the data
  folder.

## 8. Keyboard hook and performance

- One dedicated thread installs `WH_KEYBOARD_LL` and runs a `GetMessageW` loop.
  The main thread blocks on its channel. There are no timers or polling, so the
  plugin uses 0% CPU while idle.
- Shared state is a mutex-protected rule array (`[u32; 256]`), a capture flag,
  per-key swallowed/mapped/held flags and one AltGr Ctrl flag. The hook callback
  holds the lock only for array operations, never while calling `SendInput` or
  sending on a channel, because either could re-enter the hook on the same thread.
- When a physical key-down matches a rule, the source is swallowed and the target
  is sent with `SendInput`. The matching key-up is swallowed and the target key-up
  is sent too. Keys without a rule pass through untouched.
- Input flagged `LLKHF_INJECTED` is ignored unless the test-only environment
  variable `KEYREMAPPER_ALLOW_INJECTED` is set; rules therefore cannot chain.
- Extended keys (`is_extended`) are sent with `KEYEVENTF_EXTENDEDKEY`: arrows, the
  navigation cluster, Print Screen, right Ctrl/Alt, NumLock, NumPad `/`, the
  Windows keys, Context Menu and the media/browser/launch range `0xA6..=0xB7`.
- On layouts with AltGr, Windows reports right Alt together with a fake left Ctrl
  (scan code `0x21D`). When right Alt has a rule, the fake Ctrl is swallowed on
  press and release so the target is not sent as Ctrl+target. The fake Ctrl is
  never treated as the physical left Ctrl for remapping or capture.
- Capture mode lets the physical event pass through, reports each non-repeat
  key-down once to the UI and ignores the fake AltGr Ctrl.
- A hook failure is reported to the main thread, logged to stderr and shown as a
  warning card; `active` stays `false`.
- Detection runs on start, on `hello` and on `page_open`. It uses
  `GetRawInputDeviceList` and `GetRawInputDeviceInfoW(RIDI_DEVICENAME)` for friendly
  keyboard names, and `GetKeyboardLayout` on the foreground window for the layout
  language name. Several interfaces can map to one brand; names are deduplicated
  for internal use. The page says "Works with every keyboard" and shows only the
  layout; the raw device names determine whether the SteelSeries firmware-Fn note
  is shown.

## 9. Safety and privacy

- No network access, sockets, HTTP, telemetry or update checks.
- No registry writes, services, drivers or scheduled tasks.
- No process injection; only documented `SendInput` and a standard low-level
  keyboard hook. The hook swallows only keys that have a rule (or the fake AltGr
  Ctrl while right Alt is remapped).
- No credentials, tokens or secrets are stored or read.
- `build.ps1` remaps the builder's user-profile path to `~`, so the released
  executable contains no Windows username or local folder path in its embedded
  panic locations.
- Rules and the on/off state belong to the user. A missing or default config starts
  with remapping off.
- Runs with the user's rights. Elevated windows are unaffected unless Fenn itself
  runs elevated, and the UI states this.
- Firmware-only keys (for example, the SteelSeries logo/Fn key) never reach
  Windows and cannot be remapped; the UI says so when such a keyboard is detected.

## 10. Limitations

- Rules map one key to one key only; there are no combinations, layers or
  per-application rules.
- The key-up is matched to the target chosen at key-down.
- Layout detection reads the foreground window's layout when the page opens.
- On-screen keycaps use US ANSI legends; All keys exposes the complete set of
  virtual keys.
- Fenn 0.9 is the tested host version; protocol v1 is required.

## 11. Verification record (1.0.0)

| Check | Result |
|---|---|
| `cargo test --release` | 6 passed: catalog names/uniqueness, keycap geometry, AltGr Ctrl detection, Fenn layout constraints, page sections/prompts. |
| `cargo clippy --release --all-targets` | No warnings. |
| Fenn `check_plugin.py` | `OK: no errors`; the only note is that the dev folder name differs from `id`. Exercises hello, layout, events, page open and shutdown, and validates every emitted line, component field, colour and icon. |
| End-to-end original suite | Pass: enable toggle, canvas picks, persistence, real hook remap, Listen capture, Esc cancel, chips, remove, clear, prompt shutdown. |
| End-to-end catalog suite | Pass: all six tabs, catalog source/target to F13/F16, Listen + catalog target, real `F10 -> F13` remap, cancel, remove/clear. |
| End-to-end AltGr suite | Pass: `RightAlt -> Print Screen` emits only Print Screen (no Ctrl), left Ctrl still follows its own rule, Listen captures Right Alt rather than the fake Ctrl. |
| Live host | One `keyremapper.exe` process, about 5.3-5.4 MB working set, 0% idle CPU; Fenn hot-reloads it on build. |
| Real config preservation | Verified that enabled state and rules survive restarts; tests use a separate temporary `FENN_DATA_DIR`. |

Manual visual check in Fenn 0.9.0: the header, status card, pick card, keyboard,
catalog, rule card and footer render in order with no gaps or overlap; scrolling
works; catalog tab switching and rule chips are readable.

## 12. Compatibility history

Protocol-facing choices are fixed: `id = "key-remapper"` is permanent, all control
ids are stable, the config JSON keys are stable and `KEYREMAPPER_ALLOW_INJECTED`
is test-only. Version 1.0.0 is the first public release. Future changes are
recorded in `CHANGELOG.md` and keep the protocol and config format compatible.
