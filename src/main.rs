#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod editor;
mod explorer;
mod i18n;
mod icons;
mod search;
mod theme;

fn main() -> eframe::Result<()> {
    let icon = image::load_from_memory(include_bytes!("../assets/branding/window-icon.png"))
        .map(|image| image.to_rgba8());
    let viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size([1280.0, 820.0])
        .with_min_inner_size([900.0, 600.0])
        .with_title(i18n::tr(i18n::Language::English, i18n::Text::AppTitle));
    let viewport = if let Ok(icon) = icon {
        viewport.with_icon(eframe::egui::IconData {
            rgba: icon.as_raw().clone(),
            width: icon.width(),
            height: icon.height(),
        })
    } else {
        viewport
    };
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        &i18n::tr(i18n::Language::English, i18n::Text::AppTitle),
        options,
        Box::new(|creation_context| Ok(Box::new(app::TerracodeApp::new(creation_context)))),
    )
}
