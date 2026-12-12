use eframe::egui::{self, Color32};

/// Embedded Lucide SVG. SVG stroke color is substituted at runtime so icons follow the active theme.
pub fn image(name: &'static str, tint: Color32, size: f32) -> egui::Image<'static> {
    let source: &'static [u8] = match name {
        "folder-open" => include_bytes!("../assets/icons/folder-open.svg"),
        "folder" => include_bytes!("../assets/icons/folder.svg"),
        "file-plus" => include_bytes!("../assets/icons/file-plus.svg"),
        "save" => include_bytes!("../assets/icons/save.svg"),
        "sun" => include_bytes!("../assets/icons/sun.svg"),
        "moon" => include_bytes!("../assets/icons/moon.svg"),
        "languages" => include_bytes!("../assets/icons/languages.svg"),
        "refresh-cw" => include_bytes!("../assets/icons/refresh-cw.svg"),
        "chevron-right" => include_bytes!("../assets/icons/chevron-right.svg"),
        "chevron-down" => include_bytes!("../assets/icons/chevron-down.svg"),
        "search" => include_bytes!("../assets/icons/search.svg"),
        "x" => include_bytes!("../assets/icons/x.svg"),
        "panel-left" => include_bytes!("../assets/icons/panel-left.svg"),
        "code-xml" => include_bytes!("../assets/icons/code-xml.svg"),
        "command" => include_bytes!("../assets/icons/command.svg"),
        "arrow-up" => include_bytes!("../assets/icons/arrow-up.svg"),
        "arrow-down" => include_bytes!("../assets/icons/arrow-down.svg"),
        "ellipsis" => include_bytes!("../assets/icons/ellipsis.svg"),
        "git-branch" => include_bytes!("../assets/icons/git-branch.svg"),
        "bug" => include_bytes!("../assets/icons/bug.svg"),
        "blocks" => include_bytes!("../assets/icons/blocks.svg"),
        "settings" => include_bytes!("../assets/icons/settings.svg"),
        "terminal" => include_bytes!("../assets/icons/terminal.svg"),
        _ => include_bytes!("../assets/icons/code-xml.svg"),
    };
    let color = format!("#{:02x}{:02x}{:02x}", tint.r(), tint.g(), tint.b());
    let svg = String::from_utf8_lossy(source).replace("currentColor", &color);
    let uri = format!("bytes://terracode/icons/{name}-{color}.svg");
    egui::Image::from_bytes(uri, svg.into_bytes()).fit_to_exact_size(egui::vec2(size, size))
}

pub fn button(ui: &mut egui::Ui, name: &'static str, label: &str, tint: Color32, size: f32) -> egui::Response {
    ui.add(egui::Button::image(image(name, tint, size)))
        .on_hover_text(label)
}
