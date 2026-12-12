use std::fs;
use std::path::{Path, PathBuf};
use eframe::egui::{self, FontFamily, FontId, RichText, TextStyle};
use rfd::FileDialog;

use crate::theme::{Palette, ThemeSystem};

#[derive(Default)]
pub struct Editor {
    documents: Vec<Document>,
    active: Option<usize>,
    notice: Option<String>,
}

struct Document {
    path: Option<PathBuf>,
    title: String,
    text: String,
    dirty: bool,
    extension: Option<String>,
    cursor_line: usize,
    cursor_column: usize,
}

impl Document {
    fn untitled() -> Self {
        Self {
            path: None,
            title: "untitled".to_owned(),
            text: String::new(),
            dirty: false,
            extension: None,
            cursor_line: 1,
            cursor_column: 1,
        }
    }

    fn from_path(path: PathBuf, text: String) -> Self {
        let title = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        let extension = path
            .extension()
            .map(|extension| extension.to_string_lossy().to_ascii_lowercase());
        Self {
            path: Some(path),
            title,
            text,
            dirty: false,
            extension,
            cursor_line: 1,
            cursor_column: 1,
        }
    }
}

impl Editor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.documents.is_empty()
    }

    pub fn new_document(&mut self) {
        self.documents.push(Document::untitled());
        self.active = Some(self.documents.len() - 1);
        self.notice = None;
    }

    pub fn open_file(&mut self, path: impl AsRef<Path>) -> Result<(), String> {
        let path = path.as_ref().to_path_buf();
        if let Some(index) = self
            .documents
            .iter()
            .position(|document| document.path.as_ref() == Some(&path))
        {
            self.active = Some(index);
            self.notice = None;
            return Ok(());
        }

        let bytes = fs::read(&path)
            .map_err(|error| format!("Could not open {}: {error}", path.display()))?;
        if bytes.contains(&0) {
            return Err(format!("{} appears to be a binary file", path.display()));
        }
        let text = String::from_utf8(bytes)
            .map_err(|_| format!("{} is not valid UTF-8 text", path.display()))?;
        self.documents.push(Document::from_path(path, text));
        self.active = Some(self.documents.len() - 1);
        self.notice = None;
        Ok(())
    }

    /// Saves the current document. Returns `Ok(false)` when Save As is cancelled.
    pub fn save_active(&mut self) -> Result<bool, String> {
        let Some(index) = self.active else {
            return Ok(false);
        };
        let path = if let Some(path) = self.documents[index].path.clone() {
            path
        } else {
            let suggested_name = self.documents[index].title.clone();
            let Some(path) = FileDialog::new().set_file_name(suggested_name).save_file() else {
                return Ok(false);
            };
            path
        };

        fs::write(&path, self.documents[index].text.as_bytes())
            .map_err(|error| format!("Could not save {}: {error}", path.display()))?;
        let document = &mut self.documents[index];
        document.title = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        document.extension = path
            .extension()
            .map(|extension| extension.to_string_lossy().to_ascii_lowercase());
        document.path = Some(path);
        document.dirty = false;
        self.notice = Some("Saved".to_owned());
        Ok(true)
    }

    pub fn show(&mut self, ui: &mut egui::Ui, theme: &ThemeSystem) {
        self.show_tabs(ui, theme.palette());
        if let Some(notice) = self.notice.as_deref() {
            ui.add_space(4.0);
            ui.label(RichText::new(notice).small().color(theme.palette().muted));
        }

        let Some(active) = self.active else {
            return;
        };
        let document = &mut self.documents[active];
        let extension = document.extension.clone();
        let font_size = ui.style().text_styles[&TextStyle::Monospace].size;
        let font_id = FontId::new(font_size, FontFamily::Monospace);
        let line_count = document.text.split('\n').count().max(1);
        let line_height = ui.text_style_height(&TextStyle::Monospace);
        let text = &mut document.text;

        let result = egui::ScrollArea::both()
            .id_salt("editor-document-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        for line in 1..=line_count {
                            ui.add_sized(
                                [30.0, line_height],
                                egui::Label::new(
                                    RichText::new(line.to_string())
                                        .font(font_id.clone())
                                        .color(theme.palette().muted),
                                )
                                .selectable(false),
                            );
                        }
                    });

                    let mut layouter = |ui: &egui::Ui,
                                       text: &dyn egui::TextBuffer,
                                       wrap_width: f32| {
                        let job = theme.layout_job(
                            text.as_str(),
                            extension.as_deref(),
                            font_id.clone(),
                            wrap_width,
                        );
                        ui.fonts(|fonts| fonts.layout_job(job))
                    };
                    let output = egui::TextEdit::multiline(text)
                        .font(TextStyle::Monospace)
                        .desired_width(f32::INFINITY)
                        .desired_rows(line_count + 1)
                        .frame(false)
                        .layouter(&mut layouter)
                        .show(ui);
                    output
                })
                .inner
            });

        let output = result.inner;
        if output.response.changed() {
            document.dirty = true;
            self.notice = None;
        }
        if let Some(cursor_range) = output.cursor_range {
            let char_index = cursor_range.primary.ccursor.index;
            let prefix: String = document.text.chars().take(char_index).collect();
            document.cursor_line = prefix.matches('\n').count() + 1;
            document.cursor_column = prefix
                .rsplit('\n')
                .next()
                .map(|line| line.chars().count() + 1)
                .unwrap_or(1);
        }
    }

    fn show_tabs(&mut self, ui: &mut egui::Ui, palette: Palette) {
        let mut activate = None;
        let mut close = None;
        let mut create = false;

        egui::Frame::new()
            .fill(palette.top_bar)
            .stroke(egui::Stroke::new(1.0_f32, palette.border))
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (index, document) in self.documents.iter().enumerate() {
                        let selected = self.active == Some(index);
                        let title = if document.dirty {
                            format!("• {}", document.title)
                        } else {
                            document.title.clone()
                        };
                        let response = ui.selectable_label(
                            selected,
                            RichText::new(title)
                                .color(if selected { palette.text } else { palette.muted }),
                        );
                        if response.clicked() {
                            activate = Some(index);
                        }
                        if ui.small_button("×").on_hover_text("Close tab").clicked() {
                            close = Some(index);
                        }
                    }
                    if ui.button("+").on_hover_text("New file (Ctrl+N)").clicked() {
                        create = true;
                    }
                });
            });

        if let Some(index) = activate {
            self.active = Some(index);
        }
        if let Some(index) = close {
            if self.documents[index].dirty {
                self.notice = Some("Save this file before closing its tab.".to_owned());
            } else {
                self.documents.remove(index);
                self.active = if self.documents.is_empty() {
                    None
                } else {
                    let active = self.active.unwrap_or(0);
                    Some(if active > index {
                        active - 1
                    } else {
                        active.min(self.documents.len() - 1)
                    })
                };
            }
        }
        if create {
            self.new_document();
        }
    }

    pub fn cursor_position(&self) -> (usize, usize) {
        self.active
            .and_then(|index| self.documents.get(index))
            .map(|document| (document.cursor_line, document.cursor_column))
            .unwrap_or((1, 1))
    }

    pub fn active_language(&self, theme: &ThemeSystem) -> String {
        let extension = self
            .active
            .and_then(|index| self.documents.get(index))
            .and_then(|document| document.extension.as_deref());
        theme.language_name(extension)
    }

    pub fn active_path(&self) -> Option<&Path> {
        self.active
            .and_then(|index| self.documents.get(index))
            .and_then(|document| document.path.as_deref())
    }

}

