use std::path::PathBuf;

use eframe::egui::{self, Align, RichText, Stroke};

use crate::editor::Editor;
use crate::explorer::Explorer;
use crate::i18n::{self, Language, Text};
use crate::search::QuickFileSwitcher;
use crate::theme::{ThemeMode, ThemeSystem};

const HEADER_LOGO: &[u8] = include_bytes!("../assets/branding/brackets-logo-light-cream.svg");

pub struct TerracodeApp {
    theme: ThemeSystem,
    explorer: Explorer,
    editor: Editor,
    quick_switcher: QuickFileSwitcher,
    language: Language,
    status_message: Option<String>,
    command_palette_open: bool,
    command_palette_query: String,
    command_palette_focus: bool,
    explorer_visible: bool,
    bottom_panel_open: bool,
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
            command_palette_open: true,
            command_palette_query: String::new(),
            command_palette_focus: true,
            explorer_visible: true,
            bottom_panel_open: false,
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
        let mut toggle_explorer = false;
        let mut toggle_theme = false;
        let mut toggle_language = false;
        let mut toggle_palette = false;
        let mut toggle_bottom_panel = false;
        let mut open_files = false;

        egui::TopBottomPanel::top("terracode-header")
            .exact_height(34.0)
            .frame(egui::Frame::new().fill(palette.top_bar).stroke(Stroke::new(1.0_f32, palette.border)).inner_margin(egui::Margin::symmetric(12, 2)))
            .show(ctx, |ui| {
                ui.spacing_mut().button_padding = egui::vec2(5.0, 2.0);
                ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                    ui.add(egui::Image::from_bytes("bytes://terracode/title-mark.svg", HEADER_LOGO).fit_to_exact_size(egui::vec2(20.0, 20.0)));
                    ui.label(RichText::new(i18n::tr(self.language, Text::AppTitle)).size(12.0).strong().color(palette.text));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        let theme_icon = if self.theme.mode.is_dark() { "sun" } else { "moon" };
                        let theme_label = if self.theme.mode.is_dark() { i18n::tr(self.language, Text::ThemeLight) } else { i18n::tr(self.language, Text::ThemeDark) };
                        if crate::icons::button(ui, theme_icon, &theme_label, palette.muted, 15.0).clicked() {
                            toggle_theme = true;
                        }
                        if crate::icons::button(ui, "languages", &i18n::tr(self.language, Text::SwitchLanguage), palette.muted, 15.0).clicked() {
                            toggle_language = true;
                        }
                        if crate::icons::button(ui, "panel-left", &i18n::tr(self.language, Text::Explorer), palette.muted, 15.0).clicked() {
                            toggle_explorer = true;
                        }
                        if crate::icons::button(ui, "search", &i18n::tr(self.language, Text::QuickOpen), palette.muted, 15.0).clicked() {
                            open_files = true;
                        }
                        if crate::icons::button(ui, "terminal", &i18n::tr(self.language, Text::Terminal), palette.muted, 15.0).clicked() {
                            toggle_bottom_panel = true;
                        }
                        if crate::icons::button(ui, "command", &i18n::tr(self.language, Text::ShowRunCommands), palette.muted, 15.0).clicked() {
                            toggle_palette = true;
                        }
                    });
                });
            });

        if toggle_explorer { self.explorer_visible = !self.explorer_visible; }
        if toggle_bottom_panel { self.bottom_panel_open = !self.bottom_panel_open; }
        if open_files { self.quick_switcher.open(self.explorer.root_path().map(PathBuf::from)); }
        if toggle_palette {
            self.command_palette_open = !self.command_palette_open;
            self.command_palette_focus = self.command_palette_open;
        }
        if toggle_theme { self.theme.mode.toggle(); self.theme.apply(ctx); }
        if toggle_language {
            self.language.toggle();
            self.status_message = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(i18n::tr(self.language, Text::AppTitle)));
        }
    }

    fn show_activity_rail(&mut self, ctx: &egui::Context) {
        let palette = self.theme.palette();
        let mut toggle_explorer = false;
        let mut quick_open = false;
        egui::SidePanel::left("terracode-activity-rail")
            .exact_width(44.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(palette.top_bar).stroke(Stroke::new(1.0_f32, palette.border)).inner_margin(egui::Margin::symmetric(4, 8)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    if crate::icons::button(ui, "folder-open", &i18n::tr(self.language, Text::Explorer), palette.accent, 19.0).clicked() { toggle_explorer = true; }
                    ui.add_space(8.0);
                    if crate::icons::button(ui, "search", &i18n::tr(self.language, Text::QuickOpen), palette.muted, 19.0).clicked() { quick_open = true; }
                    ui.add_space(7.0);
                    crate::icons::button(ui, "git-branch", &i18n::tr(self.language, Text::SourceControl), palette.muted, 19.0);
                    ui.add_space(7.0);
                    crate::icons::button(ui, "bug", &i18n::tr(self.language, Text::RunAndDebug), palette.muted, 19.0);
                    ui.add_space(7.0);
                    crate::icons::button(ui, "blocks", &i18n::tr(self.language, Text::Extensions), palette.muted, 19.0);
                    ui.with_layout(egui::Layout::bottom_up(Align::Center), |ui| {
                        crate::icons::button(ui, "settings", &i18n::tr(self.language, Text::Settings), palette.muted, 19.0);
                    });
                });
            });
        if toggle_explorer { self.explorer_visible = !self.explorer_visible; }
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
                ui.horizontal(|ui| {
                    ui.label(RichText::new(i18n::tr(self.language, Text::Explorer)).size(11.0).strong().color(palette.muted));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if crate::icons::button(ui, "ellipsis", &i18n::tr(self.language, Text::OpenFolder), palette.muted, 16.0).clicked() {
                            should_open_workspace = true;
                        }
                    });
                });
                ui.add_space(8.0);
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if self.explorer.root_path().is_none() {
                                show_demo_explorer(ui, self.language, palette);
                            } else {
                                selected_file = self.explorer.show(ui, self.language);
                            }
                        });
            });

        if should_open_workspace {
            self.choose_workspace();
        }
        if let Some(path) = selected_file {
            self.open_file(path);
        }
    }

    fn show_demo_editor(&self, ui: &mut egui::Ui) {
        let palette = self.theme.palette();
        egui::Frame::new()
            .fill(palette.top_bar)
            .stroke(Stroke::new(1.0_f32, palette.border))
            .inner_margin(egui::Margin::symmetric(8, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(crate::icons::image("code-xml", palette.accent, 14.0));
                    ui.label(RichText::new("extension.ts").size(13.0).color(palette.text));
                    ui.label(RichText::new("M").small().color(palette.muted));
                    ui.add(crate::icons::image("x", palette.muted, 13.0));
                });
            });
        ui.allocate_ui(egui::vec2(ui.available_width(), 24.0), |ui| {
            ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                ui.add_space(10.0);
                ui.label(RichText::new("src").small().color(palette.muted));
                ui.add(crate::icons::image("chevron-right", palette.muted, 12.0));
                ui.label(RichText::new("extension.ts").small().color(palette.muted));
                ui.add(crate::icons::image("chevron-right", palette.muted, 12.0));
                ui.label(RichText::new("…").small().color(palette.muted));
            });
        });

        const DEMO_CODE: &str = r#"import * as vscode from 'vscode';
import * as fs from 'fs';
import * as path from 'path';

export function activate(context: vscode.ExtensionContext) {
    // Primary activation entrypoint for Codicon Inspector.
    // Keeping this command available makes it easy to reopen the panel.
    const showCommand = vscode.commands.registerCommand('codicon-inspector.show', () => {
        CodiconInspectorPanel.createOrShow(context.extensionUri);
    });

    // Explicit refresh command allows re-reading local files and settings.
    // Useful when iterating on icon/font output during development.
    const refreshCommand = vscode.commands.registerCommand('codicon-inspector.refreshCodicons', () => {
        if (CodiconInspectorPanel.currentPanel) {
            CodiconInspectorPanel.currentPanel.refresh();
        } else {
            vscode.window.showInformationMessage('No Inspector panel is open.');
        }
    });

    context.subscriptions.push(showCommand, refreshCommand);
}

export function deactivate() {}

class CodiconInspectorPanel {
    public static currentPanel: CodiconInspectorPanel | undefined;
    public static readonly viewType = 'codiconInspector';

    private readonly _panel: vscode.WebviewPanel;
    private readonly _extensionUri: vscode.Uri;
    private _disposables: vscode.Disposable[] = [];

    public static createOrShow(extensionUri: vscode.Uri) {
        const column = vscode.ViewColumn.One;
        if (CodiconInspectorPanel.currentPanel) {
            CodiconInspectorPanel.currentPanel._panel.reveal(column);
            return;
        }
        CodiconInspectorPanel.currentPanel = new CodiconInspectorPanel(extensionUri, column);
    }

    private constructor(extensionUri: vscode.Uri, column: vscode.ViewColumn) {
        this._extensionUri = extensionUri;
        this._panel = vscode.window.createWebviewPanel(
            CodiconInspectorPanel.viewType,
            'Codicon Inspector',
            column,
            { enableScripts: true, retainContextWhenHidden: true },
        );
    }
}"#;
        let available = ui.available_width();
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_min_width(available);
                ui.horizontal_top(|ui| {
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        for line in 1..=DEMO_CODE.lines().count() {
                            let color = if line == 7 { palette.accent } else { palette.muted };
                            ui.add_sized(
                                [30.0, 18.0],
                                egui::Label::new(RichText::new(line.to_string()).font(egui::FontId::monospace(12.0)).color(color)).selectable(false),
                            );
                        }
                    });
                    let job = self.theme.layout_job(
                        DEMO_CODE,
                        Some("ts"),
                        egui::FontId::monospace(12.5),
                        available - 60.0,
                        &[],
                        None,
                    );
                    ui.add(egui::Label::new(job).selectable(true));
                });
            });
    }

    fn show_minimap(&self, ctx: &egui::Context) {
        let palette = self.theme.palette();
        egui::SidePanel::right("terracode-minimap")
            .exact_width(98.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(palette.canvas).stroke(Stroke::new(1.0_f32, palette.border)).inner_margin(egui::Margin::symmetric(7, 8)))
            .show(ctx, |ui| {
                ui.add_space(4.0);
                let colors = [palette.accent, palette.text, palette.muted, palette.border, palette.elevated];
                for line in 0..110 {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width() - 7.0, 3.0), egui::Sense::hover());
                    let width = (19 + ((line * 31 + line * line * 7) % 70)) as f32;
                    let color = colors[(line * 13 + line / 5) % colors.len()];
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(rect.min, egui::vec2(width.min(rect.width()), 1.8)),
                        0.0,
                        color.linear_multiply(0.62),
                    );
                }
                let viewport = egui::Rect::from_min_size(
                    ui.min_rect().min + egui::vec2(0.0, 108.0),
                    egui::vec2(ui.available_width() - 2.0, 62.0),
                );
                ui.painter().rect_filled(viewport, 0.0, palette.accent.linear_multiply(0.16));
                ui.painter().rect_stroke(viewport, 0.0, Stroke::new(1.0_f32, palette.border), egui::StrokeKind::Inside);
            });
    }

    fn show_bottom_panel(&mut self, ctx: &egui::Context) {
        if !self.bottom_panel_open {
            return;
        }
        let palette = self.theme.palette();
        let mut close_panel = false;
        egui::TopBottomPanel::bottom("terracode-bottom-panel")
            .exact_height(202.0)
            .frame(egui::Frame::new().fill(palette.canvas).stroke(Stroke::new(1.0_f32, palette.border)).inner_margin(egui::Margin::symmetric(12, 0)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    for key in [Text::Problems, Text::Output, Text::DebugConsole, Text::Terminal, Text::Ports] {
                        let title = i18n::tr(self.language, key);
                        let selected = matches!(key, Text::Terminal);
                        let response = ui.selectable_label(selected, RichText::new(title).size(11.0).color(if selected { palette.text } else { palette.muted }));
                        if selected {
                            ui.painter().line_segment([response.rect.left_bottom(), response.rect.right_bottom()], Stroke::new(2.0_f32, palette.accent));
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        crate::icons::button(ui, "ellipsis", &i18n::tr(self.language, Text::MoreCommands), palette.muted, 14.0);
                        if crate::icons::button(ui, "x", &i18n::tr(self.language, Text::ClosePanel), palette.muted, 13.0).clicked() {
                            close_panel = true;
                        }
                    });
                });
                ui.separator();
                ui.with_layout(egui::Layout::left_to_right(Align::Min), |ui| {
                    ui.add_space(2.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("terracode@workspace %").font(egui::FontId::monospace(12.0)).color(palette.text));
                        ui.add_space(4.0);
                        ui.label(RichText::new("▍").font(egui::FontId::monospace(12.0)).color(palette.text));
                    });
                });
            });
        if close_panel {
            self.bottom_panel_open = false;
        }
    }

    fn show_command_palette(&mut self, ctx: &egui::Context) {
        if !self.command_palette_open { return; }
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.command_palette_open = false;
            return;
        }
        let palette = self.theme.palette();
        let commands = [
            (Text::GoToFileCommand, Text::GoToFileHotkey, false),
            (Text::ShowRunCommands, Text::ShowRunCommandsHotkey, true),
            (Text::SearchForText, Text::SearchForTextHotkey, false),
            (Text::OpenQuickChat, Text::OpenQuickChatHotkey, false),
            (Text::GoToSymbol, Text::GoToSymbolHotkey, false),
            (Text::StartDebugging, Text::StartDebuggingHotkey, false),
            (Text::RunTask, Text::RunTaskHotkey, false),
            (Text::MoreCommands, Text::MoreCommandsHotkey, false),
        ];
        let query = self.command_palette_query.to_lowercase();
        egui::Area::new(egui::Id::new("terracode-command-palette"))
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 5.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(4.0, 1.0);
                ui.set_min_width(580.0);
                ui.set_max_width(580.0);
                egui::Frame::new()
                    .fill(palette.elevated)
                    .stroke(Stroke::new(1.0_f32, palette.border))
                    .inner_margin(egui::Margin::same(7))
                    .show(ui, |ui| {
                        let search = ui.add(egui::TextEdit::singleline(&mut self.command_palette_query)
                            .hint_text(i18n::tr(self.language, Text::CommandPaletteHint))
                            .desired_width(560.0));
                        if self.command_palette_focus {
                            search.request_focus();
                            self.command_palette_focus = false;
                        }
                        ui.add_space(3.0);
                        for (index, (key, hotkey_key, has_submenu)) in commands.into_iter().enumerate() {
                            if !i18n::text(self.language, key).to_lowercase().contains(&query) { continue; }
                            egui::Frame::new()
                                .fill(if index == 0 { palette.accent.linear_multiply(0.20) } else { egui::Color32::TRANSPARENT })
                                .inner_margin(egui::Margin::symmetric(5, 0))
                                .show(ui, |ui| {
                                    ui.set_min_width(552.0);
                                    ui.horizontal(|ui| {
                                        let label = i18n::tr(self.language, key);
                                        ui.add_sized([390.0, 22.0], egui::Label::new(RichText::new(label).size(12.0).color(palette.text)));
                                        if has_submenu { ui.add(crate::icons::image("chevron-right", palette.muted, 12.0)); }
                                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                            ui.label(RichText::new(i18n::tr(self.language, hotkey_key)).small().color(palette.muted));
                                        });
                                    });
                                });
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
        let (save, open, new_file, command_palette) = ctx.input(|input| {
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
        if command_palette {
            self.command_palette_open = true;
            self.command_palette_focus = true;
        }

        self.show_header(ctx);
        self.show_status_bar(ctx);
        self.show_activity_rail(ctx);
        if self.explorer_visible {
            self.show_explorer(ctx);
        }
        self.show_bottom_panel(ctx);
        self.show_minimap(ctx);

        let palette = self.theme.palette();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(palette.canvas))
            .show(ctx, |ui| {
                ui.add_space(4.0);
                if self.editor.is_empty() {
                    self.show_demo_editor(ui);
                } else {
                    self.editor.show(ui, &self.theme, self.language);
                }
            });

        if let Some(path) = self.quick_switcher.show(ctx, palette, self.language) {
            self.open_file(path);
        }
        self.show_command_palette(ctx);
    }
}

fn show_demo_explorer(ui: &mut egui::Ui, language: Language, palette: crate::theme::Palette) {
    ui.horizontal(|ui| {
        ui.add(crate::icons::image("chevron-down", palette.text, 12.0));
        ui.add(crate::icons::image("folder", palette.accent, 15.0));
        ui.label(RichText::new("CODICON-INSPECTOR").size(11.5).strong().color(palette.text));
    });
    ui.add_space(3.0);

    for (name, depth, icon, expanded, selected) in [
        (".vscode", 1, "folder", false, false),
        ("node_modules", 1, "folder", false, false),
        ("out", 1, "folder", false, false),
        ("src", 1, "folder", true, false),
        ("extension.ts", 2, "code-xml", false, true),
        ("metadata.json", 2, "file-plus", false, false),
        (".gitignore", 1, "file-plus", false, false),
        ("CHANGELOG.md", 1, "file-plus", false, false),
        ("CONTRIBUTING.md", 1, "file-plus", false, false),
        ("icon.png", 1, "code-xml", false, false),
        ("LICENSE", 1, "file-plus", false, false),
        ("LOCAL_CODICONS_GUIDE.md", 1, "file-plus", false, false),
        ("package-lock.json", 1, "file-plus", false, false),
        ("package.json", 1, "file-plus", false, false),
        ("README.md", 1, "file-plus", false, false),
        ("test-extension.sh", 1, "file-plus", false, false),
        ("tsconfig.json", 1, "file-plus", false, false),
    ] {
        ui.horizontal(|ui| {
            ui.add_space(7.0 + depth as f32 * 11.0);
            if icon == "folder" {
                ui.add(crate::icons::image(
                    if expanded { "chevron-down" } else { "chevron-right" },
                    palette.muted,
                    12.0,
                ));
            } else {
                ui.add_space(12.0);
            }
            ui.add(crate::icons::image(icon, if selected { palette.accent } else { palette.muted }, 14.0));
            let label = i18n::shape_text(language, name);
            let response = ui.selectable_label(selected, RichText::new(label).size(12.5));
            if selected {
                ui.painter().rect_filled(
                    response.rect,
                    2.0,
                    palette.accent.linear_multiply(0.20),
                );
                ui.painter().text(
                    response.rect.left_center() + egui::vec2(2.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    name,
                    egui::FontId::proportional(12.5),
                    palette.text,
                );
            }
        });
    }
}
