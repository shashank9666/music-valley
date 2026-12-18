use crate::audio::{AudioEngine, InstrumentKind};
use crate::brand::draw_logo;
use crate::keyboard_view::draw_keyboard_view;
use crate::keymap::{note_name, short_key_label, KeyMap};
use crate::piano::{draw_piano, PianoPreset};
use crate::practice::{PracticeState, SONGS};
use crate::project::MusicValleyProject;
use crate::recorder::Recorder;
use crate::theme::{ThemeKind, ThemePalette};
use crate::theory::{detect_chord, ScaleKind};
use egui::{Color32, CornerRadius, Frame, Key, Margin, RichText, Stroke};
use std::collections::HashSet;

pub struct MusicValleyApp {
    audio: AudioEngine,
    theme: ThemeKind,
    preset: PianoPreset,
    instrument: InstrumentKind,
    scale: ScaleKind,
    piano_ratio: f32,
    keymap: KeyMap,
    base_octave: i32,
    transpose: i32,
    sustain_pedal: bool,
    muted: bool,
    metronome_on: bool,
    metronome_bpm: u32,
    volume: f32,
    active_notes: HashSet<u8>,
    keyboard_notes: HashSet<u8>,
    mouse_notes: HashSet<u8>,
    recorder: Recorder,
    practice: PracticeState,
    mapping_mode: bool,
    learning_offset: Option<i32>,
}

impl MusicValleyApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let theme = ThemeKind::Dark;
        let palette = ThemePalette::from_kind(theme);
        palette.apply_to_ctx(&cc.egui_ctx, theme);

        Self {
            audio: AudioEngine::new(),
            theme,
            preset: PianoPreset::Beginner,
            instrument: InstrumentKind::GrandPiano,
            scale: ScaleKind::None,
            piano_ratio: 0.54,
            keymap: KeyMap::load_or_default(),
            base_octave: 4, // C4 = MIDI 60
            transpose: 0,
            sustain_pedal: false,
            muted: false,
            metronome_on: false,
            metronome_bpm: 120,
            volume: 0.8,
            active_notes: HashSet::new(),
            keyboard_notes: HashSet::new(),
            mouse_notes: HashSet::new(),
            recorder: Recorder::default(),
            practice: PracticeState::default(),
            mapping_mode: false,
            learning_offset: None,
        }
    }

    fn base_midi(&self) -> u8 {
        ((self.base_octave + 1) * 12).clamp(24, 84) as u8
    }

    fn play_note(&mut self, midi: u8) {
        let transposed = (midi as i32 + self.transpose).clamp(0, 127) as u8;
        self.audio.note_on(transposed, 0.85);
        self.recorder.on_note_on(transposed);
        self.practice.on_note_played(transposed);
    }

    fn stop_note(&mut self, midi: u8) {
        let transposed = (midi as i32 + self.transpose).clamp(0, 127) as u8;
        self.audio.note_off(transposed);
        self.recorder.on_note_off(transposed);
    }

    fn handle_keyboard_input(&mut self, ctx: &egui::Context) {
        // Octave shortcuts (Z / X) when not mapping
        if !self.mapping_mode {
            ctx.input(|i| {
                if i.key_pressed(Key::Z) {
                    self.base_octave = (self.base_octave - 1).max(1);
                }
                if i.key_pressed(Key::X) {
                    self.base_octave = (self.base_octave + 1).min(6);
                }
            });
        }

        // If in mapping mode and waiting for a key press
        if self.mapping_mode {
            if let Some(offset) = self.learning_offset {
                let pressed_key = ctx.input(|i| {
                    i.events.iter().find_map(|ev| {
                        if let egui::Event::Key {
                            key,
                            pressed: true,
                            repeat: false,
                            ..
                        } = ev
                        {
                            Some(*key)
                        } else {
                            None
                        }
                    })
                });
                if let Some(k) = pressed_key {
                    if k != Key::Escape {
                        self.keymap.bind_key(k, offset);
                    }
                    self.learning_offset = None;
                }
            }
            return;
        }

        // Normal piano playing via keyboard
        let base = self.base_midi();
        let mut new_kb_notes = HashSet::new();

        ctx.input(|i| {
            for (key_name, &offset) in &self.keymap.bindings {
                if let Some(key) = parse_key_name(key_name) {
                    if i.key_down(key) {
                        let midi = (base as i32 + offset).clamp(0, 127) as u8;
                        new_kb_notes.insert(midi);
                    }
                }
            }
        });

        for &m in &new_kb_notes {
            if !self.keyboard_notes.contains(&m) {
                self.play_note(m);
                self.active_notes.insert(m);
            }
        }
        let released: Vec<u8> = self
            .keyboard_notes
            .iter()
            .copied()
            .filter(|m| !new_kb_notes.contains(m))
            .collect();
        for m in released {
            self.stop_note(m);
            self.active_notes.remove(&m);
        }
        self.keyboard_notes = new_kb_notes;
    }
}

impl eframe::App for MusicValleyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let palette = ThemePalette::from_kind(self.theme);
        palette.apply_to_ctx(ctx, self.theme);

        self.handle_keyboard_input(ctx);
        self.recorder
            .update_playback(&self.audio, &mut self.active_notes);
        if self.recorder.is_playing || self.recorder.is_recording {
            ctx.request_repaint();
        }

        // Ambient Liquid Glass background layer
        if palette.is_glass {
            let screen = ctx.screen_rect();
            let painter = ctx.layer_painter(egui::LayerId::background());
            painter.rect_filled(screen, 0.0, Color32::from_rgb(13, 18, 34));
            painter.circle_filled(
                screen.left_top() + egui::vec2(screen.width() * 0.22, screen.height() * 0.25),
                screen.width() * 0.28,
                Color32::from_rgba_unmultiplied(56, 189, 248, 32),
            );
            painter.circle_filled(
                screen.right_bottom() - egui::vec2(screen.width() * 0.20, screen.height() * 0.22),
                screen.width() * 0.30,
                Color32::from_rgba_unmultiplied(168, 85, 247, 28),
            );
        }

        let panel_frame = Frame::new()
            .fill(palette.panel_fill)
            .stroke(Stroke::new(1.0, palette.panel_stroke))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::same(14));

        egui::CentralPanel::default()
            .frame(Frame::new().fill(Color32::TRANSPARENT).inner_margin(Margin::same(16)))
            .show(ctx, |ui| {
                // Top Bar
                panel_frame.show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        draw_logo(ui, &palette);
                        ui.label(
                            RichText::new("Music Valley")
                                .size(20.0)
                                .strong()
                                .color(palette.text_primary),
                        );
                        ui.add_space(10.0);

                        // Piano Set / Preset Switcher
                        ui.label(RichText::new("Set:").color(palette.text_muted));
                        for p in PianoPreset::all() {
                            if ui.selectable_label(self.preset == p, p.label()).clicked() {
                                self.preset = p;
                                self.keymap.apply_extended_preset(p != PianoPreset::Beginner);
                            }
                        }

                        ui.separator();

                        // Theme Switcher
                        ui.label(RichText::new("Theme:").color(palette.text_muted));
                        for t in ThemeKind::all() {
                            if ui.selectable_label(self.theme == t, t.label()).clicked() {
                                self.theme = t;
                            }
                        }

                        ui.separator();

                        // Key Mapper Settings Window Toggle
                        let map_btn = ui.selectable_label(self.mapping_mode, "Key Mapper");
                        if map_btn.clicked() {
                            self.mapping_mode = !self.mapping_mode;
                            self.learning_offset = None;
                        }

                        // Practice & Lessons Toggle
                        if ui
                            .selectable_label(self.practice.open, "Practice")
                            .clicked()
                        {
                            self.practice.open = !self.practice.open;
                        }

                        ui.separator();

                        // Project Save / Open
                        if ui.button("Open Project").clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("Music Valley Project", &["mvproj", "json"])
                                .pick_file()
                            {
                                if let Ok(proj) = MusicValleyProject::load_from_file(&path) {
                                    self.theme = proj.theme;
                                    self.preset = proj.preset;
                                    self.base_octave = proj.base_octave;
                                    self.transpose = proj.transpose;
                                    self.metronome_bpm = proj.metronome_bpm;
                                    self.volume = proj.volume;
                                    self.keymap = proj.keymap;
                                    self.audio.set_volume(self.volume);
                                    self.audio.set_metronome(self.metronome_on, self.metronome_bpm);
                                }
                            }
                        }
                        if ui.button("Save Project").clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .set_file_name("untitled.mvproj")
                                .add_filter("Music Valley Project", &["mvproj", "json"])
                                .save_file()
                            {
                                let proj = MusicValleyProject {
                                    name: "Music Valley Project".to_string(),
                                    theme: self.theme,
                                    preset: self.preset,
                                    base_octave: self.base_octave,
                                    transpose: self.transpose,
                                    metronome_bpm: self.metronome_bpm,
                                    volume: self.volume,
                                    keymap: self.keymap.clone(),
                                };
                                let _ = proj.save_to_file(&path);
                            }
                        }
                    });
                });

                ui.add_space(8.0);

                // Piano Tools Bar (Sustain, Metronome, Octave, Transpose, Volume)
                panel_frame.show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        // Sustain Pedal
                        if ui
                            .selectable_label(self.sustain_pedal, "Sustain Pedal")
                            .clicked()
                        {
                            self.sustain_pedal = !self.sustain_pedal;
                            self.audio.set_sustain(self.sustain_pedal);
                        }

                        ui.separator();

                        // Metronome
                        if ui
                            .selectable_label(self.metronome_on, "Metronome")
                            .clicked()
                        {
                            self.metronome_on = !self.metronome_on;
                            self.audio.set_metronome(self.metronome_on, self.metronome_bpm);
                        }
                        let mut bpm = self.metronome_bpm;
                        if ui
                            .add(egui::DragValue::new(&mut bpm).range(40..=220).suffix(" BPM"))
                            .changed()
                        {
                            self.metronome_bpm = bpm;
                            self.audio.set_metronome(self.metronome_on, self.metronome_bpm);
                        }

                        ui.separator();

                        // Octave Controls
                        ui.label(RichText::new("Octave:").color(palette.text_muted));
                        if ui.button(" - ").clicked() {
                            self.base_octave = (self.base_octave - 1).max(1);
                        }
                        ui.label(
                            RichText::new(format!("C{}", self.base_octave))
                                .strong()
                                .color(palette.accent),
                        );
                        if ui.button(" + ").clicked() {
                            self.base_octave = (self.base_octave + 1).min(6);
                        }

                        ui.separator();

                        // Transpose
                        ui.label(RichText::new("Transpose:").color(palette.text_muted));
                        if ui
                            .add(egui::DragValue::new(&mut self.transpose).range(-12..=12).suffix(" st"))
                            .changed()
                        {}

                        ui.separator();

                        // Master Volume & Mute
                        if ui.selectable_label(self.muted, "Mute").clicked() {
                            self.muted = !self.muted;
                            self.audio.set_muted(self.muted);
                        }
                        ui.label(RichText::new("Vol:").color(palette.text_muted));
                        if ui
                            .add(egui::Slider::new(&mut self.volume, 0.0..=1.2).show_value(false))
                            .changed()
                        {
                            self.audio.set_volume(self.volume);
                        }

                        ui.separator();

                        // Instrument Selector
                        egui::ComboBox::from_id_salt("instrument_combo")
                            .selected_text(self.instrument.label())
                            .show_ui(ui, |ui| {
                                for inst in InstrumentKind::all() {
                                    if ui
                                        .selectable_value(&mut self.instrument, inst, inst.label())
                                        .changed()
                                    {
                                        self.audio.set_instrument(self.instrument);
                                    }
                                }
                            });

                        // Scale Selector
                        egui::ComboBox::from_id_salt("scale_combo")
                            .selected_text(format!("Scale: {}", self.scale.label()))
                            .show_ui(ui, |ui| {
                                for sc in ScaleKind::all() {
                                    ui.selectable_value(&mut self.scale, sc, sc.label());
                                }
                            });

                        ui.separator();

                        // Recorder Controls
                        let rec_label = if self.recorder.is_recording {
                            "Stop Rec"
                        } else {
                            "Record"
                        };
                        if ui
                            .selectable_label(self.recorder.is_recording, rec_label)
                            .clicked()
                        {
                            if self.recorder.is_recording {
                                self.recorder.stop_recording();
                            } else {
                                self.recorder.start_recording();
                            }
                        }

                        let play_label = if self.recorder.is_playing {
                            "Stop"
                        } else {
                            "Play"
                        };
                        if ui
                            .add_enabled(
                                !self.recorder.notes.is_empty() || self.recorder.is_playing,
                                egui::Button::new(play_label),
                            )
                            .clicked()
                        {
                            if self.recorder.is_playing {
                                self.recorder
                                    .stop_playback(&self.audio, &mut self.active_notes);
                            } else {
                                self.recorder.start_playback();
                            }
                        }

                        if ui
                            .add_enabled(!self.recorder.notes.is_empty(), egui::Button::new("Clear"))
                            .clicked()
                        {
                            self.recorder
                                .stop_playback(&self.audio, &mut self.active_notes);
                            self.recorder.notes.clear();
                        }

                        ui.label(
                            RichText::new(self.recorder.summary_text())
                                .small()
                                .color(palette.text_muted),
                        );
                    });
                });

                ui.add_space(10.0);

                // Status / Mapping Prompt
                if self.mapping_mode {
                    panel_frame.show(ui, |ui| {
                        let msg = if let Some(offset) = self.learning_offset {
                            let target_note = note_name(self.base_midi() + offset as u8);
                            format!(
                                "Press any computer keyboard key to bind it to {target_note} (Esc to cancel)..."
                            )
                        } else {
                            "Key Mapper Mode: Click any piano key below, then press a keyboard key to bind it.".to_string()
                        };
                        ui.label(RichText::new(msg).color(palette.accent).strong());
                    });
                    ui.add_space(10.0);
                }

                // Main Stage: Both Piano Tiles and Computer Keyboard with draggable splitter
                let total_stage_h = (ui.available_height() - 72.0).max(220.0);
                let piano_h = (total_stage_h * self.piano_ratio).clamp(85.0, total_stage_h - 105.0);
                let kb_h = (total_stage_h - piano_h - 14.0).clamp(95.0, total_stage_h - 95.0);

                panel_frame.show(ui, |ui| {
                    let action = draw_piano(
                        ui,
                        &palette,
                        self.preset.start_midi(self.base_octave),
                        self.preset.key_count(),
                        self.base_midi(),
                        &self.active_notes,
                        &mut self.mouse_notes,
                        &self.keymap,
                        self.mapping_mode,
                        self.learning_offset,
                        piano_h,
                    );

                    if let Some(offset) = action.clicked_offset_for_mapping {
                        self.learning_offset = Some(offset);
                    }
                    for m in action.pressed_notes {
                        self.play_note(m);
                        self.active_notes.insert(m);
                    }
                    for m in action.released_notes {
                        self.stop_note(m);
                        self.active_notes.remove(&m);
                    }
                });

                // Draggable Splitter Handle
                let (split_rect, split_resp) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 10.0),
                    egui::Sense::drag(),
                );
                if split_resp.hovered() || split_resp.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                }
                if split_resp.dragged() {
                    self.piano_ratio = (self.piano_ratio + split_resp.drag_delta().y / total_stage_h)
                        .clamp(0.22, 0.78);
                }
                let pill_rect = egui::Rect::from_center_size(
                    split_rect.center(),
                    egui::vec2(48.0, 4.0),
                );
                ui.painter().rect_filled(
                    pill_rect,
                    CornerRadius::same(2),
                    if split_resp.hovered() || split_resp.dragged() {
                        palette.accent
                    } else {
                        palette.panel_stroke
                    },
                );

                panel_frame.show(ui, |ui| {
                    let kb_action = draw_keyboard_view(
                        ui,
                        &palette,
                        self.base_midi(),
                        &self.active_notes,
                        &mut self.mouse_notes,
                        &self.keymap,
                        kb_h,
                    );
                    for m in kb_action.pressed_notes {
                        self.play_note(m);
                        self.active_notes.insert(m);
                    }
                    for m in kb_action.released_notes {
                        self.stop_note(m);
                        self.active_notes.remove(&m);
                    }
                });

                ui.add_space(12.0);

                // Bottom Status & Future Modules Strip
                panel_frame.show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!("Audio: {}", self.audio.status_text))
                                .small()
                                .color(palette.text_muted),
                        );
                        ui.separator();
                        let mut active_list: Vec<String> =
                            self.active_notes.iter().map(|&n| note_name(n)).collect();
                        active_list.sort();
                        let notes_str = if active_list.is_empty() {
                            "None".to_string()
                        } else {
                            active_list.join(", ")
                        };
                        ui.label(
                            RichText::new(format!("Active Notes: {notes_str}"))
                                .small()
                                .color(palette.text_primary),
                        );
                        if let Some(chord) = detect_chord(&self.active_notes) {
                            ui.separator();
                            ui.label(
                                RichText::new(format!("Chord: {chord}"))
                                    .small()
                                    .strong()
                                    .color(palette.accent),
                            );
                        }
                        ui.separator();
                        ui.label(
                            RichText::new("Shortcuts: Z/X = Octave | Coming soon: Music Sheet, Program Music, Record & Export")
                                .small()
                                .color(palette.text_muted),
                        );
                    });
                });
            });

        // Separate Key Mapper & Settings Window
        if self.mapping_mode {
            let mut open = self.mapping_mode;
            egui::Window::new("Key Mapper & Settings")
                .open(&mut open)
                .default_width(420.0)
                .default_height(440.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button("Import Keymap").clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("Keymap JSON", &["json"])
                                .pick_file()
                            {
                                if let Ok(km) = KeyMap::import_from_file(&path) {
                                    self.keymap = km;
                                    self.keymap.save();
                                }
                            }
                        }
                        if ui.button("Export Keymap").clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .set_file_name("keymap.json")
                                .add_filter("Keymap JSON", &["json"])
                                .save_file()
                            {
                                let _ = self.keymap.export_to_file(&path);
                            }
                        }
                        if ui.button("Reset Default").clicked() {
                            self.keymap.reset();
                            self.learning_offset = None;
                        }
                    });

                    ui.separator();

                    if let Some(offset) = self.learning_offset {
                        let target_note = note_name((self.base_midi() as i32 + offset).clamp(0, 127) as u8);
                        ui.label(
                            RichText::new(format!(
                                "Press any keyboard key to bind to {target_note} (Esc to cancel)..."
                            ))
                            .color(palette.accent)
                            .strong(),
                        );
                    } else {
                        ui.label(
                            RichText::new("Click Rebind on any row (or click a piano key) and press a key.")
                                .small()
                                .color(palette.text_muted),
                        );
                    }

                    ui.add_space(6.0);

                    let mut to_remove: Option<String> = None;
                    let entries: Vec<(String, i32)> = self
                        .keymap
                        .bindings
                        .iter()
                        .map(|(k, &v)| (k.clone(), v))
                        .collect();

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for (key_name, offset) in entries {
                            let midi = (self.base_midi() as i32 + offset).clamp(0, 127) as u8;
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{:<8}", short_key_label(&key_name)))
                                        .monospace()
                                        .strong(),
                                );
                                ui.label("->");
                                ui.label(
                                    RichText::new(format!("{:<5}", note_name(midi)))
                                        .color(palette.accent),
                                );
                                if ui.button("Rebind").clicked() {
                                    self.learning_offset = Some(offset);
                                }
                                if ui.button("Remove").clicked() {
                                    to_remove = Some(key_name);
                                }
                            });
                        }
                    });

                    if let Some(k) = to_remove {
                        self.keymap.bindings.remove(&k);
                        self.keymap.save();
                    }
                });
            self.mapping_mode = open;
        }

        // Practice & Song Library Window
        if self.practice.open {
            let mut open = self.practice.open;
            egui::Window::new("Practice & Song Library")
                .open(&mut open)
                .default_width(380.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Song:");
                        egui::ComboBox::from_id_salt("song_combo")
                            .selected_text(self.practice.current_song().title)
                            .show_ui(ui, |ui| {
                                for (idx, song) in SONGS.iter().enumerate() {
                                    if ui
                                        .selectable_value(
                                            &mut self.practice.selected_song,
                                            idx,
                                            format!("{} ({})", song.title, song.difficulty),
                                        )
                                        .changed()
                                    {
                                        self.practice.reset_song();
                                    }
                                }
                            });
                        if ui.button("Restart").clicked() {
                            self.practice.reset_song();
                        }
                    });

                    ui.separator();

                    ui.horizontal(|ui| {
                        ui.label("Next Note:");
                        ui.label(
                            RichText::new(self.practice.target_label())
                                .size(22.0)
                                .strong()
                                .color(palette.accent),
                        );
                    });

                    let total = self.practice.current_song().notes.len();
                    let progress = if total == 0 {
                        0.0
                    } else {
                        self.practice.step_index as f32 / total as f32
                    };
                    ui.add(egui::ProgressBar::new(progress).show_percentage());

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(format!("Accuracy: {:.0}%", self.practice.accuracy()));
                        ui.separator();
                        ui.label(format!("Streak: {}", self.practice.streak));
                        ui.separator();
                        ui.label(
                            RichText::new(format!("XP: {}", self.practice.xp))
                                .strong()
                                .color(palette.accent),
                        );
                    });
                });
            self.practice.open = open;
        }
    }
}

fn parse_key_name(name: &str) -> Option<Key> {
    Some(match name {
        "A" => Key::A,
        "B" => Key::B,
        "C" => Key::C,
        "D" => Key::D,
        "E" => Key::E,
        "F" => Key::F,
        "G" => Key::G,
        "H" => Key::H,
        "I" => Key::I,
        "J" => Key::J,
        "K" => Key::K,
        "L" => Key::L,
        "M" => Key::M,
        "N" => Key::N,
        "O" => Key::O,
        "P" => Key::P,
        "Q" => Key::Q,
        "R" => Key::R,
        "S" => Key::S,
        "T" => Key::T,
        "U" => Key::U,
        "V" => Key::V,
        "W" => Key::W,
        "X" => Key::X,
        "Y" => Key::Y,
        "Z" => Key::Z,
        "Num0" => Key::Num0,
        "Num1" => Key::Num1,
        "Num2" => Key::Num2,
        "Num3" => Key::Num3,
        "Num4" => Key::Num4,
        "Num5" => Key::Num5,
        "Num6" => Key::Num6,
        "Num7" => Key::Num7,
        "Num8" => Key::Num8,
        "Num9" => Key::Num9,
        "Semicolon" => Key::Semicolon,
        "Quote" => Key::Quote,
        "Comma" => Key::Comma,
        "Period" => Key::Period,
        "Slash" => Key::Slash,
        "OpenBracket" => Key::OpenBracket,
        "CloseBracket" => Key::CloseBracket,
        "Backslash" => Key::Backslash,
        "Minus" => Key::Minus,
        "Equals" => Key::Equals,
        "Space" => Key::Space,
        _ => return None,
    })
}
