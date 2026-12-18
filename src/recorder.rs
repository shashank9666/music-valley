use crate::audio::AudioEngine;
use crate::keymap::note_name;
use std::collections::{HashMap, HashSet};
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct RecordedNote {
    pub midi: u8,
    pub start_sec: f32,
    pub duration_sec: f32,
}

pub struct Recorder {
    pub is_recording: bool,
    pub is_playing: bool,
    pub notes: Vec<RecordedNote>,
    record_start: Option<Instant>,
    pending_notes: HashMap<u8, f32>,
    play_start: Option<Instant>,
    last_play_sec: f32,
    playing_notes: HashSet<u8>,
}

impl Default for Recorder {
    fn default() -> Self {
        Self {
            is_recording: false,
            is_playing: false,
            notes: Vec::new(),
            record_start: None,
            pending_notes: HashMap::new(),
            play_start: None,
            last_play_sec: 0.0,
            playing_notes: HashSet::new(),
        }
    }
}

impl Recorder {
    pub fn start_recording(&mut self) {
        self.stop_playback_only();
        self.notes.clear();
        self.pending_notes.clear();
        self.record_start = Some(Instant::now());
        self.is_recording = true;
    }

    pub fn stop_recording(&mut self) {
        if !self.is_recording {
            return;
        }
        let now_sec = self
            .record_start
            .map(|t| t.elapsed().as_secs_f32())
            .unwrap_or(0.0);
        for (midi, start) in self.pending_notes.drain() {
            self.notes.push(RecordedNote {
                midi,
                start_sec: start,
                duration_sec: (now_sec - start).max(0.08),
            });
        }
        self.notes.sort_by(|a, b| a.start_sec.total_cmp(&b.start_sec));
        self.is_recording = false;
        self.record_start = None;
    }

    pub fn on_note_on(&mut self, midi: u8) {
        if !self.is_recording {
            return;
        }
        if let Some(start) = self.record_start {
            let t = start.elapsed().as_secs_f32();
            self.pending_notes.insert(midi, t);
        }
    }

    pub fn on_note_off(&mut self, midi: u8) {
        if !self.is_recording {
            return;
        }
        if let (Some(start), Some(note_start)) = (self.record_start, self.pending_notes.remove(&midi))
        {
            let t = start.elapsed().as_secs_f32();
            self.notes.push(RecordedNote {
                midi,
                start_sec: note_start,
                duration_sec: (t - note_start).max(0.08),
            });
        }
    }

    pub fn start_playback(&mut self) {
        if self.notes.is_empty() {
            return;
        }
        self.stop_recording();
        self.is_playing = true;
        self.play_start = Some(Instant::now());
        self.last_play_sec = -0.001;
        self.playing_notes.clear();
    }

    pub fn stop_playback(&mut self, audio: &AudioEngine, active_notes: &mut HashSet<u8>) {
        for &m in &self.playing_notes {
            audio.note_off(m);
            active_notes.remove(&m);
        }
        self.stop_playback_only();
    }

    fn stop_playback_only(&mut self) {
        self.is_playing = false;
        self.play_start = None;
        self.last_play_sec = 0.0;
        self.playing_notes.clear();
    }

    pub fn update_playback(&mut self, audio: &AudioEngine, active_notes: &mut HashSet<u8>) {
        if !self.is_playing {
            return;
        }
        let Some(start) = self.play_start else {
            self.is_playing = false;
            return;
        };
        let now = start.elapsed().as_secs_f32();
        let mut max_end = 0.0_f32;

        for note in &self.notes {
            let end = note.start_sec + note.duration_sec;
            if end > max_end {
                max_end = end;
            }
            if note.start_sec > self.last_play_sec && note.start_sec <= now {
                audio.note_on(note.midi, 0.85);
                active_notes.insert(note.midi);
                self.playing_notes.insert(note.midi);
            }
            if end > self.last_play_sec && end <= now && self.playing_notes.remove(&note.midi) {
                audio.note_off(note.midi);
                active_notes.remove(&note.midi);
            }
        }

        self.last_play_sec = now;
        if now > max_end + 0.15 {
            self.stop_playback(audio, active_notes);
        }
    }

    pub fn summary_text(&self) -> String {
        if self.notes.is_empty() {
            "No recorded notes".to_string()
        } else {
            let preview: Vec<String> = self
                .notes
                .iter()
                .take(12)
                .map(|n| note_name(n.midi))
                .collect();
            let suffix = if self.notes.len() > 12 { " ..." } else { "" };
            format!("{} notes: {}{}", self.notes.len(), preview.join(" "), suffix)
        }
    }
}
