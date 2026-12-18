use crate::keymap::{is_black_key, note_name, short_key_label, KeyMap};
use crate::theme::ThemePalette;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use std::collections::HashSet;

const ROWS: &[&[(&str, &str, f32)]] = &[
    &[
        ("Q", "Q", 1.0),
        ("W", "W", 1.0),
        ("E", "E", 1.0),
        ("R", "R", 1.0),
        ("T", "T", 1.0),
        ("Y", "Y", 1.0),
        ("U", "U", 1.0),
        ("I", "I", 1.0),
        ("O", "O", 1.0),
        ("P", "P", 1.0),
        ("OpenBracket", "[", 1.0),
        ("CloseBracket", "]", 1.0),
    ],
    &[
        ("A", "A", 1.0),
        ("S", "S", 1.0),
        ("D", "D", 1.0),
        ("F", "F", 1.0),
        ("G", "G", 1.0),
        ("H", "H", 1.0),
        ("J", "J", 1.0),
        ("K", "K", 1.0),
        ("L", "L", 1.0),
        ("Semicolon", ";", 1.0),
        ("Quote", "'", 1.0),
    ],
    &[
        ("Z", "Z", 1.0),
        ("X", "X", 1.0),
        ("C", "C", 1.0),
        ("V", "V", 1.0),
        ("B", "B", 1.0),
        ("N", "N", 1.0),
        ("M", "M", 1.0),
        ("Comma", ",", 1.0),
        ("Period", ".", 1.0),
        ("Slash", "/", 1.0),
    ],
];

pub struct KeyboardViewAction {
    pub pressed_notes: Vec<u8>,
    pub released_notes: Vec<u8>,
}

pub fn draw_keyboard_view(
    ui: &mut Ui,
    palette: &ThemePalette,
    base_midi: u8,
    active_notes: &HashSet<u8>,
    mouse_notes: &mut HashSet<u8>,
    keymap: &KeyMap,
    target_height: f32,
) -> KeyboardViewAction {
    let mut action = KeyboardViewAction {
        pressed_notes: Vec::new(),
        released_notes: Vec::new(),
    };

    let available = ui.available_size();
    let height = target_height.clamp(90.0, 300.0);
    let width = available.x.max(520.0);

    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click_and_drag());
    let painter = ui.painter_at(rect);

    let key_gap = 6.0;
    let row_h = (rect.height() - key_gap * 2.0) / 3.0;
    let max_cols = 12.0_f32;
    let key_w = ((rect.width() - key_gap * (max_cols - 1.0)) / max_cols).min(68.0);

    let pointer_pos = response.hover_pos();
    let pointer_down = ui.input(|i| i.pointer.primary_down());
    let mut hovered_midi: Option<u8> = None;

    let mut key_rects: Vec<(Rect, &str, &str, Option<u8>)> = Vec::new();

    for (r_idx, row) in ROWS.iter().enumerate() {
        let row_count = row.len() as f32;
        let row_total_w = row_count * key_w + (row_count - 1.0) * key_gap;
        let start_x = rect.center().x - row_total_w * 0.5;
        let y = rect.top() + r_idx as f32 * (row_h + key_gap);

        for (c_idx, &(key_name, label, _)) in row.iter().enumerate() {
            let x = start_x + c_idx as f32 * (key_w + key_gap);
            let krect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(key_w, row_h));
            let mapped_midi = keymap
                .bindings
                .get(key_name)
                .map(|&offset| (base_midi as i32 + offset).clamp(0, 127) as u8);

            if let Some(pos) = pointer_pos {
                if krect.contains(pos) {
                    hovered_midi = mapped_midi;
                }
            }
            key_rects.push((krect, key_name, label, mapped_midi));
        }
    }

    // Handle mouse click/drag on mapped keys
    let mut new_mouse_notes = HashSet::new();
    if pointer_down {
        if let Some(m) = hovered_midi {
            new_mouse_notes.insert(m);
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

    // Draw keys
    for (krect, key_name, label, mapped_midi) in key_rects {
        let is_active = mapped_midi.map(|m| active_notes.contains(&m)).unwrap_or(false);
        let is_hovered = pointer_pos.map(|p| krect.contains(p)).unwrap_or(false);

        let (fill, text_color, stroke_color) = match mapped_midi {
            Some(midi) => {
                let black = is_black_key(midi);
                if is_active {
                    (
                        palette.accent,
                        Color32::from_rgb(12, 16, 24),
                        palette.accent,
                    )
                } else if black {
                    (
                        if is_hovered {
                            palette.black_key_hover
                        } else {
                            palette.black_key
                        },
                        palette.black_key_label,
                        palette.black_key_stroke,
                    )
                } else {
                    (
                        if is_hovered {
                            palette.white_key_hover
                        } else {
                            palette.white_key
                        },
                        palette.key_label,
                        palette.white_key_stroke,
                    )
                }
            }
            None => (
                palette.bg_secondary,
                palette.text_muted,
                palette.panel_stroke,
            ),
        };

        painter.rect_filled(krect, CornerRadius::same(8), fill);
        painter.rect_stroke(
            krect,
            CornerRadius::same(8),
            Stroke::new(1.0_f32, stroke_color),
            egui::StrokeKind::Inside,
        );

        let display = short_key_label(key_name);
        let top_text = if display.is_empty() { label.to_string() } else { display };
        painter.text(
            Pos2::new(krect.center().x, krect.center().y - 8.0),
            Align2::CENTER_CENTER,
            top_text,
            FontId::monospace(14.0),
            text_color,
        );

        if let Some(midi) = mapped_midi {
            painter.text(
                Pos2::new(krect.center().x, krect.center().y + 12.0),
                Align2::CENTER_CENTER,
                note_name(midi),
                FontId::proportional(10.5),
                text_color,
            );
        }
    }

    action
}
