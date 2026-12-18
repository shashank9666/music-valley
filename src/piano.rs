use crate::keymap::{is_black_key, note_name, KeyMap};
use crate::theme::ThemePalette;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use std::collections::HashSet;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PianoPreset {
    Beginner,
    Intermediate,
    Professional,
}

impl PianoPreset {
    pub fn label(self) -> &'static str {
        match self {
            PianoPreset::Beginner => "Beginner (25)",
            PianoPreset::Intermediate => "Intermediate (61)",
            PianoPreset::Professional => "Professional (88)",
        }
    }

    pub fn all() -> [PianoPreset; 3] {
        [
            PianoPreset::Beginner,
            PianoPreset::Intermediate,
            PianoPreset::Professional,
        ]
    }

    pub fn key_count(self) -> u8 {
        match self {
            PianoPreset::Beginner => 25,
            PianoPreset::Intermediate => 61,
            PianoPreset::Professional => 88,
        }
    }

    pub fn start_midi(self, base_octave: i32) -> u8 {
        match self {
            PianoPreset::Beginner => ((base_octave + 1) * 12).clamp(24, 84) as u8,
            PianoPreset::Intermediate => 36, // C2
            PianoPreset::Professional => 21, // A0 (full 88-key concert grand)
        }
    }
}

pub struct PianoAction {
    pub pressed_notes: Vec<u8>,
    pub released_notes: Vec<u8>,
    pub clicked_offset_for_mapping: Option<i32>,
}

#[allow(clippy::too_many_arguments)]
pub fn draw_piano(
    ui: &mut Ui,
    palette: &ThemePalette,
    start_midi: u8,
    num_keys: u8,
    keymap_base_midi: u8,
    active_notes: &HashSet<u8>,
    mouse_notes: &mut HashSet<u8>,
    keymap: &KeyMap,
    mapping_mode: bool,
    learning_offset: Option<i32>,
    target_height: f32,
) -> PianoAction {
    let mut action = PianoAction {
        pressed_notes: Vec::new(),
        released_notes: Vec::new(),
        clicked_offset_for_mapping: None,
    };

    let available = ui.available_size();
    let piano_height = target_height.clamp(80.0, 360.0);

    // Count white keys
    let white_count = (0..num_keys)
        .filter(|&i| !is_black_key(start_midi + i))
        .count() as f32;

    let min_white_w = 28.0_f32;
    let piano_width = available.x.max(white_count * min_white_w);

    egui::ScrollArea::horizontal()
        .id_salt("piano_scroll")
        .show(ui, |ui| {
            let (rect, response) = ui
                .allocate_exact_size(Vec2::new(piano_width, piano_height), Sense::click_and_drag());

            let painter = ui.painter_at(rect);

            let white_w = rect.width() / white_count;
            let white_h = rect.height();
            let black_w = white_w * 0.60;
            let black_h = white_h * 0.62;

            // Build key rects
            let mut white_rects: Vec<(u8, i32, Rect)> = Vec::new();
            let mut black_rects: Vec<(u8, i32, Rect)> = Vec::new();

            let mut white_idx = 0.0_f32;
            for i in 0..num_keys {
                let midi = start_midi + i;
                let offset = midi as i32 - keymap_base_midi as i32;
                if is_black_key(midi) {
                    let x = rect.left() + white_idx * white_w - black_w * 0.5;
                    let krect =
                        Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(black_w, black_h));
                    black_rects.push((midi, offset, krect));
                } else {
                    let x = rect.left() + white_idx * white_w;
                    let krect =
                        Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(white_w, white_h));
                    white_rects.push((midi, offset, krect));
                    white_idx += 1.0;
                }
            }

    // Pointer interaction
    let pointer_pos = response.hover_pos();
    let pointer_down = ui.input(|i| i.pointer.primary_down());
    let pointer_clicked = response.clicked();

    let hovered_note: Option<(u8, i32)> = pointer_pos.and_then(|pos| {
        // Check black keys first (they sit on top)
        for &(midi, offset, krect) in &black_rects {
            if krect.contains(pos) {
                return Some((midi, offset));
            }
        }
        for &(midi, offset, krect) in &white_rects {
            if krect.contains(pos) {
                return Some((midi, offset));
            }
        }
        None
    });

    if mapping_mode {
        if pointer_clicked {
            if let Some((_, offset)) = hovered_note {
                action.clicked_offset_for_mapping = Some(offset);
            }
        }
    } else {
        let mut new_mouse_notes = HashSet::new();
        if pointer_down {
            if let Some((midi, _)) = hovered_note {
                new_mouse_notes.insert(midi);
            }
        }
        for &m in &new_mouse_notes {
            if !mouse_notes.contains(&m) {
                action.pressed_notes.push(m);
            }
        }
        for &m in mouse_notes.iter() {
            if !new_mouse_notes.contains(&m) {
                action.released_notes.push(m);
            }
        }
        *mouse_notes = new_mouse_notes;
    }

    // Draw white keys
    for &(midi, offset, krect) in &white_rects {
        let is_active = active_notes.contains(&midi);
        let is_hovered = hovered_note.map(|(m, _)| m == midi).unwrap_or(false);
        let is_learning = learning_offset == Some(offset);

        let fill = if is_learning {
            palette.accent
        } else if is_active {
            palette.white_key_active
        } else if is_hovered {
            palette.white_key_hover
        } else {
            palette.white_key
        };

        let inner = krect.shrink2(Vec2::new(1.5, 0.0));
        painter.rect_filled(inner, CornerRadius::same(6), fill);
        painter.rect_stroke(
            inner,
            CornerRadius::same(6),
            Stroke::new(
                if is_learning { 2.0 } else { 1.0 },
                if is_learning {
                    palette.accent
                } else {
                    palette.white_key_stroke
                },
            ),
            egui::StrokeKind::Inside,
        );

        // Note label at bottom
        let n_label = note_name(midi);
        painter.text(
            Pos2::new(inner.center().x, inner.bottom() - 16.0),
            Align2::CENTER_CENTER,
            n_label,
            FontId::proportional(11.0),
            palette.key_label,
        );

        // Mapped keyboard key badge
        if let Some(k_label) = keymap.key_for_offset(offset) {
            let badge_rect = Rect::from_center_size(
                Pos2::new(inner.center().x, inner.bottom() - 38.0),
                Vec2::new(22.0, 18.0),
            );
            painter.rect_filled(
                badge_rect,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(0, 0, 0, 28),
            );
            painter.text(
                badge_rect.center(),
                Align2::CENTER_CENTER,
                k_label,
                FontId::monospace(11.0),
                palette.key_label,
            );
        }
    }

    // Draw black keys
    for &(midi, offset, krect) in &black_rects {
        let is_active = active_notes.contains(&midi);
        let is_hovered = hovered_note.map(|(m, _)| m == midi).unwrap_or(false);
        let is_learning = learning_offset == Some(offset);

        let fill = if is_learning {
            palette.accent
        } else if is_active {
            palette.black_key_active
        } else if is_hovered {
            palette.black_key_hover
        } else {
            palette.black_key
        };

        painter.rect_filled(krect, CornerRadius::same(5), fill);
        painter.rect_stroke(
            krect,
            CornerRadius::same(5),
            Stroke::new(
                if is_learning { 2.0 } else { 1.0 },
                if is_learning {
                    palette.accent
                } else {
                    palette.black_key_stroke
                },
            ),
            egui::StrokeKind::Inside,
        );

        if let Some(k_label) = keymap.key_for_offset(offset) {
            painter.text(
                Pos2::new(krect.center().x, krect.bottom() - 16.0),
                Align2::CENTER_CENTER,
                k_label,
                FontId::monospace(10.5),
                palette.black_key_label,
            );
        }
    }
        });

    action
}
