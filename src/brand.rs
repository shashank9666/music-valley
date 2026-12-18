use crate::theme::ThemePalette;
use egui::{Color32, CornerRadius, Pos2, Stroke, Ui, Vec2};

/// Generates a sleek 64x64 RGBA window/taskbar icon for Music Valley:
/// a dark studio badge with a glowing cyan/indigo musical note & soundwave.
pub fn create_app_icon() -> egui::IconData {
    let size = 64_usize;
    let mut rgba = vec![0_u8; size * size * 4];

    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let fx = x as f32 / size as f32;
            let fy = y as f32 / size as f32;

            // Smooth rounded-square mask
            let dx = (fx - 0.5).abs() - 0.34;
            let dy = (fy - 0.5).abs() - 0.34;
            let dist = dx.max(0.0).hypot(dy.max(0.0));
            if dist > 0.14 {
                continue;
            }

            // Deep slate-indigo gradient
            let mut r = (14.0 + fy * 16.0) as u8;
            let mut g = (18.0 + fx * 22.0) as u8;
            let mut b = (32.0 + (1.0 - fy) * 34.0) as u8;

            // Musical note head (tilted ellipse at bottom-left-center)
            let nx = (fx - 0.38) * 1.1;
            let ny = (fy - 0.66) * 1.4;
            let in_head = (nx * nx + ny * ny) < 0.016;

            // Note stem (vertical bar)
            let in_stem = fx > 0.45 && fx < 0.52 && fy > 0.24 && fy < 0.66;

            // Note flag (curved top-right)
            let flag_y = 0.24 + (fx - 0.48) * 0.45;
            let in_flag = fx >= 0.48 && fx < 0.68 && (fy - flag_y).abs() < 0.045;

            if in_head || in_stem || in_flag {
                r = 99;
                g = 195;
                b = 255;
            }

            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = 255;
        }
    }

    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

/// Draws a clean, minimal musical-note emblem for Music Valley in the top bar.
pub fn draw_logo(ui: &mut Ui, palette: &ThemePalette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(26.0, 26.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);

    painter.rect_filled(rect, CornerRadius::same(7), palette.bg_secondary);
    painter.rect_stroke(
        rect,
        CornerRadius::same(7),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(palette.accent.r(), palette.accent.g(), palette.accent.b(), 140)),
        egui::StrokeKind::Inside,
    );

    // Minimalist eighth note
    let cx = rect.center().x;
    let cy = rect.center().y;
    let head_center = Pos2::new(cx - 2.5, cy + 4.5);
    painter.circle_filled(head_center, 3.6, palette.accent);

    let stem_bottom = Pos2::new(cx + 0.5, cy + 4.5);
    let stem_top = Pos2::new(cx + 0.5, cy - 6.5);
    painter.line_segment([stem_bottom, stem_top], Stroke::new(2.0_f32, palette.accent));

    let flag_end = Pos2::new(cx + 6.0, cy - 3.5);
    painter.line_segment([stem_top, flag_end], Stroke::new(2.2_f32, palette.accent));
}
