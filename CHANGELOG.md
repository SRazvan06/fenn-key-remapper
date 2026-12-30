# Changelog

All notable changes to Key Remapper are recorded here. Versions follow the value
in `plugin.toml`.

## 1.0.0 - 2026-12-30

First public release.

- Single-binary Rust Fenn plugin (live mode, protocol v1). One process serves the
  Fenn UI and the system-wide low-level keyboard hook, with no polling and 0% CPU
  use while idle.
- Per-key remapping with immediate persistence to `FENN_DATA_DIR/config.json`
  (the enabled flag and up to 200 rules).
- Clickable on-screen ANSI keyboard, Listen capture, and an **All keys** catalog
  of 160 virtual keys in six tabs (Function, Navigation, Numpad, Media, Main keys,
  System). Either the source or the target of a rule can come from the catalog.
- Hook safety: synthetic input is never remapped, so rules cannot chain; the
  key-up follows the target sent at key-down; extended keys and media/browser keys
  use the correct extended flag; AltGr's fake left Ctrl is hidden only while right
  Alt is being remapped and is never mistaken for the physical left Ctrl.
- Works with every keyboard at once. The page states this and shows the active
  layout; a hardware-Fn note appears for SteelSeries keyboards.
- Card-based page that respects Fenn's renderer rules: header, status card, pick
  card, keyboard, legend, "Your remaps" card, "All keys" card and footer, with no
  gaps or overlapping content and a stable scroll position.
- Documentation package in UK English: user README, condensed Fenn specification
  and compliance record, upstream references, checksums, MIT licence and
  reproducible build script.
