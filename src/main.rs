mod app;
mod editor;
mod explorer;
mod i18n;
mod search;
mod theme;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([900.0, 600.0])
            .with_title(i18n::text(i18n::Language::English, i18n::Text::AppTitle)),
        ..Default::default()
    };

    eframe::run_native(
        i18n::text(i18n::Language::English, i18n::Text::AppTitle),
        options,
        Box::new(|creation_context| Ok(Box::new(app::TerracodeApp::new(creation_context)))),
    )
}
