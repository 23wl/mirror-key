//! Pure logic: key names, keyboard check, WASD home validation and mirror map.
//! This file does not touch Windows, so every rule can be tested on any OS.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// A physical key: PC scan code (set 1) plus the extended (E0) flag.
/// We never identify keys by letter, so the mapping works by key position on
/// any Windows language layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct KeyId {
    pub scan: u16,
    pub ext: bool,
}

impl KeyId {
    pub const fn plain(scan: u16) -> Self {
        Self { scan, ext: false }
    }

    pub const fn ext(scan: u16) -> Self {
        Self { scan, ext: true }
    }

    /// US-QWERTY label of the physical key. Unknown keys return "?".
    pub fn label(self) -> &'static str {
        match (self.scan, self.ext) {
            (0x01, false) => "Esc",
            (0x02, false) => "1",
            (0x03, false) => "2",
            (0x04, false) => "3",
            (0x05, false) => "4",
            (0x06, false) => "5",
            (0x07, false) => "6",
            (0x08, false) => "7",
            (0x09, false) => "8",
            (0x0A, false) => "9",
            (0x0B, false) => "0",
            (0x0C, false) => "-",
            (0x0D, false) => "=",
            (0x0E, false) => "Backspace",
            (0x0F, false) => "Tab",
            (0x10, false) => "Q",
            (0x11, false) => "W",
            (0x12, false) => "E",
            (0x13, false) => "R",
            (0x14, false) => "T",
            (0x15, false) => "Y",
            (0x16, false) => "U",
            (0x17, false) => "I",
            (0x18, false) => "O",
            (0x19, false) => "P",
            (0x1A, false) => "[",
            (0x1B, false) => "]",
            (0x1C, false) => "Enter",
            (0x1C, true) => "Num Enter",
            (0x1D, false) => "Ctrl",
            (0x1D, true) => "RCtrl",
            (0x1E, false) => "A",
            (0x1F, false) => "S",
            (0x20, false) => "D",
            (0x21, false) => "F",
            (0x22, false) => "G",
            (0x23, false) => "H",
            (0x24, false) => "J",
            (0x25, false) => "K",
            (0x26, false) => "L",
            (0x27, false) => ";",
            (0x28, false) => "'",
            (0x29, false) => "`",
            (0x2A, false) => "LShift",
            (0x2B, false) => "\\",
            (0x2C, false) => "Z",
            (0x2D, false) => "X",
            (0x2E, false) => "C",
            (0x2F, false) => "V",
            (0x30, false) => "B",
            (0x31, false) => "N",
            (0x32, false) => "M",
            (0x33, false) => ",",
            (0x34, false) => ".",
            (0x35, false) => "/",
            (0x36, false) => "RShift",
            (0x37, false) => "Num *",
            (0x37, true) => "PrtSc",
            (0x38, false) => "LAlt",
            (0x38, true) => "RAlt",
            (0x39, false) => "Space",
            (0x3A, false) => "Caps",
            (0x3B, false) => "F1",
            (0x3C, false) => "F2",
            (0x3D, false) => "F3",
            (0x3E, false) => "F4",
            (0x3F, false) => "F5",
            (0x40, false) => "F6",
            (0x41, false) => "F7",
            (0x42, false) => "F8",
            (0x43, false) => "F9",
            (0x44, false) => "F10",
            (0x45, false) => "NumLock",
            (0x46, false) => "Scroll",
            (0x47, false) => "Num 7",
            (0x47, true) => "Home",
            (0x48, false) => "Num 8",
            (0x48, true) => "↑",
            (0x49, false) => "Num 9",
            (0x49, true) => "PgUp",
            (0x4A, false) => "Num -",
            (0x4B, false) => "Num 4",
            (0x4B, true) => "←",
            (0x4C, false) => "Num 5",
            (0x4D, false) => "Num 6",
            (0x4D, true) => "→",
            (0x4E, false) => "Num +",
            (0x4F, false) => "Num 1",
            (0x4F, true) => "End",
            (0x50, false) => "Num 2",
            (0x50, true) => "↓",
            (0x51, false) => "Num 3",
            (0x51, true) => "PgDn",
            (0x52, false) => "Num 0",
            (0x52, true) => "Insert",
            (0x53, false) => "Num .",
            (0x53, true) => "Delete",
            (0x57, false) => "F11",
            (0x58, false) => "F12",
            (0x5B, true) => "Win",
            (0x5C, true) => "Win",
            (0x5D, true) => "Menu",
            _ => "?",
        }
    }

    pub fn display_label(self) -> String {
        let label = self.label();
        if label == "?" {
            format!("Key 0x{:02X}", self.scan)
        } else {
            label.to_string()
        }
    }
}

pub const ESC: KeyId = KeyId::plain(0x01);
pub const BACKSPACE: KeyId = KeyId::plain(0x0E);
pub const TAB: KeyId = KeyId::plain(0x0F);
pub const ENTER: KeyId = KeyId::plain(0x1C);
pub const CTRL: KeyId = KeyId::plain(0x1D);
#[allow(dead_code)]
pub const LSHIFT: KeyId = KeyId::plain(0x2A);
pub const RSHIFT: KeyId = KeyId::plain(0x36);
pub const LALT: KeyId = KeyId::plain(0x38);
pub const RALT: KeyId = KeyId::ext(0x38);
pub const RCTRL: KeyId = KeyId::ext(0x1D);
pub const SPACE: KeyId = KeyId::plain(0x39);
pub const CAPS: KeyId = KeyId::plain(0x3A);
pub const LWIN: KeyId = KeyId::ext(0x5B);
#[allow(dead_code)]
pub const RWIN: KeyId = KeyId::ext(0x5C);
pub const MENU: KeyId = KeyId::ext(0x5D);
pub const F1: KeyId = KeyId::plain(0x3B);
#[allow(dead_code)]
pub const F8: KeyId = KeyId::plain(0x42);
pub const LEFT: KeyId = KeyId::ext(0x4B);
pub const UP: KeyId = KeyId::ext(0x48);
pub const RIGHT: KeyId = KeyId::ext(0x4D);
pub const DOWN: KeyId = KeyId::ext(0x50);
pub const PRINT_SCREEN: KeyId = KeyId::ext(0x37);
pub const NUMPAD_0: KeyId = KeyId::plain(0x52);

pub const K_W: KeyId = KeyId::plain(0x11);
pub const K_A: KeyId = KeyId::plain(0x1E);
pub const K_S: KeyId = KeyId::plain(0x1F);
pub const K_D: KeyId = KeyId::plain(0x20);
pub const K_P: KeyId = KeyId::plain(0x19);
pub const K_L: KeyId = KeyId::plain(0x26);
pub const K_SEMI: KeyId = KeyId::plain(0x27);
pub const K_APOS: KeyId = KeyId::plain(0x28);
pub const K_I: KeyId = KeyId::plain(0x17);
pub const K_J: KeyId = KeyId::plain(0x24);
pub const K_K: KeyId = KeyId::plain(0x25);
#[allow(dead_code)]
pub const K_ZERO: KeyId = KeyId::plain(0x0B);

pub const WASD: [KeyId; 4] = [K_W, K_A, K_S, K_D];
pub const PALS: [KeyId; 4] = [K_P, K_L, K_SEMI, K_APOS];
pub const IJKL: [KeyId; 4] = [K_I, K_J, K_K, K_L];
pub const ARROWS: [KeyId; 4] = [UP, LEFT, DOWN, RIGHT];

/// All keys that take part in the mirror, in physical row order.
pub const ROW_NUMBER: [KeyId; 13] = [
    KeyId::plain(0x29),
    KeyId::plain(0x02),
    KeyId::plain(0x03),
    KeyId::plain(0x04),
    KeyId::plain(0x05),
    KeyId::plain(0x06),
    KeyId::plain(0x07),
    KeyId::plain(0x08),
    KeyId::plain(0x09),
    KeyId::plain(0x0A),
    KeyId::plain(0x0B),
    KeyId::plain(0x0C),
    KeyId::plain(0x0D),
];
pub const ROW_TOP: [KeyId; 13] = [
    KeyId::plain(0x10),
    KeyId::plain(0x11),
    KeyId::plain(0x12),
    KeyId::plain(0x13),
    KeyId::plain(0x14),
    KeyId::plain(0x15),
    KeyId::plain(0x16),
    KeyId::plain(0x17),
    KeyId::plain(0x18),
    KeyId::plain(0x19),
    KeyId::plain(0x1A),
    KeyId::plain(0x1B),
    KeyId::plain(0x2B),
];
pub const ROW_HOME: [KeyId; 11] = [
    KeyId::plain(0x1E),
    KeyId::plain(0x1F),
    KeyId::plain(0x20),
    KeyId::plain(0x21),
    KeyId::plain(0x22),
    KeyId::plain(0x23),
    KeyId::plain(0x24),
    KeyId::plain(0x25),
    KeyId::plain(0x26),
    KeyId::plain(0x27),
    KeyId::plain(0x28),
];
pub const ROW_BOTTOM: [KeyId; 10] = [
    KeyId::plain(0x2C),
    KeyId::plain(0x2D),
    KeyId::plain(0x2E),
    KeyId::plain(0x2F),
    KeyId::plain(0x30),
    KeyId::plain(0x31),
    KeyId::plain(0x32),
    KeyId::plain(0x33),
    KeyId::plain(0x34),
    KeyId::plain(0x35),
];

pub const TYPING_ROWS: [&[KeyId]; 4] = [&ROW_NUMBER, &ROW_TOP, &ROW_HOME, &ROW_BOTTOM];

pub fn is_typing_key(key: KeyId) -> bool {
    TYPING_ROWS.iter().any(|row| row.contains(&key))
}

/// Keys the user may pick for the WASD home (besides the standard presets).
pub fn can_be_movement_key(key: KeyId) -> bool {
    is_typing_key(key)
        || matches!(
            key,
            LEFT | UP | RIGHT | DOWN
                | KeyId { scan: 0x52, ext: true } // Insert
                | KeyId { scan: 0x47, ext: true } // Home
                | KeyId { scan: 0x49, ext: true } // PgUp
                | KeyId { scan: 0x53, ext: true } // Delete
                | KeyId { scan: 0x4F, ext: true } // End
                | KeyId { scan: 0x51, ext: true } // PgDn
        )
}

pub fn is_modifier_key(key: KeyId) -> bool {
    matches!(
        (key.scan, key.ext),
        (0x2A, false)
            | (0x36, false)
            | (0x1D, false)
            | (0x1D, true)
            | (0x38, false)
            | (0x38, true)
            | (0x5B, true)
            | (0x5C, true)
    )
}

pub fn is_arrow_key(key: KeyId) -> bool {
    matches!(key, LEFT | UP | RIGHT | DOWN)
}

/// One key event as seen by the hook, before any mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RawKey {
    pub key: KeyId,
    pub vk: u32,
    pub down: bool,
}

impl RawKey {
    pub fn new(key: KeyId, vk: u32, down: bool) -> Self {
        Self { key, vk, down }
    }

    /// Friendly label for a captured key. Falls back to the VK for keys that
    /// are not on our US-QWERTY drawing (media keys, vendor keys and so on).
    pub fn label(&self) -> String {
        let label = self.key.label();
        if label != "?" {
            label.to_string()
        } else if let Some(vk) = vk_label(self.vk) {
            vk.to_string()
        } else {
            format!("VK 0x{:02X}", self.vk)
        }
    }
}

pub fn vk_label(vk: u32) -> Option<&'static str> {
    Some(match vk {
        0x08 => "Backspace",
        0x09 => "Tab",
        0x0D => "Enter",
        0x13 => "Pause",
        0x14 => "Caps Lock",
        0x1B => "Esc",
        0x20 => "Space",
        0x21 => "Page Up",
        0x22 => "Page Down",
        0x23 => "End",
        0x24 => "Home",
        0x25 => "←",
        0x26 => "↑",
        0x27 => "→",
        0x28 => "↓",
        0x2C => "PrtSc",
        0x2D => "Insert",
        0x2E => "Delete",
        0x5B | 0x5C => "Win",
        0x5D => "Menu",
        0x70..=0x87 => match vk {
            0x70 => "F1",
            0x71 => "F2",
            0x72 => "F3",
            0x73 => "F4",
            0x74 => "F5",
            0x75 => "F6",
            0x76 => "F7",
            0x77 => "F8",
            0x78 => "F9",
            0x79 => "F10",
            0x7A => "F11",
            0x7B => "F12",
            0x7C => "F13",
            0x7D => "F14",
            0x7E => "F15",
            0x7F => "F16",
            0x80 => "F17",
            0x81 => "F18",
            0x82 => "F19",
            0x83 => "F20",
            0x84 => "F21",
            0x85 => "F22",
            0x86 => "F23",
            _ => "F24",
        },
        0xAD => "Mute",
        0xAE => "Volume down",
        0xAF => "Volume up",
        0xB0 => "Next track",
        0xB1 => "Previous track",
        0xB2 => "Stop media",
        0xB3 => "Play / Pause",
        0xB4 => "Mail",
        0xB5 => "Media select",
        0xB6 => "Calculator",
        0xB7 => "My computer",
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// Keyboard check
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormFactor {
    Compact60,
    Compact65,
    Compact75,
    TenKeyless,
    FullSize,
}

impl FormFactor {
    pub const ALL: [FormFactor; 5] = [
        FormFactor::Compact60,
        FormFactor::Compact65,
        FormFactor::Compact75,
        FormFactor::TenKeyless,
        FormFactor::FullSize,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Compact60 => "60%",
            Self::Compact65 => "65%",
            Self::Compact75 => "75%",
            Self::TenKeyless => "TKL 80%",
            Self::FullSize => "96 / 100%",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Self::Compact60 => "No separate F row, no arrow keys and no numpad. Fn does the missing work.",
            Self::Compact65 => "Arrow keys are separate. The F row still lives on Fn. No numpad.",
            Self::Compact75 => "Dedicated F row and arrows in a tight block. No numpad.",
            Self::TenKeyless => "Dedicated F row, arrows and a navigation block. No numpad.",
            Self::FullSize => "A numeric keypad sits on the right. The alpha block still mirrors the same way.",
        }
    }

}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutStage {
    Esc,
    F1,
    F1Fn,
    Left,
    LeftFn,
    Numpad,
    Print,
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutOutcome {
    pub next: LayoutStage,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyboardProfile {
    pub esc_seen: bool,
    pub f_row_dedicated: bool,
    pub f_row_fn: bool,
    pub arrows_dedicated: bool,
    pub arrows_fn: bool,
    pub numpad: bool,
    pub print_screen: bool,
    pub form_override: Option<FormFactor>,
}

impl Default for KeyboardProfile {
    fn default() -> Self {
        Self {
            esc_seen: false,
            f_row_dedicated: false,
            f_row_fn: false,
            arrows_dedicated: false,
            arrows_fn: false,
            numpad: false,
            print_screen: false,
            form_override: None,
        }
    }
}

impl KeyboardProfile {
    pub fn reset_probes(&mut self) {
        let saved_override = self.form_override;
        self.esc_seen = false;
        self.f_row_dedicated = false;
        self.f_row_fn = false;
        self.arrows_dedicated = false;
        self.arrows_fn = false;
        self.numpad = false;
        self.print_screen = false;
        self.form_override = saved_override;
    }

    /// Detected form factor. A manual override wins when it is set.
    pub fn form_factor(&self) -> FormFactor {
        if let Some(over) = self.form_override {
            return over;
        }
        if self.numpad {
            FormFactor::FullSize
        } else if self.f_row_dedicated && self.arrows_dedicated {
            if self.print_screen {
                FormFactor::TenKeyless
            } else {
                FormFactor::Compact75
            }
        } else if self.arrows_dedicated {
            FormFactor::Compact65
        } else {
            FormFactor::Compact60
        }
    }

    pub fn f_row_label(&self) -> &'static str {
        if self.f_row_dedicated {
            "Dedicated F row"
        } else if self.f_row_fn {
            "On Fn layer"
        } else {
            "Not found"
        }
    }

    pub fn arrows_label(&self) -> &'static str {
        if self.arrows_dedicated {
            "Dedicated arrows"
        } else if self.arrows_fn {
            "On Fn layer"
        } else {
            "Not found"
        }
    }
}

fn needs_print_probe(profile: &KeyboardProfile) -> bool {
    profile.f_row_dedicated && profile.arrows_dedicated && !profile.numpad
}

/// Advance the keyboard check by one probe.
/// `raw` is `Some` when the user pressed a key, `None` when they chose
/// "No key here / Skip".
pub fn layout_advance(
    profile: &mut KeyboardProfile,
    fn_keys: &mut Vec<FnCombo>,
    stage: LayoutStage,
    raw: Option<RawKey>,
) -> LayoutOutcome {
    let mut error = None;
    let mut next = stage;

    match stage {
        LayoutStage::Esc => match raw {
            None => next = LayoutStage::F1,
            Some(ev) if ev.key == ESC => {
                profile.esc_seen = true;
                next = LayoutStage::F1;
            }
            Some(ev) => {
                error = Some(format!(
                    "That was {}. Press Esc, or choose “No key here”.",
                    ev.label()
                ));
            }
        },
        LayoutStage::F1 => match raw {
            None => next = LayoutStage::F1Fn,
            Some(ev) if ev.key == F1 => {
                profile.f_row_dedicated = true;
                profile.f_row_fn = false;
                next = LayoutStage::Left;
            }
            Some(ev) => {
                error = Some(format!(
                    "That was {}. Press F1 without Fn, or choose “No key here”.",
                    ev.label()
                ));
            }
        },
        LayoutStage::F1Fn => match raw {
            None => next = LayoutStage::Left,
            Some(ev) if ev.key == F1 => {
                profile.f_row_fn = true;
                add_fn_combo(fn_keys, FnCombo::from_raw("Fn + 1", ev));
                next = LayoutStage::Left;
            }
            Some(ev) => {
                error = Some(format!(
                    "That was {}. Hold Fn and press 1 (Windows should receive F1), or skip.",
                    ev.label()
                ));
            }
        },
        LayoutStage::Left => match raw {
            None => next = LayoutStage::LeftFn,
            Some(ev) if ev.key == LEFT => {
                profile.arrows_dedicated = true;
                profile.arrows_fn = false;
                next = LayoutStage::Numpad;
            }
            Some(ev) => {
                error = Some(format!(
                    "That was {}. Press ← without Fn, or choose “No key here”.",
                    ev.label()
                ));
            }
        },
        LayoutStage::LeftFn => match raw {
            None => next = LayoutStage::Numpad,
            Some(ev) if is_arrow_key(ev.key) => {
                profile.arrows_fn = true;
                add_fn_combo(fn_keys, FnCombo::from_raw("Fn + arrow", ev));
                next = LayoutStage::Numpad;
            }
            Some(ev) => {
                error = Some(format!(
                    "That was {}. Hold Fn and press the key that sends ←, or skip.",
                    ev.label()
                ));
            }
        },
        LayoutStage::Numpad => match raw {
            None => {
                profile.numpad = false;
                next = if needs_print_probe(profile) {
                    LayoutStage::Print
                } else {
                    LayoutStage::Done
                };
            }
            Some(ev) if ev.key == NUMPAD_0 => {
                profile.numpad = true;
                next = LayoutStage::Done;
            }
            Some(ev) => {
                error = Some(format!(
                    "That was {}. Press 0 on the numeric keypad, or choose “No key here”.",
                    ev.label()
                ));
            }
        },
        LayoutStage::Print => match raw {
            None => {
                profile.print_screen = false;
                next = LayoutStage::Done;
            }
            Some(ev) if ev.vk == 0x2C || ev.key == PRINT_SCREEN => {
                profile.print_screen = true;
                next = LayoutStage::Done;
            }
            Some(ev) => {
                error = Some(format!(
                    "That was {}. Press Print Screen, or choose “No key here”.",
                    ev.label()
                ));
            }
        },
        LayoutStage::Done => {}
    }

    LayoutOutcome { next, error }
}

// ---------------------------------------------------------------------------
// Fn layer
// ---------------------------------------------------------------------------

/// A combo the user presses with Fn. Windows never shows the Fn key itself,
/// only the key that arrives after the keyboard firmware handles it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FnCombo {
    /// The combo the user pressed, for example "Fn + Esc".
    pub combo: String,
    /// The key Windows received, for example 0 or F8.
    pub output: KeyId,
    pub output_vk: u32,
    pub output_label: String,
}

impl FnCombo {
    pub fn from_raw(combo: impl Into<String>, raw: RawKey) -> Self {
        Self {
            combo: combo.into(),
            output: raw.key,
            output_vk: raw.vk,
            output_label: raw.label(),
        }
    }
}

/// Add a combo. Returns false if this output key is already learned.
pub fn add_fn_combo(fn_keys: &mut Vec<FnCombo>, combo: FnCombo) -> bool {
    if fn_keys.iter().any(|c| c.output == combo.output) {
        return false;
    }
    fn_keys.push(combo);
    true
}

pub fn fn_protected_keys(fn_keys: &[FnCombo]) -> BTreeSet<KeyId> {
    fn_keys.iter().map(|c| c.output).collect()
}

// ---------------------------------------------------------------------------
// WASD home and the mirror
// ---------------------------------------------------------------------------

pub fn validate_wasd_choice(chosen: [KeyId; 4], fn_keys: &[FnCombo]) -> Result<(), String> {
    if chosen[0] == chosen[1]
        || chosen[0] == chosen[2]
        || chosen[0] == chosen[3]
        || chosen[1] == chosen[2]
        || chosen[1] == chosen[3]
        || chosen[2] == chosen[3]
    {
        return Err("Use four different keys: one for W, one for A, one for S and one for D.".into());
    }
    if chosen == WASD {
        return Ok(());
    }
    if chosen.iter().any(|k| WASD.contains(k)) {
        return Err(
            "That overlaps W A S D. Choose the “Left hand · W A S D” preset, or pick four keys outside W A S D."
                .into(),
        );
    }
    let protected = fn_protected_keys(fn_keys);
    for key in chosen {
        if !can_be_movement_key(key) {
            return Err(format!(
                "{} cannot be a movement key. Pick letters, numbers, punctuation or arrow keys.",
                key.display_label()
            ));
        }
        // A typing key made by Fn (for example 0 on Fn + Esc) must keep its
        // normal job. Fn-layer arrows may still be picked on purpose: the
        // user explicitly wants them to move.
        if is_typing_key(key) && protected.contains(&key) {
            return Err(format!(
                "{} is one of your Fn keys. Pick another key so the Fn combo keeps working.",
                key.display_label()
            ));
        }
    }
    Ok(())
}

/// The complete mirror for one WASD home.
#[derive(Clone, Debug, Default)]
pub struct Mirror {
    /// physical key -> key that Windows receives. Symmetric (a true swap).
    pub map: BTreeMap<KeyId, KeyId>,
    /// The eight keys that make up the two movement homes (or four if they
    /// are the same as W A S D).
    pub movement_keys: BTreeSet<KeyId>,
    /// Keys Windows receives as output of a learned Fn combo.
    pub fn_keys_protected: BTreeSet<KeyId>,
}

impl Mirror {
    pub fn output(&self, key: KeyId) -> KeyId {
        self.map.get(&key).copied().unwrap_or(key)
    }

    pub fn is_mapped(&self, key: KeyId) -> bool {
        self.map.contains_key(&key)
    }

    pub fn is_movement(&self, key: KeyId) -> bool {
        self.movement_keys.contains(&key)
    }

    pub fn is_fn_protected(&self, key: KeyId) -> bool {
        self.fn_keys_protected.contains(&key)
    }

    /// Number of physical keys that change.
    pub fn changed_count(&self) -> usize {
        self.map.len()
    }
}

/// Build the mirror.
///
/// 1. The four chosen keys swap with W, A, S, D one by one.
/// 2. Those eight keys and learned Fn outputs are removed from the typing
///    rows.
/// 3. In each row the remaining keys pair from the outside in and swap.
pub fn build_mirror(chosen: [KeyId; 4], fn_keys: &[FnCombo], _profile: &KeyboardProfile) -> Mirror {
    let mut map = BTreeMap::new();
    let mut movement_keys = BTreeSet::new();
    let fn_keys_protected = fn_protected_keys(fn_keys);

    // 1. WASD home <-> W A S D.
    for i in 0..4 {
        let from = chosen[i];
        let to = WASD[i];
        movement_keys.insert(from);
        movement_keys.insert(to);
        if from != to {
            map.insert(from, to);
            map.insert(to, from);
        }
    }

    let mut removed: BTreeSet<KeyId> = BTreeSet::new();
    removed.extend(WASD);
    removed.extend(chosen);
    removed.extend(fn_keys_protected.iter().copied());

    // 2 + 3. Reverse what is left of every typing row.
    for row in TYPING_ROWS {
        let remaining: Vec<KeyId> = row
            .iter()
            .copied()
            .filter(|key| !removed.contains(key))
            .collect();
        let n = remaining.len();
        for i in 0..n / 2 {
            let a = remaining[i];
            let b = remaining[n - 1 - i];
            if a != b && map.get(&a).is_none() && map.get(&b).is_none() {
                map.insert(a, b);
                map.insert(b, a);
            }
        }
    }

    Mirror {
        map,
        movement_keys,
        fn_keys_protected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(key: KeyId) -> RawKey {
        RawKey::new(key, 0, true)
    }

    fn combo(combo: &str, key: KeyId) -> FnCombo {
        FnCombo::from_raw(combo, raw(key))
    }

    #[test]
    fn pals_swaps_with_wasd() {
        let mirror = build_mirror(PALS, &[], &KeyboardProfile::default());
        assert_eq!(mirror.output(K_P), K_W);
        assert_eq!(mirror.output(K_L), K_A);
        assert_eq!(mirror.output(K_SEMI), K_S);
        assert_eq!(mirror.output(K_APOS), K_D);
        assert_eq!(mirror.output(K_W), K_P);
        assert_eq!(mirror.output(K_A), K_L);
        assert_eq!(mirror.output(K_S), K_SEMI);
        assert_eq!(mirror.output(K_D), K_APOS);
        for key in PALS.iter().chain(WASD.iter()) {
            assert!(mirror.is_movement(*key));
        }
    }

    #[test]
    fn pals_without_fn_keys_reverses_the_rest_of_each_row() {
        let mirror = build_mirror(PALS, &[], &KeyboardProfile::default());
        // Number row: ` 1 2 3 4 5 6 7 8 9 0 - =  ->  reversed.
        assert_eq!(mirror.output(KeyId::plain(0x29)), KeyId::plain(0x0D));
        assert_eq!(mirror.output(KeyId::plain(0x02)), KeyId::plain(0x0C));
        assert_eq!(mirror.output(KeyId::plain(0x03)), K_ZERO);
        assert_eq!(mirror.output(K_ZERO), KeyId::plain(0x03));
        assert_eq!(mirror.output(KeyId::plain(0x06)), KeyId::plain(0x08)); // 5 <-> 7
        assert_eq!(mirror.output(KeyId::plain(0x07)), KeyId::plain(0x07)); // 6 stays
        // Top row, without W and P: Q E R T Y U I O [ ] \.
        assert_eq!(mirror.output(KeyId::plain(0x10)), KeyId::plain(0x2B)); // Q <-> backslash
        assert_eq!(mirror.output(KeyId::plain(0x12)), KeyId::plain(0x1B)); // E <-> ]
        assert_eq!(mirror.output(KeyId::plain(0x13)), KeyId::plain(0x1A)); // R <-> [
        assert_eq!(mirror.output(KeyId::plain(0x14)), KeyId::plain(0x18)); // T <-> O
        assert_eq!(mirror.output(KeyId::plain(0x15)), KeyId::plain(0x17)); // Y <-> I
        assert_eq!(mirror.output(KeyId::plain(0x16)), KeyId::plain(0x16)); // U stays
        // Home row, without A S D L ; ': F G H J K.
        assert_eq!(mirror.output(KeyId::plain(0x21)), K_K); // F <-> K
        assert_eq!(mirror.output(KeyId::plain(0x22)), K_J); // G <-> J
        assert_eq!(mirror.output(KeyId::plain(0x23)), KeyId::plain(0x23)); // H stays
        // Bottom row: Z X C V B N M , . /.
        assert_eq!(mirror.output(KeyId::plain(0x2C)), KeyId::plain(0x35)); // Z <-> /
        assert_eq!(mirror.output(KeyId::plain(0x2D)), KeyId::plain(0x34)); // X <-> .
        assert_eq!(mirror.output(KeyId::plain(0x2E)), KeyId::plain(0x33)); // C <-> ,
        assert_eq!(mirror.output(KeyId::plain(0x2F)), KeyId::plain(0x32)); // V <-> M
        assert_eq!(mirror.output(KeyId::plain(0x30)), KeyId::plain(0x31)); // B <-> N
    }

    #[test]
    fn fn_zero_is_never_mirrored() {
        let fn_keys = vec![combo("Fn + Esc", K_ZERO), combo("Fn + 8", F8)];
        let mirror = build_mirror(PALS, &fn_keys, &KeyboardProfile::default());
        assert_eq!(mirror.output(K_ZERO), K_ZERO);
        assert!(!mirror.is_mapped(K_ZERO));
        assert!(mirror.is_fn_protected(K_ZERO));
        // Number row without 0: ` 1 2 3 4 5 6 7 8 9 - =.
        assert_eq!(mirror.output(KeyId::plain(0x29)), KeyId::plain(0x0D)); // ` <-> =
        assert_eq!(mirror.output(KeyId::plain(0x02)), KeyId::plain(0x0C)); // 1 <-> -
        assert_eq!(mirror.output(KeyId::plain(0x03)), KeyId::plain(0x0A)); // 2 <-> 9
        assert_eq!(mirror.output(KeyId::plain(0x04)), KeyId::plain(0x09)); // 3 <-> 8
        assert_eq!(mirror.output(KeyId::plain(0x05)), KeyId::plain(0x08)); // 4 <-> 7
        assert_eq!(mirror.output(KeyId::plain(0x06)), KeyId::plain(0x07)); // 5 <-> 6
    }

    #[test]
    fn protected_keys_never_change() {
        let mirror = build_mirror(PALS, &[combo("Fn + 8", F8)], &KeyboardProfile::default());
        for key in [
            ENTER, BACKSPACE, TAB, CAPS, SPACE, ESC, LSHIFT, RSHIFT, CTRL, LALT, RALT, LWIN, RWIN,
            MENU, F1, F8, LEFT, UP, RIGHT, DOWN, NUMPAD_0, PRINT_SCREEN, KeyId::ext(0x5D),
        ] {
            assert!(!mirror.is_mapped(key), "{} must stay put", key.label());
            assert_eq!(mirror.output(key), key);
        }
    }

    #[test]
    fn map_is_a_true_swap() {
        let mirror = build_mirror(PALS, &[combo("Fn + Esc", K_ZERO)], &KeyboardProfile::default());
        for (from, to) in &mirror.map {
            assert_eq!(mirror.map.get(to), Some(from), "not symmetric: {from:?} -> {to:?}");
            assert_ne!(from, to);
        }
        // P, L, ;, ' are not mapped to themselves; all 8 movement keys are swapped.
        for key in PALS.iter().chain(WASD.iter()) {
            assert_ne!(mirror.output(*key), *key);
        }
    }

    #[test]
    fn default_wasd_mirrors_the_two_halves() {
        let mirror = build_mirror(WASD, &[], &KeyboardProfile::default());
        // W A S D stay on themselves and are still marked as the movement home.
        for key in WASD {
            assert_eq!(mirror.output(key), key);
            assert!(!mirror.is_mapped(key));
            assert!(mirror.is_movement(key));
        }
        // Outside the WASD block the rows reverse.
        assert_eq!(mirror.output(KeyId::plain(0x10)), KeyId::plain(0x2B)); // Q <-> \
        assert_eq!(mirror.output(KeyId::plain(0x12)), KeyId::plain(0x1B)); // E <-> ]
        assert_eq!(mirror.output(KeyId::plain(0x14)), KeyId::plain(0x19)); // T <-> P
        // Home row without A S D: F G H J K L ; '.
        assert_eq!(mirror.output(KeyId::plain(0x21)), K_APOS); // F <-> '
        assert_eq!(mirror.output(KeyId::plain(0x22)), K_SEMI); // G <-> ;
        assert_eq!(mirror.output(KeyId::plain(0x23)), K_L); // H <-> L
        assert_eq!(mirror.output(K_J), K_K);
    }

    #[test]
    fn ijkl_preset_works() {
        let mirror = build_mirror(IJKL, &[], &KeyboardProfile::default());
        assert_eq!(mirror.output(K_I), K_W);
        assert_eq!(mirror.output(K_J), K_A);
        assert_eq!(mirror.output(K_K), K_S);
        assert_eq!(mirror.output(K_L), K_D);
        assert_eq!(mirror.output(K_W), K_I);
        assert_eq!(mirror.output(K_D), K_L);
    }

    #[test]
    fn arrow_preset_works() {
        let fn_keys = vec![combo("Fn + arrow", LEFT)];
        let mut profile = KeyboardProfile::default();
        profile.arrows_fn = true;
        let mirror = build_mirror(ARROWS, &fn_keys, &profile);
        assert_eq!(mirror.output(UP), K_W);
        assert_eq!(mirror.output(LEFT), K_A);
        assert_eq!(mirror.output(DOWN), K_S);
        assert_eq!(mirror.output(RIGHT), K_D);
        assert_eq!(mirror.output(K_W), UP);
    }

    #[test]
    fn wasd_choice_validation() {
        assert!(validate_wasd_choice(PALS, &[]).is_ok());
        assert!(validate_wasd_choice(WASD, &[]).is_ok());
        assert!(validate_wasd_choice(IJKL, &[]).is_ok());
        assert!(validate_wasd_choice(ARROWS, &[]).is_ok());
        // Duplicate.
        assert!(validate_wasd_choice([K_P, K_P, K_SEMI, K_APOS], &[]).is_err());
        // Partial overlap with WASD.
        assert!(validate_wasd_choice([K_P, K_A, K_SEMI, K_APOS], &[]).is_err());
        // Not a movement key.
        assert!(validate_wasd_choice([SPACE, K_L, K_SEMI, K_APOS], &[]).is_err());
        assert!(validate_wasd_choice([ENTER, K_L, K_SEMI, K_APOS], &[]).is_err());
        // Fn-protected typing key.
        let fn_keys = vec![combo("Fn + Esc", K_ZERO)];
        assert!(validate_wasd_choice([K_ZERO, K_L, K_SEMI, K_APOS], &fn_keys).is_err());
    }

    #[test]
    fn fn_combos_are_deduplicated() {
        let mut fn_keys = Vec::new();
        assert!(add_fn_combo(&mut fn_keys, combo("Fn + 1", F1)));
        assert!(!add_fn_combo(&mut fn_keys, combo("Fn + other", F1)));
        assert!(add_fn_combo(&mut fn_keys, combo("Fn + Esc", K_ZERO)));
        assert_eq!(fn_keys.len(), 2);
    }

    fn press(stage: LayoutStage, profile: &mut KeyboardProfile, fn_keys: &mut Vec<FnCombo>, key: Option<RawKey>) -> LayoutOutcome {
        layout_advance(profile, fn_keys, stage, key)
    }

    #[test]
    fn sixty_percent_is_detected_with_its_fn_layer() {
        let mut p = KeyboardProfile::default();
        let mut fn_keys = Vec::new();

        let out = press(LayoutStage::Esc, &mut p, &mut fn_keys, Some(raw(ESC)));
        assert_eq!(out.next, LayoutStage::F1);
        assert!(p.esc_seen);

        // No F1 key on the board.
        let out = press(LayoutStage::F1, &mut p, &mut fn_keys, None);
        assert_eq!(out.next, LayoutStage::F1Fn);

        // Fn + 1 arrives as F1.
        let out = press(LayoutStage::F1Fn, &mut p, &mut fn_keys, Some(raw(F1)));
        assert_eq!(out.next, LayoutStage::Left);
        assert!(p.f_row_fn && !p.f_row_dedicated);
        assert_eq!(fn_keys.len(), 1);
        assert_eq!(fn_keys[0].output, F1);

        // No arrow key in the dedicated layer.
        let out = press(LayoutStage::Left, &mut p, &mut fn_keys, None);
        assert_eq!(out.next, LayoutStage::LeftFn);
        let out = press(LayoutStage::LeftFn, &mut p, &mut fn_keys, None);
        assert_eq!(out.next, LayoutStage::Numpad);

        // No numpad: no Print Screen probe is needed on a 60%.
        let out = press(LayoutStage::Numpad, &mut p, &mut fn_keys, None);
        assert_eq!(out.next, LayoutStage::Done);
        assert_eq!(p.form_factor(), FormFactor::Compact60);
    }

    #[test]
    fn sixty_percent_with_fn_arrows_records_the_arrow_combo() {
        let mut p = KeyboardProfile::default();
        let mut fn_keys = Vec::new();
        p.arrows_fn = false;
        let _ = press(LayoutStage::Left, &mut p, &mut fn_keys, None);
        let out = press(LayoutStage::LeftFn, &mut p, &mut fn_keys, Some(raw(LEFT)));
        assert_eq!(out.next, LayoutStage::Numpad);
        assert!(p.arrows_fn);
        assert_eq!(fn_keys.last().unwrap().output, LEFT);
        let _ = press(LayoutStage::Numpad, &mut p, &mut fn_keys, None);
        assert_eq!(p.form_factor(), FormFactor::Compact60);
    }

    #[test]
    fn sixty_five_has_dedicated_arrows() {
        let mut p = KeyboardProfile::default();
        let mut fn_keys = Vec::new();
        let _ = press(LayoutStage::Esc, &mut p, &mut fn_keys, Some(raw(ESC)));
        let _ = press(LayoutStage::F1, &mut p, &mut fn_keys, None);
        let _ = press(LayoutStage::F1Fn, &mut p, &mut fn_keys, None);
        let out = press(LayoutStage::Left, &mut p, &mut fn_keys, Some(raw(LEFT)));
        assert_eq!(out.next, LayoutStage::Numpad);
        let out = press(LayoutStage::Numpad, &mut p, &mut fn_keys, None);
        // No F row, so Print Screen is not asked.
        assert_eq!(out.next, LayoutStage::Done);
        assert_eq!(p.form_factor(), FormFactor::Compact65);
    }

    #[test]
    fn seventy_five_versus_tkl() {
        // 75%: dedicated F row + arrows, no numpad, no Print Screen.
        let mut p = KeyboardProfile::default();
        let mut fn_keys = Vec::new();
        let _ = press(LayoutStage::Esc, &mut p, &mut fn_keys, Some(raw(ESC)));
        let _ = press(LayoutStage::F1, &mut p, &mut fn_keys, Some(raw(F1)));
        let _ = press(LayoutStage::Left, &mut p, &mut fn_keys, Some(raw(LEFT)));
        let out = press(LayoutStage::Numpad, &mut p, &mut fn_keys, None);
        assert_eq!(out.next, LayoutStage::Print);
        let out = press(LayoutStage::Print, &mut p, &mut fn_keys, None);
        assert_eq!(out.next, LayoutStage::Done);
        assert_eq!(p.form_factor(), FormFactor::Compact75);

        // TKL: same, but Print Screen is found.
        let mut p = KeyboardProfile::default();
        let mut fn_keys = Vec::new();
        let _ = press(LayoutStage::Esc, &mut p, &mut fn_keys, Some(raw(ESC)));
        let _ = press(LayoutStage::F1, &mut p, &mut fn_keys, Some(raw(F1)));
        let _ = press(LayoutStage::Left, &mut p, &mut fn_keys, Some(raw(LEFT)));
        let _ = press(LayoutStage::Numpad, &mut p, &mut fn_keys, None);
        let raw_ps = RawKey::new(KeyId::ext(0x37), 0x2C, true);
        let out = press(LayoutStage::Print, &mut p, &mut fn_keys, Some(raw_ps));
        assert_eq!(out.next, LayoutStage::Done);
        assert_eq!(p.form_factor(), FormFactor::TenKeyless);
    }

    #[test]
    fn full_size_skips_the_print_probe() {
        let mut p = KeyboardProfile::default();
        let mut fn_keys = Vec::new();
        let _ = press(LayoutStage::Esc, &mut p, &mut fn_keys, Some(raw(ESC)));
        let _ = press(LayoutStage::F1, &mut p, &mut fn_keys, Some(raw(F1)));
        let _ = press(LayoutStage::Left, &mut p, &mut fn_keys, Some(raw(LEFT)));
        // Numpad 0 can arrive with NumLock off (VK Insert) but same scan code.
        let num0 = RawKey::new(NUMPAD_0, 0x2D, true);
        let out = press(LayoutStage::Numpad, &mut p, &mut fn_keys, Some(num0));
        assert_eq!(out.next, LayoutStage::Done);
        assert_eq!(p.form_factor(), FormFactor::FullSize);
    }

    #[test]
    fn wrong_keys_are_rejected_without_changing_state() {
        let mut p = KeyboardProfile::default();
        let mut fn_keys = Vec::new();
        let out = press(LayoutStage::F1, &mut p, &mut fn_keys, Some(raw(K_P)));
        assert_eq!(out.next, LayoutStage::F1);
        assert!(out.error.is_some());
        assert!(!p.f_row_dedicated);

        let out = press(LayoutStage::Left, &mut p, &mut fn_keys, Some(raw(UP)));
        assert_eq!(out.next, LayoutStage::Left);
        assert!(out.error.is_some());

        // Fn arrow probe accepts any arrow, not a letter.
        let out = press(LayoutStage::LeftFn, &mut p, &mut fn_keys, Some(raw(K_P)));
        assert_eq!(out.next, LayoutStage::LeftFn);
        assert!(out.error.is_some());
        assert!(!p.arrows_fn);
    }

    #[test]
    fn manual_override_wins() {
        let mut p = KeyboardProfile::default();
        p.form_override = Some(FormFactor::TenKeyless);
        assert_eq!(p.form_factor(), FormFactor::TenKeyless);
        p.reset_probes();
        assert_eq!(p.form_factor(), FormFactor::TenKeyless);
        p.form_override = None;
        assert_eq!(p.form_factor(), FormFactor::Compact60);
    }

    #[test]
    fn key_labels_are_right() {
        assert_eq!(KeyId::plain(0x1C).label(), "Enter");
        assert_eq!(KeyId::ext(0x1C).label(), "Num Enter");
        assert_eq!(K_ZERO.display_label(), "0");
        assert_eq!(KeyId::plain(0x52).label(), "Num 0");
        assert_eq!(KeyId::ext(0x52).label(), "Insert");
        assert_eq!(LEFT.display_label(), "←");
    }
}
