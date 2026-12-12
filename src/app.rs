use std::path::PathBuf;

use eframe::egui::{self, Align, RichText, Stroke};

use crate::editor::Editor;
use crate::explorer::Explorer;
use crate::theme::{ThemeMode, ThemeSystem};

const DARK_HEADER_LOGO: &[u8] =
    include_bytes!("../assets/branding/brackets-logo-dark-transparent.svg");
const LIGHT_HEADER_LOGO: &[u8] = include_bytes!("../assets/branding/brackets-logo-light-cream.svg");
const WELCOME_LOGO: &[u8] = include_bytes!("../assets/branding/brackets-logo-light-cream.svg");

pub struct TerracodeApp {
    theme: ThemeSystem,
    explorer: Explorer,
    editor: Editor,
    status_message: Option<String>,
}

impl TerracodeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let theme = ThemeSystem::new();
        theme.apply(&cc.egui_ctx);
        Self {
            theme,
            explorer: Explorer::new(),
            editor: Editor::new(),
            status_message: None,
        }
    }

    fn choose_workspace(&mut self) {
        if let Some(path) = self.explorer.choose_workspace() {
            self.status_message = Some(format!("Workspace: {}", path.display()));
        }
    }

    fn open_file(&mut self, path: PathBuf) {
        match self.editor.open_file(&path) {
            Ok(()) => self.status_message = None,
            Err(error) => self.status_message = Some(error),
        }
    }

    fn save_active(&mut self) {
        match self.editor.save_active() {
            Ok(true) => self.status_message = Some("File saved".to_owned()),
            Ok(false) => {}
            Err(error) => self.status_message = Some(error),
        }
    }

    fn show_header(&mut self, ctx: &egui::Context) {
        let palette = self.theme.palette();
        let mut should_open_workspace = false;
        let mut should_create_file = false;
        let mut toggle_theme = false;

        egui::TopBottomPanel::top("terracode-header")
            .frame(
                egui::Frame::new()
                    .fill(palette.top_bar)
                    .stroke(Stroke::new(1.0_f32, palette.border))
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (uri, bytes) = if self.theme.mode.is_dark() {
                        ("bytes://terracode/header-dark.svg", DARK_HEADER_LOGO)
                    } else {
                        ("bytes://terracode/header-light.svg", LIGHT_HEADER_LOGO)
                    };
                    ui.add(
                        egui::Image::from_bytes(uri, bytes)
                            .fit_to_exact_size(egui::vec2(28.0, 28.0)),
                    );
                    ui.label(
                        RichText::new("Terracode")
                            .size(17.0)
                            .strong()
                            .color(palette.text),
                    );
                    ui.add_space(14.0);
                    ui.separator();
                    ui.add_space(4.0);

                    if ui.button("Open Folder").clicked() {
                        should_open_workspace = true;
                    }
                    if ui.button("New File").clicked() {
                        should_create_file = true;
                    }
                    if ui.button("Save").on_hover_text("Save (Ctrl+S)").clicked() {
                        self.save_active();
                    }

                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        let label = if self.theme.mode == ThemeMode::WarmDark {
                            "☼ Light"
                        } else {
                            "◐ Dark"
                        };
                        if ui.button(label).clicked() {
                            toggle_theme = true;
                        }
                    });
                });
            });

        if should_open_workspace {
            self.choose_workspace();
        }
        if should_create_file {
            self.editor.new_document();
            self.status_message = None;
        }
        if toggle_theme {
            self.theme.mode.toggle();
            self.theme.apply(ctx);
        }
    }

    fn show_explorer(&mut self, ctx: &egui::Context) {
        let palette = self.theme.palette();
        let mut should_open_workspace = false;
        let mut selected_file = None;

        egui::SidePanel::left("terracode-explorer")
            .resizable(true)
            .default_width(245.0)
            .min_width(175.0)
            .frame(
                egui::Frame::new()
                    .fill(palette.panel)
                    .stroke(Stroke::new(1.0_f32, palette.border))
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("EXPLORER")
                            .size(11.0)
                            .strong()
                            .color(palette.muted),
                    );
                    if ui
                        .small_button("+")
                        .on_hover_text("Open workspace folder")
                        .clicked()
                    {
                        should_open_workspace = true;
                    }
                });
                ui.add_space(8.0);
                if self.explorer.root_path().is_none() {
                    ui.label(RichText::new("No folder opened").color(palette.muted));
                    if ui.button("Choose Folder…").clicked() {
                        should_open_workspace = true;
                    }
                } else {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| selected_file = self.explorer.show(ui));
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
        ui.vertical_centered(|ui| {
            ui.add_space(72.0);
            ui.add(
                egui::Image::from_bytes("bytes://terracode/welcome.svg", WELCOME_LOGO)
                    .fit_to_exact_size(egui::vec2(104.0, 104.0)),
            );
            ui.add_space(18.0);
            ui.heading(RichText::new("Welcome to Terracode").color(palette.text));
            ui.add_space(6.0);
            ui.label(
                RichText::new("A warm, focused space for your next idea.").color(palette.muted),
            );
            ui.add_space(24.0);
            if ui.button("Open Folder").clicked() {
                self.choose_workspace();
            }
            ui.add_space(8.0);
            if ui.button("New File").clicked() {
                self.editor.new_document();
                self.status_message = None;
            }
        });
    }

    fn show_status_bar(&self, ctx: &egui::Context) {
        let palette = self.theme.palette();
        let (line, column) = self.editor.cursor_position();
        let language = self.editor.active_language(&self.theme);

        egui::TopBottomPanel::bottom("terracode-status")
            .frame(
                egui::Frame::new()
                    .fill(palette.top_bar)
                    .stroke(Stroke::new(1.0_f32, palette.border))
                    .inner_margin(egui::Margin::symmetric(10, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Ln {line}, Col {column}")).color(palette.text));
                    ui.separator();
                    ui.label(RichText::new("UTF-8").color(palette.muted));
                    ui.separator();
                    ui.label(RichText::new(language).color(palette.muted));
                    if let Some(message) = self.status_message.as_deref() {
                        ui.separator();
                        ui.label(RichText::new(message).color(palette.accent));
                    }
                    if let Some(path) = self.editor.active_path() {
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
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
        let (save, open, new_file) = ctx.input(|input| {
            let command = input.modifiers.command;
            (
                command && input.key_pressed(egui::Key::S),
                command && input.key_pressed(egui::Key::O),
                command && input.key_pressed(egui::Key::N),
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

        self.show_header(ctx);
        self.show_status_bar(ctx);
        self.show_explorer(ctx);

        let palette = self.theme.palette();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(palette.canvas))
            .show(ctx, |ui| {
                ui.add_space(4.0);
                if self.editor.is_empty() {
                    self.show_welcome(ui);
                } else {
                    self.editor.show(ui, &self.theme);
                }
            });
    }
}
