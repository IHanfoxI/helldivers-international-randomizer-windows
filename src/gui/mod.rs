mod app;
mod config;
mod i18n;
mod sound;
mod theme;
mod view;

use eframe::egui;

pub fn run() -> eframe::Result {
    let icon = image::load_from_memory(include_bytes!("../../assets/ui/icon.png"))
        .expect("icono")
        .into_rgba8();
    let viewport = egui::ViewportBuilder::default()
        .with_title("Helldivers International Randomizer")
        .with_app_id("hdi-randomizer")
        .with_inner_size([1200.0, 780.0])
        .with_min_inner_size([1000.0, 680.0])
        .with_icon(egui::IconData {
            width: icon.width(),
            height: icon.height(),
            rgba: icon.into_raw(),
        });
    let options = eframe::NativeOptions { viewport, centered: true, ..Default::default() };
    eframe::run_native(
        "Helldivers International Randomizer",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(&cc.egui_ctx)))),
    )
}
