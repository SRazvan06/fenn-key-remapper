# Key Remapper 1.0.0

Key Remapper is a small native Fenn plugin that remaps keys system-wide. Pick the
key you want to change and then choose what it should become, using the on-screen
keyboard, the **All keys** catalog, or **Listen** to press the key itself. Switch
remapping on and your rules take effect immediately on every keyboard.

## Highlights

- **Every keyboard covered:** one system-wide keyboard hook applies all rules at
  once.
- **Complete catalog:** 160 keys in six tabs (Function, Navigation, Numpad, Media,
  Main keys, System), including Print Screen, Scroll Lock, Pause, F13-F24, numpad
  keys, media and browser keys, and legacy system keys. Either the key being
  changed or its new key can come from the catalog, so you never need to press a
  key your keyboard lacks.
- **Lightweight:** one process and one 320 KB executable, with no runtime
  dependencies, timers or polling, and 0% CPU use while idle.
- **Private by design:** no network access, no telemetry, and no files written
  outside `FENN_DATA_DIR`.
- **Clear interface:** hook status, keyboard layout, a step-by-step prompt, the
  on-screen keyboard, your rule list and the catalog in one scrolling page that
  follows Fenn's layout rules.

## Requirements

- Windows 10 or 11 (x64).
- Fenn 0.9 or newer; the plugin uses Fenn plugin protocol v1.
- No other runtime: the plugin ships its own `bin/keyremapper.exe`.
- Building from source requires Rust with the MSVC toolchain.

## Runtime, data and network

- **Runtime:** none beyond Windows and Fenn. The executable is compiled Rust, so
  no Python, Node, PowerShell or other runtime is downloaded or required.
- **Internet:** none. The plugin never connects to the network, sends telemetry,
  checks for updates or downloads anything. Only Fenn itself goes online as part
  of its own update and install features.
- **Files:** the plugin writes only
  `%APPDATA%\Fenn\plugin-data\key-remapper\config.json` (`FENN_DATA_DIR`).
  Nothing is written to the plugin folder, the registry or anywhere else.
- **Processes and system changes:** none beyond the standard Windows low-level
  keyboard hook and `SendInput` for remapped keys. It installs no drivers,
  services or scheduled tasks and runs no background helpers.

## Install

The release folder is `Key Remapper 1.0.0`.

- **Folder:** copy `Key Remapper 1.0.0` into `%APPDATA%\Fenn\plugins\`, then
  restart Fenn if plugin dev mode is off. Fenn identifies the plugin by the `id`
  in `plugin.toml` (`key-remapper`); the folder name is only a label.
- **Archive:** zip the folder and drop the `.zip` on Fenn's notch or Plugins page.
  Fenn installs every folder inside the archive that contains a `plugin.toml`.
- Updating replaces the plugin folder, but settings in
  `%APPDATA%\Fenn\plugin-data\key-remapper\config.json` are kept.
- To remove the plugin, remove it in Fenn. Delete its data folder as well if you
  also want to discard the rules.

## Use

1. Open the Key Remapper page from its tile.
2. Click the key you want to change on the on-screen keyboard, in **All keys**, or
   press **Listen** and press the key on your keyboard.
3. Choose what it should become in the same way. Pressing physical **Esc** cancels
   a target pick; clicking **Esc** on screen can still map to Esc.
4. Switch the header toggle on. Select a rule chip to highlight its keys, then use
   **Remove selected** or **Clear all** to delete rules.

The keyboard shows a remapped key in accent, a new key in teal and the pending key
with a solid accent fill. Catalog buttons use arrow and check icons for the same
states.

## Safety and limits

- Each rule maps one key to one key, system-wide. There are no combinations,
  layers or per-application rules.
- Only physical input is remapped. Synthetic input from other programs passes
  through untouched, so rules cannot chain or loop. (For automated tests only,
  `KEYREMAPPER_ALLOW_INJECTED=1` also remaps synthetic input; leave it unset in
  normal use.)
- On layouts with AltGr (right Alt), Windows sends a fake left Ctrl together with
  right Alt. When right Alt is remapped, that fake Ctrl is hidden as well, so the
  target is not sent as Ctrl+target. It is never mistaken for the physical left
  Ctrl.
- A non-elevated hook cannot observe keys while an elevated window (Task Manager,
  an administrator terminal, etc.) has focus. Run Fenn as administrator only if
  you need that.
- Keys handled inside keyboard firmware never reach Windows and cannot be
  remapped. The usual example is the SteelSeries logo/Fn key. If **Listen**
  captures nothing for a key, it is firmware-only; pick another key.
- The on-screen keyboard draws a compact US ANSI layout. Every key Windows can
  report is still available in **All keys**, so a UK keyboard loses no options.
  The active layout name is shown in the status card.

## Documentation

- [`docs/FENN-SPEC.md`](docs/FENN-SPEC.md) - condensed Fenn plugin specification
  and this plugin's compliance record (protocol v1, manifest, controls, events,
  layout constraints, storage, safety and testing).
- [`docs/fenn/`](docs/fenn/) - upstream Fenn reference documents used to verify
  the plugin: `protocol.md`, `components.md` and `icons.txt`.
- [`CHANGELOG.md`](CHANGELOG.md) - release history.
- [`SHA256SUMS`](SHA256SUMS) - SHA-256 hashes of the release files.
- [`LICENSE`](LICENSE) - MIT licence.

## Build from source

Requires the Rust MSVC toolchain. From the release folder, run:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\build.ps1
```

`build.ps1` keeps Cargo's target folder in `%TEMP%`, builds the release binary and
copies it to `bin\keyremapper.exe`, replacing a running copy safely. It also
remaps your Windows user-profile path out of embedded panic locations, so the
built executable does not contain your username or local folder path.
Alternatively, run `cargo build --release` and copy
`target\release\keyremapper.exe` to `bin\keyremapper.exe`.

To validate either the source folder or the release folder with the official Fenn
checker:

```powershell
python <path-to-check_plugin.py> "Key Remapper 1.0.0"
```

## Version

1.0.0 - first stable release. See [`CHANGELOG.md`](CHANGELOG.md).
