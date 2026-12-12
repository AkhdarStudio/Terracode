mod app;
mod editor;
mod explorer;
mod theme;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([900.0, 600.0])
            .with_title("Terracode"),
        ..Default::default()
    };

    eframe::run_native(
        "Terracode",
        options,
        Box::new(|creation_context| Ok(Box::new(app::TerracodeApp::new(creation_context)))),
    )
}
