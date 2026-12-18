use egui::{Color32, CornerRadius, Stroke, Visuals};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeKind {
    Dark,
    Light,
    LiquidGlass,
    Sunset,
    Forest,
    HighContrast,
    OledBlack,
}

impl ThemeKind {
    pub fn label(self) -> &'static str {
        match self {
            ThemeKind::Dark => "Midnight",
            ThemeKind::Light => "Paper",
            ThemeKind::LiquidGlass => "Liquid Glass",
            ThemeKind::Sunset => "Sunset",
            ThemeKind::Forest => "Forest",
            ThemeKind::HighContrast => "High Contrast",
            ThemeKind::OledBlack => "OLED Black",
        }
    }

    pub fn all() -> [ThemeKind; 7] {
        [
            ThemeKind::Dark,
            ThemeKind::Light,
            ThemeKind::LiquidGlass,
            ThemeKind::Sunset,
            ThemeKind::Forest,
            ThemeKind::HighContrast,
            ThemeKind::OledBlack,
        ]
    }
}

#[derive(Clone, Copy)]
pub struct ThemePalette {
    pub bg_primary: Color32,
    pub bg_secondary: Color32,
    pub panel_fill: Color32,
    pub panel_stroke: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_glow: Color32,
    pub white_key: Color32,
    pub white_key_hover: Color32,
    pub white_key_active: Color32,
    pub white_key_stroke: Color32,
    pub black_key: Color32,
    pub black_key_hover: Color32,
    pub black_key_active: Color32,
    pub black_key_stroke: Color32,
    pub key_label: Color32,
    pub black_key_label: Color32,
    pub is_glass: bool,
}

impl ThemePalette {
    pub fn from_kind(kind: ThemeKind) -> Self {
        match kind {
            ThemeKind::Dark => Self {
                bg_primary: Color32::from_rgb(15, 17, 23),
                bg_secondary: Color32::from_rgb(22, 26, 35),
                panel_fill: Color32::from_rgb(24, 28, 38),
                panel_stroke: Color32::from_rgb(48, 55, 74),
                text_primary: Color32::from_rgb(236, 240, 248),
                text_muted: Color32::from_rgb(148, 158, 180),
                accent: Color32::from_rgb(99, 179, 237),
                accent_glow: Color32::from_rgba_unmultiplied(99, 179, 237, 80),
                white_key: Color32::from_rgb(242, 244, 248),
                white_key_hover: Color32::from_rgb(222, 233, 248),
                white_key_active: Color32::from_rgb(99, 179, 237),
                white_key_stroke: Color32::from_rgb(35, 40, 52),
                black_key: Color32::from_rgb(24, 27, 34),
                black_key_hover: Color32::from_rgb(46, 54, 70),
                black_key_active: Color32::from_rgb(66, 153, 225),
                black_key_stroke: Color32::from_rgb(12, 14, 18),
                key_label: Color32::from_rgb(70, 80, 100),
                black_key_label: Color32::from_rgb(190, 200, 220),
                is_glass: false,
            },
            ThemeKind::Light => Self {
                bg_primary: Color32::from_rgb(244, 246, 250),
                bg_secondary: Color32::from_rgb(234, 238, 246),
                panel_fill: Color32::from_rgb(255, 255, 255),
                panel_stroke: Color32::from_rgb(212, 219, 232),
                text_primary: Color32::from_rgb(24, 30, 42),
                text_muted: Color32::from_rgb(100, 112, 134),
                accent: Color32::from_rgb(37, 99, 235),
                accent_glow: Color32::from_rgba_unmultiplied(37, 99, 235, 60),
                white_key: Color32::from_rgb(255, 255, 255),
                white_key_hover: Color32::from_rgb(235, 242, 255),
                white_key_active: Color32::from_rgb(96, 165, 250),
                white_key_stroke: Color32::from_rgb(196, 204, 218),
                black_key: Color32::from_rgb(32, 37, 48),
                black_key_hover: Color32::from_rgb(56, 65, 84),
                black_key_active: Color32::from_rgb(37, 99, 235),
                black_key_stroke: Color32::from_rgb(18, 22, 30),
                key_label: Color32::from_rgb(100, 112, 134),
                black_key_label: Color32::from_rgb(210, 220, 235),
                is_glass: false,
            },
            ThemeKind::LiquidGlass => Self {
                bg_primary: Color32::from_rgb(16, 22, 38),
                bg_secondary: Color32::from_rgba_unmultiplied(255, 255, 255, 22),
                panel_fill: Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                panel_stroke: Color32::from_rgba_unmultiplied(255, 255, 255, 72),
                text_primary: Color32::from_rgb(245, 248, 255),
                text_muted: Color32::from_rgb(186, 202, 230),
                accent: Color32::from_rgb(110, 231, 255),
                accent_glow: Color32::from_rgba_unmultiplied(110, 231, 255, 110),
                white_key: Color32::from_rgba_unmultiplied(245, 250, 255, 220),
                white_key_hover: Color32::from_rgba_unmultiplied(200, 240, 255, 240),
                white_key_active: Color32::from_rgba_unmultiplied(110, 231, 255, 245),
                white_key_stroke: Color32::from_rgba_unmultiplied(255, 255, 255, 120),
                black_key: Color32::from_rgba_unmultiplied(18, 24, 42, 235),
                black_key_hover: Color32::from_rgba_unmultiplied(45, 65, 105, 245),
                black_key_active: Color32::from_rgba_unmultiplied(56, 189, 248, 250),
                black_key_stroke: Color32::from_rgba_unmultiplied(148, 210, 255, 95),
                key_label: Color32::from_rgb(42, 56, 82),
                black_key_label: Color32::from_rgb(205, 228, 255),
                is_glass: true,
            },
            ThemeKind::Sunset => Self {
                bg_primary: Color32::from_rgb(26, 14, 28),
                bg_secondary: Color32::from_rgb(40, 22, 42),
                panel_fill: Color32::from_rgb(34, 18, 36),
                panel_stroke: Color32::from_rgb(82, 44, 78),
                text_primary: Color32::from_rgb(255, 240, 236),
                text_muted: Color32::from_rgb(196, 152, 170),
                accent: Color32::from_rgb(255, 138, 101),
                accent_glow: Color32::from_rgba_unmultiplied(255, 138, 101, 90),
                white_key: Color32::from_rgb(255, 245, 240),
                white_key_hover: Color32::from_rgb(255, 224, 208),
                white_key_active: Color32::from_rgb(255, 138, 101),
                white_key_stroke: Color32::from_rgb(64, 34, 58),
                black_key: Color32::from_rgb(34, 18, 34),
                black_key_hover: Color32::from_rgb(68, 36, 68),
                black_key_active: Color32::from_rgb(255, 183, 77),
                black_key_stroke: Color32::from_rgb(18, 10, 18),
                key_label: Color32::from_rgb(90, 52, 74),
                black_key_label: Color32::from_rgb(255, 210, 190),
                is_glass: false,
            },
            ThemeKind::Forest => Self {
                bg_primary: Color32::from_rgb(12, 22, 18),
                bg_secondary: Color32::from_rgb(20, 34, 28),
                panel_fill: Color32::from_rgb(17, 30, 24),
                panel_stroke: Color32::from_rgb(42, 74, 58),
                text_primary: Color32::from_rgb(236, 248, 240),
                text_muted: Color32::from_rgb(142, 180, 158),
                accent: Color32::from_rgb(84, 214, 154),
                accent_glow: Color32::from_rgba_unmultiplied(84, 214, 154, 85),
                white_key: Color32::from_rgb(242, 250, 245),
                white_key_hover: Color32::from_rgb(212, 244, 226),
                white_key_active: Color32::from_rgb(84, 214, 154),
                white_key_stroke: Color32::from_rgb(32, 56, 44),
                black_key: Color32::from_rgb(18, 30, 24),
                black_key_hover: Color32::from_rgb(36, 60, 48),
                black_key_active: Color32::from_rgb(255, 199, 102),
                black_key_stroke: Color32::from_rgb(10, 18, 14),
                key_label: Color32::from_rgb(56, 86, 68),
                black_key_label: Color32::from_rgb(190, 230, 206),
                is_glass: false,
            },
            ThemeKind::HighContrast => Self {
                bg_primary: Color32::BLACK,
                bg_secondary: Color32::from_rgb(20, 20, 20),
                panel_fill: Color32::BLACK,
                panel_stroke: Color32::WHITE,
                text_primary: Color32::WHITE,
                text_muted: Color32::from_rgb(210, 210, 210),
                accent: Color32::from_rgb(255, 230, 0),
                accent_glow: Color32::from_rgba_unmultiplied(255, 230, 0, 120),
                white_key: Color32::WHITE,
                white_key_hover: Color32::from_rgb(220, 220, 220),
                white_key_active: Color32::from_rgb(255, 230, 0),
                white_key_stroke: Color32::BLACK,
                black_key: Color32::BLACK,
                black_key_hover: Color32::from_rgb(50, 50, 50),
                black_key_active: Color32::from_rgb(0, 220, 255),
                black_key_stroke: Color32::WHITE,
                key_label: Color32::BLACK,
                black_key_label: Color32::WHITE,
                is_glass: false,
            },
            ThemeKind::OledBlack => Self {
                bg_primary: Color32::BLACK,
                bg_secondary: Color32::from_rgb(12, 14, 18),
                panel_fill: Color32::from_rgb(8, 10, 14),
                panel_stroke: Color32::from_rgb(36, 42, 54),
                text_primary: Color32::from_rgb(240, 244, 252),
                text_muted: Color32::from_rgb(130, 140, 160),
                accent: Color32::from_rgb(98, 199, 255),
                accent_glow: Color32::from_rgba_unmultiplied(98, 199, 255, 85),
                white_key: Color32::from_rgb(238, 242, 248),
                white_key_hover: Color32::from_rgb(210, 226, 248),
                white_key_active: Color32::from_rgb(98, 199, 255),
                white_key_stroke: Color32::from_rgb(24, 28, 36),
                black_key: Color32::from_rgb(14, 16, 22),
                black_key_hover: Color32::from_rgb(38, 44, 58),
                black_key_active: Color32::from_rgb(184, 145, 255),
                black_key_stroke: Color32::BLACK,
                key_label: Color32::from_rgb(60, 70, 90),
                black_key_label: Color32::from_rgb(185, 198, 220),
                is_glass: false,
            },
        }
    }

    pub fn apply_to_ctx(&self, ctx: &egui::Context, kind: ThemeKind) {
        let mut visuals = match kind {
            ThemeKind::Light => Visuals::light(),
            ThemeKind::Dark
            | ThemeKind::LiquidGlass
            | ThemeKind::Sunset
            | ThemeKind::Forest
            | ThemeKind::HighContrast
            | ThemeKind::OledBlack => Visuals::dark(),
        };

        visuals.panel_fill = self.bg_primary;
        visuals.window_fill = self.panel_fill;
        visuals.window_stroke = Stroke::new(1.0, self.panel_stroke);
        visuals.window_corner_radius = CornerRadius::same(14);
        visuals.widgets.noninteractive.bg_fill = self.panel_fill;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.inactive.bg_fill = self.bg_secondary;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.hovered.bg_fill = self.accent_glow;
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.2, self.text_primary);
        visuals.widgets.active.bg_fill = self.accent;
        visuals.widgets.active.fg_stroke = Stroke::new(1.5, self.text_primary);
        let selected_text = match kind {
            ThemeKind::Light => Color32::WHITE,
            ThemeKind::Dark
            | ThemeKind::LiquidGlass
            | ThemeKind::Sunset
            | ThemeKind::Forest
            | ThemeKind::HighContrast
            | ThemeKind::OledBlack => Color32::from_rgb(12, 16, 24),
        };
        visuals.selection.bg_fill = self.accent;
        visuals.selection.stroke = Stroke::new(1.0_f32, selected_text);

        ctx.set_visuals(visuals);
    }
}
