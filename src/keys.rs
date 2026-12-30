//! Key names, the on-screen ANSI keyboard layout and language names.

use std::sync::LazyLock;

pub const KB_WIDTH: f32 = 568.0;
pub const KB_HEIGHT: f32 = 220.0;

const UNIT: f32 = 34.0;
const GAP: f32 = 3.0;
const KEY_H: f32 = 32.0;
const ROW_GAP: f32 = 4.0;
const LEFT: f32 = 8.0;
const TOP: f32 = 4.0;
const ROWS: usize = 6;

pub struct KeyCap {
    pub vk: u32,
    pub label: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Every key drawn on the on-screen keyboard, in drawing order.
pub static KEYCAPS: LazyLock<Vec<KeyCap>> = LazyLock::new(build_keycaps);

/// One tab of the "All keys" catalog: keys that are not all present on every
/// physical keyboard (Print Screen, Pause, F13-F24, numpad, media, browser,
/// launch and legacy system keys).
pub struct CatalogCategory {
    pub label: &'static str,
    /// Columns for the button grid; wide labels get fewer, wider buttons.
    pub columns: usize,
    pub keys: &'static [u32],
}

/// The catalog tabs, in chip order. The first one is shown by default.
pub static CATEGORIES: &[CatalogCategory] = &[
    CatalogCategory {
        label: "Function",
        columns: 4,
        keys: &[
            0x1B, // Esc
            0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0x7B, // F1-F12
            0x7C, 0x7D, 0x7E, 0x7F, 0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, // F13-F24
            0x2C, // Print Screen
            0x91, // Scroll Lock
            0x13, // Pause
        ],
    },
    CatalogCategory {
        label: "Navigation",
        columns: 4,
        keys: &[
            0x2D, // Insert
            0x2E, // Delete
            0x24, // Home
            0x23, // End
            0x21, // Page Up
            0x22, // Page Down
            0x26, // Up
            0x28, // Down
            0x25, // Left
            0x27, // Right
        ],
    },
    CatalogCategory {
        label: "Numpad",
        columns: 4,
        keys: &[
            0x90, // Num Lock
            0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, // Num 0-9
            0x6F, // Num /
            0x6A, // Num *
            0x6D, // Num -
            0x6B, // Num +
            0x6E, // Num .
            0x6C, // Num Separator
        ],
    },
    CatalogCategory {
        label: "Media",
        columns: 3,
        keys: &[
            0xAD, // Volume Mute
            0xAE, // Volume Down
            0xAF, // Volume Up
            0xB3, // Media Play/Pause
            0xB2, // Media Stop
            0xB0, // Media Next Track
            0xB1, // Media Prev Track
            0xA6, // Browser Back
            0xA7, // Browser Forward
            0xA8, // Browser Refresh
            0xA9, // Browser Stop
            0xAA, // Browser Search
            0xAB, // Browser Favorites
            0xAC, // Browser Home
            0xB4, // Launch Mail
            0xB5, // Launch Media Select
            0xB6, // Launch App 1
            0xB7, // Launch App 2
            0x5F, // Sleep
        ],
    },
    CatalogCategory {
        label: "Main keys",
        columns: 4,
        keys: &[
            // Editing keys
            0x08, // Backspace
            0x09, // Tab
            0x0D, // Enter
            0x14, // Caps Lock
            0x20, // Space
            // Modifier keys (left and right are separate keys)
            0xA2, 0xA0, 0xA4, 0x5B, 0xA3, 0xA1, 0xA5,
            0x5C, // LCtrl LShift LAlt LWin RCtrl RShift RAlt RWin
            // Letters
            0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4A, 0x4B, 0x4C, 0x4D, 0x4E,
            0x4F, 0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A,
            // Digits
            0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39,
            // Symbols and punctuation
            0xC0, 0xBD, 0xBB, 0xDB, 0xDD, 0xDC, 0xBA, 0xDE, 0xBC, 0xBE, 0xBF,
        ],
    },
    CatalogCategory {
        label: "System",
        columns: 3,
        keys: &[
            0x5D, // Context Menu
            0x03, // Cancel (Ctrl+Break)
            0x0C, // Clear
            0x29, // Select
            0x2A, // Print
            0x2B, // Execute
            0x2F, // Help
            0x15, // Kana / Hangul
            0x16, // IME On
            0x17, // Junja
            0x18, // Final
            0x19, // Hanja / Kanji
            0x1A, // IME Off
            0x1C, // Convert
            0x1D, // NonConvert
            0x1E, // Accept
            0x1F, // Mode Change
            0xF6, // Attn
            0xF7, // CrSel
            0xF8, // ExSel
            0xF9, // ErEOF
            0xFA, // Play
            0xFB, // Zoom
            0xFC, // NoName
            0xFD, // PA1
            0xFE, // OEM Clear
        ],
    },
];

fn build_keycaps() -> Vec<KeyCap> {
    let mut out = Vec::new();

    // Row 0: 16 equal keys (Esc, F1-F12, PrtSc, Ins, Del) across the full 15-unit width.
    const FN_ROW: &[(u32, &str)] = &[
        (0x1B, "Esc"),
        (0x70, "F1"),
        (0x71, "F2"),
        (0x72, "F3"),
        (0x73, "F4"),
        (0x74, "F5"),
        (0x75, "F6"),
        (0x76, "F7"),
        (0x77, "F8"),
        (0x78, "F9"),
        (0x79, "F10"),
        (0x7A, "F11"),
        (0x7B, "F12"),
        (0x2C, "PrtSc"),
        (0x2D, "Ins"),
        (0x2E, "Del"),
    ];
    let row_w = 15.0 * UNIT + 14.0 * GAP;
    let fn_w = (row_w - (FN_ROW.len() as f32 - 1.0) * GAP) / FN_ROW.len() as f32;
    for (i, &(vk, label)) in FN_ROW.iter().enumerate() {
        out.push(KeyCap {
            vk,
            label,
            x: LEFT + i as f32 * (fn_w + GAP),
            y: TOP,
            w: fn_w,
            h: KEY_H,
        });
    }

    // Rows 1-5: unit-based so wide keys (Backspace, Shift, Space...) line up at 15 units.
    type Row = &'static [(u32, &'static str, f32)];
    let rows: &[Row] = &[
        &[
            (0xC0, "`", 1.0),
            (0x31, "1", 1.0),
            (0x32, "2", 1.0),
            (0x33, "3", 1.0),
            (0x34, "4", 1.0),
            (0x35, "5", 1.0),
            (0x36, "6", 1.0),
            (0x37, "7", 1.0),
            (0x38, "8", 1.0),
            (0x39, "9", 1.0),
            (0x30, "0", 1.0),
            (0xBD, "-", 1.0),
            (0xBB, "=", 1.0),
            (0x08, "Bksp", 2.0),
        ],
        &[
            (0x09, "Tab", 1.5),
            (0x51, "Q", 1.0),
            (0x57, "W", 1.0),
            (0x45, "E", 1.0),
            (0x52, "R", 1.0),
            (0x54, "T", 1.0),
            (0x59, "Y", 1.0),
            (0x55, "U", 1.0),
            (0x49, "I", 1.0),
            (0x4F, "O", 1.0),
            (0x50, "P", 1.0),
            (0xDB, "[", 1.0),
            (0xDD, "]", 1.0),
            (0xDC, "\\", 1.5),
        ],
        &[
            (0x14, "Caps", 1.75),
            (0x41, "A", 1.0),
            (0x53, "S", 1.0),
            (0x44, "D", 1.0),
            (0x46, "F", 1.0),
            (0x47, "G", 1.0),
            (0x48, "H", 1.0),
            (0x4A, "J", 1.0),
            (0x4B, "K", 1.0),
            (0x4C, "L", 1.0),
            (0xBA, ";", 1.0),
            (0xDE, "'", 1.0),
            (0x0D, "Enter", 2.25),
        ],
        &[
            (0xA0, "Shift", 2.25),
            (0x5A, "Z", 1.0),
            (0x58, "X", 1.0),
            (0x43, "C", 1.0),
            (0x56, "V", 1.0),
            (0x42, "B", 1.0),
            (0x4E, "N", 1.0),
            (0x4D, "M", 1.0),
            (0xBC, ",", 1.0),
            (0xBE, ".", 1.0),
            (0xBF, "/", 1.0),
            (0xA1, "Shift", 2.75),
        ],
        &[
            (0xA2, "Ctrl", 1.25),
            (0x5B, "Win", 1.25),
            (0xA4, "Alt", 1.25),
            (0x20, "", 6.25),
            (0xA5, "Alt", 1.25),
            (0x5C, "Win", 1.25),
            (0x5D, "Menu", 1.25),
            (0xA3, "Ctrl", 1.25),
        ],
    ];

    for (r, row) in rows.iter().enumerate() {
        let y = TOP + (r as f32 + 1.0) * (KEY_H + ROW_GAP);
        let mut units = 0.0f32;
        for &(vk, label, width_units) in row.iter() {
            let x = LEFT + units * (UNIT + GAP);
            let w = width_units * UNIT + (width_units - 1.0) * GAP;
            out.push(KeyCap {
                vk,
                label,
                x,
                y,
                w,
                h: KEY_H,
            });
            units += width_units;
        }
    }

    debug_assert_eq!(out.len(), 16 + 14 + 14 + 13 + 12 + 8);
    debug_assert!(TOP + ROWS as f32 * KEY_H + (ROWS as f32 - 1.0) * ROW_GAP <= KB_HEIGHT);
    out
}

/// The virtual-key code of the keycap under a canvas point, if any.
pub fn key_at(x: f32, y: f32) -> Option<u32> {
    KEYCAPS
        .iter()
        .find(|k| x >= k.x && x <= k.x + k.w && y >= k.y && y <= k.y + k.h)
        .map(|k| k.vk)
}

/// Human-readable name for a virtual-key code.
pub fn key_name(vk: u32) -> String {
    match vk {
        0x03 => "Cancel".into(),
        0x08 => "Backspace".into(),
        0x09 => "Tab".into(),
        0x0C => "Clear".into(),
        0x0D => "Enter".into(),
        0x10 => "Shift".into(),
        0x11 => "Ctrl".into(),
        0x12 => "Alt".into(),
        0x13 => "Pause".into(),
        0x14 => "Caps Lock".into(),
        0x15 => "Kana / Hangul".into(),
        0x16 => "IME On".into(),
        0x17 => "Junja".into(),
        0x18 => "Final".into(),
        0x19 => "Hanja / Kanji".into(),
        0x1A => "IME Off".into(),
        0x1B => "Esc".into(),
        0x1C => "Convert".into(),
        0x1D => "NonConvert".into(),
        0x1E => "Accept".into(),
        0x1F => "Mode Change".into(),
        0x20 => "Space".into(),
        0x21 => "Page Up".into(),
        0x22 => "Page Down".into(),
        0x23 => "End".into(),
        0x24 => "Home".into(),
        0x25 => "Left".into(),
        0x26 => "Up".into(),
        0x27 => "Right".into(),
        0x28 => "Down".into(),
        0x29 => "Select".into(),
        0x2A => "Print".into(),
        0x2B => "Execute".into(),
        0x2C => "Print Screen".into(),
        0x2D => "Insert".into(),
        0x2E => "Delete".into(),
        0x2F => "Help".into(),
        0x5B => "Left Win".into(),
        0x5C => "Right Win".into(),
        0x5D => "Context Menu".into(),
        0x5F => "Sleep".into(),
        0x6A => "Num *".into(),
        0x6B => "Num +".into(),
        0x6C => "Num Separator".into(),
        0x6D => "Num -".into(),
        0x6E => "Num .".into(),
        0x6F => "Num /".into(),
        0x90 => "Num Lock".into(),
        0x91 => "Scroll Lock".into(),
        0xA0 => "Left Shift".into(),
        0xA1 => "Right Shift".into(),
        0xA2 => "Left Ctrl".into(),
        0xA3 => "Right Ctrl".into(),
        0xA4 => "Left Alt".into(),
        0xA5 => "Right Alt".into(),
        0xA6 => "Browser Back".into(),
        0xA7 => "Browser Forward".into(),
        0xA8 => "Browser Refresh".into(),
        0xA9 => "Browser Stop".into(),
        0xAA => "Browser Search".into(),
        0xAB => "Browser Favorites".into(),
        0xAC => "Browser Home".into(),
        0xAD => "Volume Mute".into(),
        0xAE => "Volume Down".into(),
        0xAF => "Volume Up".into(),
        0xB0 => "Media Next Track".into(),
        0xB1 => "Media Prev Track".into(),
        0xB2 => "Media Stop".into(),
        0xB3 => "Media Play/Pause".into(),
        0xB4 => "Launch Mail".into(),
        0xB5 => "Launch Media Select".into(),
        0xB6 => "Launch App 1".into(),
        0xB7 => "Launch App 2".into(),
        0xBA => ";".into(),
        0xBB => "=".into(),
        0xBC => ",".into(),
        0xBD => "-".into(),
        0xBE => ".".into(),
        0xBF => "/".into(),
        0xC0 => "`".into(),
        0xDB => "[".into(),
        0xDC => "\\".into(),
        0xDD => "]".into(),
        0xDE => "'".into(),
        0x41..=0x5A => ((b'A' + (vk - 0x41) as u8) as char).to_string(),
        0x30..=0x39 => ((b'0' + (vk - 0x30) as u8) as char).to_string(),
        0x60..=0x69 => format!("Num {}", vk - 0x60),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0xF6 => "Attn".into(),
        0xF7 => "CrSel".into(),
        0xF8 => "ExSel".into(),
        0xF9 => "ErEOF".into(),
        0xFA => "Play".into(),
        0xFB => "Zoom".into(),
        0xFC => "NoName".into(),
        0xFD => "PA1".into(),
        0xFE => "OEM Clear".into(),
        _ => format!("VK {vk}"),
    }
}

/// Display name for a Windows language id (the low word of an HKL).
pub fn language_name(lang: u16) -> String {
    let name = match lang {
        0x0409 => "English (US)",
        0x0809 => "English (UK)",
        0x0C09 => "English (Australia)",
        0x1009 => "English (Canada)",
        0x1409 => "English (New Zealand)",
        0x0407 => "German",
        0x0807 => "German (Switzerland)",
        0x0C07 => "German (Austria)",
        0x040C => "French",
        0x080C => "French (Belgium)",
        0x0C0C => "French (Canada)",
        0x0411 => "Japanese",
        0x0412 => "Korean",
        0x0804 => "Chinese (Simplified)",
        0x0404 => "Chinese (Traditional)",
        0x0410 => "Italian",
        0x0C0A => "Spanish (Spain)",
        0x080A => "Spanish (Mexico)",
        0x0413 => "Dutch",
        0x0416 => "Portuguese (Brazil)",
        0x0816 => "Portuguese (Portugal)",
        0x0415 => "Polish",
        0x0419 => "Russian",
        0x041F => "Turkish",
        0x041D => "Swedish",
        0x0414 => "Norwegian",
        0x0406 => "Danish",
        0x040B => "Finnish",
        0x0405 => "Czech",
        0x040E => "Hungarian",
        0x041A => "Croatian",
        0x0422 => "Ukrainian",
        0x0408 => "Greek",
        0x040D => "Hebrew",
        0x0425 => "Estonian",
        0x0427 => "Lithuanian",
        0x0426 => "Latvian",
        0x0424 => "Slovenian",
        0x041B => "Slovak",
        0x0402 => "Bulgarian",
        0x041E => "Thai",
        0x0421 => "Indonesian",
        0x042A => "Vietnamese",
        0x043E => "Malay",
        0x0439 => "Hindi",
        _ => return format!("Keyboard layout 0x{lang:04X}"),
    };
    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_keys_are_unique_and_named() {
        let mut seen = HashSet::new();
        let mut labels = HashSet::new();
        let mut total = 0;
        for cat in CATEGORIES {
            assert!(labels.insert(cat.label), "duplicate category {}", cat.label);
            assert!(cat.columns >= 1);
            assert!(!cat.keys.is_empty());
            for &vk in cat.keys {
                assert!((1..=255).contains(&vk), "{vk} out of range");
                assert!(seen.insert(vk), "VK {vk:#04X} is in the catalog twice");
                let name = key_name(vk);
                assert!(!name.starts_with("VK "), "VK {vk:#04X} has no name");
                total += 1;
            }
        }
        assert_eq!(total, 160);

        // The keys people miss on compact keyboards must all be there.
        for vk in [
            0x2C, 0x13, 0x91, 0x7C, 0x87, 0x6C, 0xAD, 0xB3, 0xA6, 0x5D, 0x2F,
        ] {
            assert!(seen.contains(&vk), "missing VK {vk:#04X}");
        }
    }

    #[test]
    fn on_screen_keys_all_have_names() {
        for key in KEYCAPS.iter() {
            assert!(
                !key_name(key.vk).starts_with("VK "),
                "unnamed keycap {}",
                key.label
            );
            assert!(key.x >= 0.0 && key.y >= 0.0 && key.x + key.w <= KB_WIDTH + 0.01);
            assert!(key.y + key.h <= KB_HEIGHT);
        }
    }

    #[test]
    fn key_at_finds_keycaps() {
        let caps = KEYCAPS.iter().find(|k| k.vk == 0x14).unwrap();
        assert_eq!(key_at(caps.x + 2.0, caps.y + 2.0), Some(0x14));
        assert_eq!(key_at(-5.0, -5.0), None);
        assert_eq!(key_at(KB_WIDTH + 5.0, 10.0), None);
    }
}
