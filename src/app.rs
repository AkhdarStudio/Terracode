use std::path::PathBuf;

use eframe::egui::{self, Align, RichText, Stroke};

use crate::editor::Editor;
use crate::explorer::Explorer;
use crate::i18n::{self, Language, Text};
use crate::search::QuickFileSwitcher;
use crate::theme::{ThemeMode, ThemeSystem};

const DARK_HEADER_LOGO: &[u8] =
    include_bytes!("../assets/branding/brackets-logo-dark-transparent.svg");
const LIGHT_HEADER_LOGO: &[u8] = include_bytes!("../assets/branding/brackets-logo-light-cream.svg");
const WELCOME_LOGO: &[u8] = include_bytes!("../assets/branding/brackets-logo-light-cream.svg");

pub struct TerracodeApp {
    theme: ThemeSystem,
    explorer: Explorer,
    editor: Editor,
    quick_switcher: QuickFileSwitcher,
    language: Language,
    status_message: Option<String>,
}

impl TerracodeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        i18n::install_fonts(&cc.egui_ctx);
        let theme = ThemeSystem::new();
        theme.apply(&cc.egui_ctx);
        Self {
            theme,
            explorer: Explorer::new(),
            editor: Editor::new(),
            quick_switcher: QuickFileSwitcher::default(),
            language: Language::English,
            status_message: None,
        }
    }

    fn choose_workspace(&mut self) {
        if let Some(path) = self.explorer.choose_workspace() {
            self.status_message = Some(i18n::format(
                self.language,
                Text::WorkspacePath,
                &[("path", &path.display().to_string())],
            ));
        }
    }

    fn open_file(&mut self, path: PathBuf) {
        match self.editor.open_file(&path, self.language) {
            Ok(()) => self.status_message = None,
            Err(error) => self.status_message = Some(error),
        }
    }

    fn save_active(&mut self) {
        match self.editor.save_active(self.language) {
            Ok(true) => self.status_message = Some(i18n::tr(self.language, Text::FileSaved).to_owned()),
            Ok(false) => {}
            Err(error) => self.status_message = Some(error),
        }
    }

    fn show_header(&mut self, ctx: &egui::Context) {
        let palette = self.theme.palette();
        let mut should_open_workspace = false;
        let mut should_create_file = false;
        let mut toggle_theme = false;
        let mut toggle_language = false;

        egui::TopBottomPanel::top("terracode-header")
            .exact_height(34.0)
            .frame(egui::Frame::new().fill(palette.top_bar).stroke(Stroke::new(1.0_f32, palette.border)).inner_margin(egui::Margin::symmetric(8, 2)))
            .show(ctx, |ui| {
                ui.spacing_mut().button_padding = egui::vec2(6.0, 3.0);
                ui.with_layout(self.language.layout(Align::Center), |ui| {
                    let (uri, bytes) = if self.theme.mode.is_dark() {
                        ("bytes://terracode/header-dark.svg", DARK_HEADER_LOGO)
                    } else {
                        ("bytes://terracode/header-light.svg", LIGHT_HEADER_LOGO)
                    };
                    ui.add(egui::Image::from_bytes(uri, bytes).fit_to_exact_size(egui::vec2(26.0, 26.0)));
                    ui.add_space(8.0);
                    ui.label(RichText::new(i18n::tr(self.language, Text::AppTitle)).size(15.0).strong().color(palette.text));
                    ui.separator();
                    if crate::icons::button(ui, "folder-open", &i18n::tr(self.language, Text::OpenFolder), palette.muted, 17.0).clicked() {
                        should_open_workspace = true;
                    }
                    if crate::icons::button(ui, "file-plus", &i18n::tr(self.language, Text::NewFile), palette.muted, 17.0).clicked() {
                        should_create_file = true;
                    }
                    if crate::icons::button(ui, "save", &i18n::tr(self.language, Text::SaveShortcut), palette.muted, 17.0).clicked() {
                        self.save_active();
                    }
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if crate::icons::button(ui, "languages", &i18n::tr(self.language, Text::SwitchLanguage), palette.muted, 17.0).clicked() {
                            toggle_language = true;
                        }
                        let theme_icon = if self.theme.mode == ThemeMode::WarmDark { "sun" } else { "moon" };
                        let theme_label = if self.theme.mode == ThemeMode::WarmDark { i18n::tr(self.language, Text::ThemeLight) } else { i18n::tr(self.language, Text::ThemeDark) };
                        if crate::icons::button(ui, theme_icon, &theme_label, palette.muted, 17.0).clicked() {
                            toggle_theme = true;
                        }
                        if crate::icons::button(ui, "search", &i18n::tr(self.language, Text::QuickOpen), palette.muted, 17.0).clicked() {
                            self.quick_switcher.open(self.explorer.root_path().map(PathBuf::from));
                        }
                    });
                });
            });

        if should_open_workspace { self.choose_workspace(); }
        if should_create_file { self.editor.new_document(); self.status_message = None; }
        if toggle_theme { self.theme.mode.toggle(); self.theme.apply(ctx); }
        if toggle_language {
            self.language.toggle();
            self.status_message = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(i18n::tr(self.language, Text::AppTitle)));
        }
    }

    fn show_activity_rail(&mut self, ctx: &egui::Context) {
        let palette = self.theme.palette();
        let mut open_workspace = false;
        let mut quick_open = false;
        egui::SidePanel::left("terracode-activity-rail")
            .exact_width(44.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(palette.top_bar).stroke(Stroke::new(1.0_f32, palette.border)).inner_margin(egui::Margin::symmetric(5, 8)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    if crate::icons::button(ui, "folder-open", &i18n::tr(self.language, Text::Explorer), palette.accent, 19.0).clicked() { open_workspace = true; }
                    ui.add_space(6.0);
                    if crate::icons::button(ui, "search", &i18n::tr(self.language, Text::QuickOpen), palette.muted, 19.0).clicked() { quick_open = true; }
                    if crate::icons::button(ui, "command", &i18n::tr(self.language, Text::NewFileShortcut), palette.muted, 19.0).clicked() { self.editor.new_document(); }
                });
            });
        if open_workspace { self.choose_workspace(); }
        if quick_open { self.quick_switcher.open(self.explorer.root_path().map(PathBuf::from)); }
    }

    fn show_explorer(&mut self, ctx: &egui::Context) {
        let palette = self.theme.palette();
        let mut should_open_workspace = false;
        let mut selected_file = None;

        egui::SidePanel::left("terracode-explorer")
            .resizable(true)
            .default_width(238.0)
            .min_width(176.0)
            .frame(
                egui::Frame::new()
                    .fill(palette.panel)
                    .stroke(Stroke::new(1.0_f32, palette.border))
                    .inner_margin(egui::Margin::symmetric(9, 8)),
            )
            .show(ctx, |ui| {
                ui.with_layout(self.language.layout(Align::Center), |ui| {
                    ui.label(
                        RichText::new(i18n::tr(self.language, Text::Explorer))
                        .size(11.0)
                        .strong()
                        .color(palette.muted),
                    );
                    if crate::icons::button(ui, "folder-open", &i18n::tr(self.language, Text::OpenFolder), palette.muted, 16.0).clicked() {
                        should_open_workspace = true;
                    }
                });
                ui.add_space(8.0);
                    if self.explorer.root_path().is_none() {
                        ui.label(
                            RichText::new(i18n::tr(self.language, Text::NoFolderOpened))
                                .color(palette.muted),
                        );
                        if ui.button(i18n::tr(self.language, Text::ChooseFolder)).clicked() {
                            should_open_workspace = true;
                        }
                    } else {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                selected_file = self.explorer.show(ui, self.language)
                            });
                    }
            });

        if should_open_workspace {
            self.choose_workspace();
        }
        if let Some(path) = selected_file {
            self.open_file(path);
        }
    }

    fn show_welcome(&mut self, ui: &mut egui::Ui) {
        let palette = self.theme.palette();
        ui.with_layout(self.language.layout(Align::Center), |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(72.0);
            ui.add(
                egui::Image::from_bytes("bytes://terracode/welcome.svg", WELCOME_LOGO)
                    .fit_to_exact_size(egui::vec2(104.0, 104.0)),
            );
            ui.add_space(18.0);
            ui.heading(
                RichText::new(i18n::tr(self.language, Text::WelcomeTitle)).color(palette.text),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(i18n::tr(self.language, Text::WelcomeSubtitle))
                    .color(palette.muted),
            );
            ui.add_space(24.0);
            if ui.button(i18n::tr(self.language, Text::OpenFolder)).clicked() {
                self.choose_workspace();
            }
            ui.add_space(8.0);
            if ui.button(i18n::tr(self.language, Text::NewFile)).clicked() {
                self.editor.new_document();
                self.status_message = None;
            }
        });
        });
    }

    fn show_status_bar(&self, ctx: &egui::Context) {
        let palette = self.theme.palette();
        let (line, column) = self.editor.cursor_position();
        let detected_language = self.editor.active_language(&self.theme, self.language);

        egui::TopBottomPanel::bottom("terracode-status")
            .exact_height(24.0)
            .frame(
                egui::Frame::new()
                    .fill(palette.top_bar)
                    .stroke(Stroke::new(1.0_f32, palette.border))
                    .inner_margin(egui::Margin::symmetric(8, 1)),
            )
            .show(ctx, |ui| {
                ui.with_layout(self.language.layout(Align::Center), |ui| {
                        ui.label(
                            RichText::new(i18n::line_column(self.language, line, column))
                                .color(palette.text),
                        );
                        ui.separator();
                        ui.label(RichText::new(i18n::tr(self.language, Text::Utf8)).color(palette.muted));
                        ui.separator();
                        ui.label(RichText::new(detected_language).color(palette.muted));
                        if let Some(message) = self.status_message.as_deref() {
                            ui.separator();
                            ui.label(RichText::new(message).color(palette.accent));
                        }
                        if let Some(path) = self.editor.active_path() {
                            ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(path.display().to_string())
                                        .small()
                                        .color(palette.muted),
                                );
                            });
                        }
                });
            });
    }
}

impl eframe::App for TerracodeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.theme.apply(ctx);
        let (save, open, new_file, quick_open) = ctx.input(|input| {
            let command = input.modifiers.command;
            (
                command && input.key_pressed(egui::Key::S),
                command && input.key_pressed(egui::Key::O),
                command && input.key_pressed(egui::Key::N),
                command && input.key_pressed(egui::Key::P),
            )
        });
        if save {
            self.save_active();
        }
        if open {
            self.choose_workspace();
        }
        if new_file {
            self.editor.new_document();
            self.status_message = None;
        }
        if quick_open {
            self.quick_switcher
                .open(self.explorer.root_path().map(PathBuf::from));
        }

        self.show_header(ctx);
        self.show_status_bar(ctx);
        self.show_activity_rail(ctx);
        self.show_explorer(ctx);

        let palette = self.theme.palette();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(palette.canvas))
            .show(ctx, |ui| {
                ui.add_space(4.0);
                if self.editor.is_empty() {
                    self.show_welcome(ui);
                } else {
                    self.editor.show(ui, &self.theme, self.language);
                }
            });

        if let Some(path) = self.quick_switcher.show(ctx, palette, self.language) {
            self.open_file(path);
        }
    }
}
