use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui::{self, RichText};
use rfd::FileDialog;

use crate::i18n::{self, Language, Text};
use crate::theme::Palette;

#[derive(Default)]
pub struct Explorer {
    root: Option<FileNode>,
    selected: Option<PathBuf>,
}

impl Explorer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn root_path(&self) -> Option<&Path> {
        self.root.as_ref().map(|node| node.path.as_path())
    }

    pub fn choose_workspace(&mut self) -> Option<PathBuf> {
        let path = FileDialog::new().pick_folder()?;
        self.set_workspace(path.clone());
        Some(path)
    }

    pub fn set_workspace(&mut self, path: PathBuf) {
        let label = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        let mut root = FileNode::new(path, label, true);
        // Load only the workspace root immediately. Child directories remain lazy.
        root.load_children();
        self.root = Some(root);
        self.selected = None;
    }

    /// Renders the tree and returns a file path when the user selects a file.
    pub fn show(&mut self, ui: &mut egui::Ui, language: Language) -> Option<PathBuf> {
        let root = self.root.as_mut()?;
        let palette = Palette::for_mode(if ui.visuals().dark_mode {
            crate::theme::ThemeMode::WarmDark
        } else {
            crate::theme::ThemeMode::WarmLight
        });
        let mut selected_file = None;

        ui.with_layout(language.layout(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(i18n::tr(language, Text::Workspace))
                        .size(11.0)
                        .strong()
                        .color(palette.muted),
                );
                if crate::icons::button(ui, "refresh-cw", &i18n::tr(language, Text::RefreshWorkspace), palette.muted, 15.0).clicked() {
                    root.refresh();
                }
        });
        ui.add_space(4.0);

        if let Some(error) = root.error.as_deref() {
            ui.with_layout(language.layout(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(i18n::format(
                        language,
                        Text::CouldNotReadFolder,
                        &[("error", error)],
                    ))
                    .color(palette.accent)
                    .small(),
                );
            });
        }
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
            if let Some(children) = root.children.as_mut() {
                for child in children {
                    if let Some(path) = show_node(ui, child, &mut self.selected, language) {
                        selected_file = Some(path);
                    }
                }
            } else {
                root.load_children();
            }
        });
        selected_file
    }
}

struct FileNode {
    path: PathBuf,
    name: String,
    is_directory: bool,
    children: Option<Vec<FileNode>>,
    error: Option<String>,
}

impl FileNode {
    fn new(path: PathBuf, name: String, is_directory: bool) -> Self {
        Self {
            path,
            name,
            is_directory,
            children: None,
            error: None,
        }
    }

    fn refresh(&mut self) {
        self.children = None;
        self.error = None;
        if self.is_directory {
            self.load_children();
        }
    }

    fn load_children(&mut self) {
        if !self.is_directory || self.children.is_some() {
            return;
        }

        match read_directory(&self.path) {
            Ok(children) => {
                self.children = Some(children);
                self.error = None;
            }
            Err(error) => {
                self.children = Some(Vec::new());
                self.error = Some(error.to_string());
            }
        }
    }
}

fn read_directory(path: &Path) -> std::io::Result<Vec<FileNode>> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(_) => continue,
        };
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        entries.push(FileNode::new(path, name, file_type.is_dir()));
    }

    entries.sort_by(|left, right| {
        right
            .is_directory
            .cmp(&left.is_directory)
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });
    Ok(entries)
}

fn show_node(
    ui: &mut egui::Ui,
    node: &mut FileNode,
    selected: &mut Option<PathBuf>,
    language: Language,
) -> Option<PathBuf> {
    if node.is_directory {
        let id = node.path.to_string_lossy().to_string();
        let response = ui.horizontal(|ui| {
            ui.add(crate::icons::image("folder", ui.visuals().text_color(), 14.0));
            egui::CollapsingHeader::new(RichText::new(i18n::shape_text(language, &node.name)).size(13.0))
            .id_salt(id)
            .show(ui, |ui| {
                node.load_children();
                if let Some(error) = node.error.as_deref() {
                    ui.with_layout(language.layout(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(i18n::format(
                                language,
                                Text::CouldNotReadFolder,
                                &[("error", error)],
                            ))
                            .small()
                            .color(Palette::TERRACOTTA),
                        );
                    });
                }
                if let Some(children) = node.children.as_mut() {
                    for child in children {
                        if let Some(path) = show_node(ui, child, selected, language) {
                            return Some(path);
                        }
                    }
                }
                None
            })
        });
        response.inner.body_returned.flatten()
    } else {
        let is_selected = selected.as_ref() == Some(&node.path);
        ui.horizontal(|ui| {
            ui.add(crate::icons::image("code-xml", ui.visuals().text_color(), 14.0));
            let response = ui.selectable_label(is_selected, RichText::new(i18n::shape_text(language, &node.name)).size(13.0));
            if response.clicked() {
                *selected = Some(node.path.clone());
                Some(node.path.clone())
            } else {
                None
            }
        }).inner
    }
}
