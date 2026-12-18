mod app;
mod audio;
mod brand;
mod keyboard_view;
mod keymap;
mod piano;
mod practice;
mod project;
mod recorder;
mod theme;
mod theory;

use app::MusicValleyApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 620.0])
            .with_min_inner_size([760.0, 460.0])
            .with_icon(brand::create_app_icon())
            .with_title("Music Valley — Piano Studio"),
        ..Default::default()
    };

    eframe::run_native(
        "Music Valley",
        options,
        Box::new(|cc| Ok(Box::new(MusicValleyApp::new(cc)))),
    )
}
