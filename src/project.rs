use crate::keymap::KeyMap;
use crate::piano::PianoPreset;
use crate::theme::ThemeKind;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MusicValleyProject {
    pub name: String,
    pub theme: ThemeKind,
    pub preset: PianoPreset,
    pub base_octave: i32,
    pub transpose: i32,
    pub metronome_bpm: u32,
    pub volume: f32,
    pub keymap: KeyMap,
}

impl MusicValleyProject {
    pub fn save_to_file(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&data).map_err(|e| e.to_string())
    }
}
