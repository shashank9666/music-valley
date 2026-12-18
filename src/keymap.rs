use egui::Key;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const CONFIG_PATH: &str = "music_valley_keymap.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyMap {
    /// Maps a keyboard key name (e.g. "A", "W", "Semicolon") to a semitone offset from base_octave * 12.
    pub bindings: BTreeMap<String, i32>,
}

impl Default for KeyMap {
    fn default() -> Self {
        let mut bindings = BTreeMap::new();
        // Standard 1.5-octave QWERTY piano layout starting at C (offset 0)
        let defaults = [
            ("A", 0),         // C
            ("W", 1),         // C#
            ("S", 2),         // D
            ("E", 3),         // D#
            ("D", 4),         // E
            ("F", 5),         // F
            ("T", 6),         // F#
            ("G", 7),         // G
            ("Y", 8),         // G#
            ("H", 9),         // A
            ("U", 10),        // A#
            ("J", 11),        // B
            ("K", 12),        // C+1
            ("O", 13),        // C#+1
            ("L", 14),        // D+1
            ("P", 15),        // D#+1
            ("Semicolon", 16), // E+1
            ("Quote", 17),    // F+1
        ];
        for (k, offset) in defaults {
            bindings.insert(k.to_string(), offset);
        }
        Self { bindings }
    }
}

impl KeyMap {
    pub fn load_or_default() -> Self {
        if Path::new(CONFIG_PATH).exists() {
            if let Ok(data) = fs::read_to_string(CONFIG_PATH) {
                if let Ok(parsed) = serde_json::from_str::<KeyMap>(&data) {
                    return parsed;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(CONFIG_PATH, json);
        }
    }

    pub fn export_to_file(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn import_from_file(path: &Path) -> Result<Self, String> {
        let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&data).map_err(|e| e.to_string())
    }

    pub fn reset(&mut self) {
        *self = Self::default();
        self.save();
    }

    pub fn apply_extended_preset(&mut self, extended: bool) {
        *self = Self::default();
        if extended {
            // Add lower octave on bottom row (Z..Slash)
            let lower = [
                ("Z", -12), // C3
                ("S", -11), // keep home row intact; use X/C/V/B/N/M/,/./ /
            ];
            let _ = lower;
            let bottom_row = [
                ("Z", -12),
                ("X", -10),
                ("C", -8),
                ("V", -7),
                ("B", -5),
                ("N", -3),
                ("M", -1),
                ("Comma", 18),
                ("Period", 20),
                ("Slash", 22),
            ];
            for (k, offset) in bottom_row {
                self.bindings.insert(k.to_string(), offset);
            }
        }
        self.save();
    }

    pub fn bind_key(&mut self, key: Key, semitone_offset: i32) {
        let key_name = key_to_string(key);
        // Remove any previous binding to this semitone_offset if desired, or allow one-to-one:
        self.bindings.retain(|_, &mut v| v != semitone_offset);
        self.bindings.insert(key_name, semitone_offset);
        self.save();
    }

    pub fn key_for_offset(&self, semitone_offset: i32) -> Option<String> {
        self.bindings
            .iter()
            .find(|(_, &v)| v == semitone_offset)
            .map(|(k, _)| short_key_label(k))
    }

    pub fn offset_for_key(&self, key: Key) -> Option<i32> {
        let name = key_to_string(key);
        self.bindings.get(&name).copied()
    }
}

pub fn key_to_string(key: Key) -> String {
    format!("{key:?}")
}

pub fn short_key_label(name: &str) -> String {
    match name {
        "Semicolon" => ";".to_string(),
        "Quote" => "'".to_string(),
        "Comma" => ",".to_string(),
        "Period" => ".".to_string(),
        "Slash" => "/".to_string(),
        "OpenBracket" => "[".to_string(),
        "CloseBracket" => "]".to_string(),
        "Backslash" => "\\".to_string(),
        "Minus" => "-".to_string(),
        "Equals" => "=".to_string(),
        other => other.to_string(),
    }
}

pub fn note_name(midi_note: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let name = NAMES[(midi_note % 12) as usize];
    let octave = (midi_note as i32 / 12) - 1;
    format!("{name}{octave}")
}

pub fn is_black_key(midi_note: u8) -> bool {
    matches!(midi_note % 12, 1 | 3 | 6 | 8 | 10)
}
