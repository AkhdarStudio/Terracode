use eframe::egui::{self, Align, FontFamily, FontId, Id, RichText, TextStyle};
use rfd::FileDialog;
use std::fs;
use std::path::{Path, PathBuf};

use crate::i18n::{self, Language, Text};
use crate::search::{find_matches, FindReplace};
use crate::theme::{Palette, ThemeSystem};

#[derive(Default)]
pub struct Editor {
    documents: Vec<Document>,
    active: Option<usize>,
    notice: Option<Notice>,
    search: FindReplace,
}

#[derive(Clone, Copy)]
enum Notice {
    Saved,
    SaveBeforeClose,
}

impl Notice {
    fn text(self) -> Text {
        match self {
            Self::Saved => Text::Saved,
            Self::SaveBeforeClose => Text::SaveBeforeClose,
        }
    }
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
            title: String::new(),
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

    pub fn open_file(
        &mut self,
        path: impl AsRef<Path>,
        language: Language,
    ) -> Result<(), String> {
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

        let bytes = fs::read(&path).map_err(|error| {
            i18n::format(
                language,
                Text::CouldNotOpen,
                &[("path", &path.display().to_string()), ("error", &error.to_string())],
            )
        })?;
        if bytes.contains(&0) {
            return Err(i18n::format(
                language,
                Text::BinaryFile,
                &[("path", &path.display().to_string())],
            ));
        }
        let text = String::from_utf8(bytes).map_err(|_| {
            i18n::format(
                language,
                Text::InvalidUtf8File,
                &[("path", &path.display().to_string())],
            )
        })?;
        self.documents.push(Document::from_path(path, text));
        self.active = Some(self.documents.len() - 1);
        self.notice = None;
        Ok(())
    }

    /// Saves the current document. Returns `Ok(false)` when Save As is cancelled.
    pub fn save_active(&mut self, language: Language) -> Result<bool, String> {
        let Some(index) = self.active else {
            return Ok(false);
        };
        let path = if let Some(path) = self.documents[index].path.clone() {
            path
        } else {
            let suggested_name = if self.documents[index].title.is_empty() {
                i18n::text(language, Text::Untitled).to_owned()
            } else {
                self.documents[index].title.clone()
            };
            let Some(path) = FileDialog::new().set_file_name(suggested_name).save_file() else {
                return Ok(false);
            };
            path
        };

        fs::write(&path, self.documents[index].text.as_bytes()).map_err(|error| {
            i18n::format(
                language,
                Text::CouldNotSave,
                &[("path", &path.display().to_string()), ("error", &error.to_string())],
            )
        })?;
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
        self.notice = Some(Notice::Saved);
        Ok(true)
    }

    pub fn show(&mut self, ui: &mut egui::Ui, theme: &ThemeSystem, language: Language) {
        let (find, replace) = ui.input(|input| {
            (
                input.modifiers.command && input.key_pressed(egui::Key::F),
                input.modifiers.command && input.key_pressed(egui::Key::H),
            )
        });
        if find {
            self.search.open_find(false);
        }
        if replace {
            self.search.open_find(true);
        }

        self.show_tabs(ui, theme.palette(), language);
        let palette = theme.palette();
        ui.allocate_ui(egui::vec2(ui.available_width(), 24.0), |ui| {
            ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                ui.add_space(10.0);
                ui.label(RichText::new(i18n::tr(language, Text::Workspace)).small().color(palette.muted));
                if let Some(path) = self.active_path() {
                    ui.label(RichText::new("›").small().color(palette.muted));
                    ui.label(RichText::new(path.display().to_string()).small().color(palette.muted));
                } else if let Some(title) = self.active.and_then(|index| self.documents.get(index)).map(|document| document.title.as_str()) {
                    ui.label(RichText::new(i18n::shape_text(language, title)).small().color(palette.muted));
                }
            });
        });
        if let Some(notice) = self.notice {
            ui.add_space(4.0);
            ui.with_layout(language.layout(Align::Center), |ui| {
                ui.label(
                    RichText::new(i18n::tr(language, notice.text()))
                        .small()
                        .color(theme.palette().muted),
                );
            });
        }

        let Some(active) = self.active else {
            return;
        };
        let previous_search_range = self.search.current_range();
        self.search.refresh(&self.documents[active].text);
        let mut search_navigation_range = None;
        if self.search.visible {
            let changed = self.search.show(
                ui,
                &mut self.documents[active].text,
                theme.palette(),
                language,
            );
            if changed {
                self.documents[active].dirty = true;
                self.notice = None;
            }
            let current_range = self.search.current_range();
            if current_range != previous_search_range {
                search_navigation_range = current_range;
            }
        }
        let (search_query, case_sensitive) = if self.search.visible {
            self.search.query_state()
        } else {
            (String::new(), false)
        };
        let active_match = self.search.visible.then(|| self.search.current_match()).flatten();
        let document = &mut self.documents[active];
        let extension = document.extension.clone();
        let font_size = ui.style().text_styles[&TextStyle::Monospace].size;
        let font_id = FontId::new(font_size, FontFamily::Monospace);
        let line_count = document.text.split('\n').count().max(1);
        let line_height = ui.text_style_height(&TextStyle::Monospace);
        let (typed_character, enter_pressed, backspace_pressed) = ui.input(|input| {
            let typed = if input.modifiers.command {
                None
            } else {
                input.events.iter().find_map(|event| match event {
                    egui::Event::Text(text) => {
                        let mut chars = text.chars();
                        let character = chars.next()?;
                        chars.next().is_none().then_some(character)
                    }
                    _ => None,
                })
            };
            (
                typed,
                input.key_pressed(egui::Key::Enter),
                input.key_pressed(egui::Key::Backspace),
            )
        });
        let can_auto_edit = typed_character.is_some_and(is_pair_character)
            || enter_pressed
            || backspace_pressed;
        let before_auto_edit = can_auto_edit.then(|| document.text.clone());
        let dirty_before_auto_edit = document.dirty;
        let editor_id = Id::new(("terracode-editor-content", active));
        let previous_selection = egui::text_edit::TextEditState::load(ui.ctx(), editor_id)
            .and_then(|state| state.cursor.char_range())
            .map(|range| {
                let primary = range.primary.index;
                let secondary = range.secondary.index;
                primary.min(secondary)..primary.max(secondary)
            });

        let result = egui::ScrollArea::both()
            .id_salt("editor-document-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.with_layout(egui::Layout::left_to_right(Align::Min), |ui| {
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

                    let mut layouter = |ui: &egui::Ui, text: &str, wrap_width: f32| {
                        let matches = find_matches(text, &search_query, case_sensitive);
                        let current_match = active_match.filter(|index| *index < matches.len());
                        let job = theme.layout_job(
                            text,
                            extension.as_deref(),
                            font_id.clone(),
                            wrap_width,
                            &matches,
                            current_match,
                        );
                        ui.fonts(|fonts| fonts.layout_job(job))
                    };
                    egui::TextEdit::multiline(&mut document.text)
                        .id(editor_id)
                        .font(TextStyle::Monospace)
                        .desired_width(f32::INFINITY)
                        .desired_rows(line_count + 1)
                        .frame(false)
                        .layouter(&mut layouter)
                        .show(ui)
                })
                .inner
                }).inner
            });

        let output = result.inner;
        let mut cursor_index = output
            .cursor_range
            .as_ref()
            .map(|range| range.primary.ccursor.index);
        let collapsed_cursor = output.cursor_range.as_ref().and_then(|range| {
            (range.primary.ccursor.index == range.secondary.ccursor.index)
                .then_some(range.primary.ccursor.index)
        });
        let mut adjusted_cursor = None;
        let mut wrapped_selection = None;
        if output.response.has_focus() {
            if let Some(cursor) = collapsed_cursor {
                if let (Some(selection), Some(character)) =
                    (previous_selection.as_ref(), typed_character)
                {
                    if selection.start < selection.end {
                        if let Some(previous_text) = before_auto_edit.as_deref() {
                            wrapped_selection = wrap_selected_text(
                                &mut document.text,
                                previous_text,
                                cursor,
                                selection,
                                character,
                            );
                        }
                    }
                }
                if wrapped_selection.is_none() {
                    if backspace_pressed
                        && before_auto_edit.as_deref().is_some_and(|previous| {
                            delete_paired_opener(&mut document.text, previous, cursor)
                        })
                    {
                        adjusted_cursor = Some(cursor);
                    } else {
                        adjusted_cursor = apply_smart_edit(
                            &mut document.text,
                            cursor,
                            typed_character,
                            enter_pressed,
                        );
                    }
                }
            }
        }
        if output.response.changed() {
            document.dirty = true;
            self.notice = None;
        }
        if let Some(previous_text) = before_auto_edit {
            let content_changed = document.text != previous_text;
            document.dirty = dirty_before_auto_edit || content_changed;
            if content_changed {
                self.notice = None;
            }
        }
        if let Some(cursor) = adjusted_cursor {
            cursor_index = Some(cursor);
            let mut state = output.state.clone();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::one(
                egui::text::CCursor::new(cursor),
            )));
            state.store(ui.ctx(), output.response.id);
        }
        if let Some(range) = wrapped_selection {
            let mut state = output.state.clone();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                egui::text::CCursor::new(range.start),
                egui::text::CCursor::new(range.end),
            )));
            state.store(ui.ctx(), output.response.id);
            cursor_index = Some(range.end);
        }
        if let Some(range) = search_navigation_range {
            let start = document.text[..range.start].chars().count();
            let end = document.text[..range.end].chars().count();
            let mut state = output.state.clone();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                egui::text::CCursor::new(start),
                egui::text::CCursor::new(end),
            )));
            state.store(ui.ctx(), output.response.id);
            cursor_index = Some(end);
        }
        if let Some(char_index) = cursor_index {
            let prefix: String = document.text.chars().take(char_index).collect();
            document.cursor_line = prefix.matches('\n').count() + 1;
            document.cursor_column = prefix
                .rsplit('\n')
                .next()
                .map(|line| line.chars().count() + 1)
                .unwrap_or(1);
        }
    }

    fn show_tabs(&mut self, ui: &mut egui::Ui, palette: Palette, language: Language) {
        let mut activate = None;
        let mut close = None;
        let mut create = false;

        egui::Frame::new()
            .fill(palette.top_bar)
            .stroke(egui::Stroke::new(1.0_f32, palette.border))
            .inner_margin(egui::Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.set_min_height(28.0);
                ui.with_layout(language.layout(Align::Center), |ui| {
                        for (index, document) in self.documents.iter().enumerate() {
                            let selected = self.active == Some(index);
                            let base_title = if document.title.is_empty() {
                                i18n::tr(language, Text::Untitled).to_owned()
                            } else {
                                document.title.clone()
                            };
                            let title = if document.dirty {
                                format!("• {base_title}")
                            } else {
                                base_title
                            };
                            let response = ui
                                .with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                                    ui.selectable_label(
                                        selected,
                                        RichText::new(i18n::shape_text(language, &title)).color(if selected {
                                            palette.text
                                        } else {
                                            palette.muted
                                        }),
                                    )
                                })
                                .inner;
                            if response.clicked() {
                                activate = Some(index);
                            }
                            if ui.add_sized([22.0, 22.0], egui::Button::image(crate::icons::image("x", palette.muted, 13.0)))
                                .on_hover_text(i18n::tr(language, Text::CloseTab))
                                .clicked()
                            {
                                close = Some(index);
                            }
                        }
                        if ui.add_sized([24.0, 24.0], egui::Button::image(crate::icons::image("file-plus", palette.muted, 15.0)))
                            .on_hover_text(i18n::tr(language, Text::NewFileShortcut))
                            .clicked()
                        {
                            create = true;
                        }
                });
            });

        if let Some(index) = activate {
            self.active = Some(index);
        }
        if let Some(index) = close {
            if self.documents[index].dirty {
                self.notice = Some(Notice::SaveBeforeClose);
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

    pub fn active_language(&self, theme: &ThemeSystem, language: Language) -> String {
        let extension = self
            .active
            .and_then(|index| self.documents.get(index))
            .and_then(|document| document.extension.as_deref());
        theme.language_name(extension, language)
    }

    pub fn active_path(&self) -> Option<&Path> {
        self.active
            .and_then(|index| self.documents.get(index))
            .and_then(|document| document.path.as_deref())
    }
}

fn is_pair_character(character: char) -> bool {
    matches!(character, '(' | ')' | '[' | ']' | '{' | '}' | '"' | '\'')
}

fn apply_smart_edit(
    text: &mut String,
    cursor: usize,
    typed_character: Option<char>,
    enter_pressed: bool,
) -> Option<usize> {
    if let Some(character) = typed_character {
        let closing = match character {
            '(' => Some(')'), '[' => Some(']'), '{' => Some('}'), '"' => Some('"'), '\'' => Some('\''),
            _ => None,
        };
        if let Some(closing) = closing {
            if char_at(text, cursor.saturating_sub(1)) == Some(character) {
                if matches!(character, '"' | '\'') && char_at(text, cursor) == Some(closing) {
                    let previous_byte = char_to_byte(text, cursor.saturating_sub(1));
                    let current_byte = char_to_byte(text, cursor);
                    text.replace_range(previous_byte..current_byte, "");
                    return Some(cursor);
                }
                text.insert(char_to_byte(text, cursor), closing);
                return Some(cursor);
            }
        } else if matches!(character, ')' | ']' | '}')
            && char_at(text, cursor.saturating_sub(1)) == Some(character)
            && char_at(text, cursor) == Some(character)
        {
            if character == '}' {
                let indent_bytes = closing_brace_indent(text, cursor);
                if indent_bytes > 0 {
                    let byte_cursor = char_to_byte(text, cursor);
                    text.replace_range(byte_cursor - 1 - indent_bytes..byte_cursor, "");
                    return Some(cursor - indent_bytes - 1);
                }
            }
            let previous_byte = char_to_byte(text, cursor.saturating_sub(1));
            let current_byte = char_to_byte(text, cursor);
            text.replace_range(previous_byte..current_byte, "");
            return Some(cursor.saturating_sub(1));
        } else if character == '}' {
            let indent_bytes = closing_brace_indent(text, cursor);
            if indent_bytes > 0 {
                let byte_cursor = char_to_byte(text, cursor);
                text.replace_range(byte_cursor - 1 - indent_bytes..byte_cursor - 1, "");
                return Some(cursor - indent_bytes);
            }
        }
    }

    if enter_pressed && char_at(text, cursor.saturating_sub(1)) == Some('\n') {
        let byte_cursor = char_to_byte(text, cursor);
        let before_cursor = &text[..byte_cursor];
        let previous_line = before_cursor
            .split('\n')
            .rev()
            .nth(1)
            .unwrap_or_default();
        let base_indent: String = previous_line
            .chars()
            .take_while(|character| matches!(character, ' ' | '\t'))
            .collect();
        let trimmed = previous_line.trim_end();
        let has_extra_indent = trimmed.ends_with('{') || trimmed.ends_with(':');
        let mut indentation = base_indent;
        if has_extra_indent {
            if indentation.contains('\t') {
                indentation.push('\t');
            } else {
                indentation.push_str("    ");
            }
        }
        if !indentation.is_empty() {
            let added_chars = indentation.chars().count();
            text.insert_str(byte_cursor, &indentation);
            return Some(cursor + added_chars);
        }
    }
    None
}

fn wrap_selected_text(
    text: &mut String,
    previous_text: &str,
    cursor: usize,
    selection: &std::ops::Range<usize>,
    opening: char,
) -> Option<std::ops::Range<usize>> {
    let closing = match opening {
        '(' => ')', '[' => ']', '{' => '}', '"' | '\'' => opening,
        _ => return None,
    };
    if cursor != selection.start + 1 || char_at(text, selection.start) != Some(opening) {
        return None;
    }

    let selected: String = previous_text
        .chars()
        .skip(selection.start)
        .take(selection.end - selection.start)
        .collect();
    let selected_chars = selected.chars().count();
    if selected_chars != selection.end - selection.start {
        return None;
    }
    let wrapped = format!("{opening}{selected}{closing}");
    let start_byte = char_to_byte(text, selection.start);
    let end_byte = char_to_byte(text, selection.start + 1);
    text.replace_range(start_byte..end_byte, &wrapped);
    Some(selection.start + 1..selection.start + 1 + selected_chars)
}

fn delete_paired_opener(text: &mut String, previous_text: &str, cursor: usize) -> bool {
    let Some(opening) = char_at(previous_text, cursor) else {
        return false;
    };
    let closing = match opening {
        '(' => ')', '[' => ']', '{' => '}', '"' | '\'' => opening,
        _ => return false,
    };
    if char_at(previous_text, cursor + 1) != Some(closing) {
        return false;
    }

    let start = char_to_byte(previous_text, cursor);
    let end = char_to_byte(previous_text, cursor + 1);
    let mut expected = previous_text.to_owned();
    expected.replace_range(start..end, "");
    if expected != text.as_str() || char_at(text, cursor) != Some(closing) {
        return false;
    }

    let close_start = char_to_byte(text, cursor);
    let close_end = char_to_byte(text, cursor + 1);
    text.replace_range(close_start..close_end, "");
    true
}

fn closing_brace_indent(text: &str, cursor_after_brace: usize) -> usize {
    let byte_cursor = char_to_byte(text, cursor_after_brace);
    let line_start = text[..byte_cursor]
        .rfind('\n')
        .map_or(0, |byte_index| byte_index + 1);
    let line_prefix = &text[line_start..byte_cursor.saturating_sub(1)];
    if !line_prefix.chars().all(|character| matches!(character, ' ' | '\t')) {
        return 0;
    }
    let previous_line = text[..line_start.saturating_sub(1)]
        .rsplit('\n')
        .next()
        .unwrap_or_default()
        .trim_end();
    let indent_bytes = if line_prefix.ends_with('\t') {
        1
    } else if line_prefix.ends_with("    ") {
        4
    } else {
        0
    };
    if previous_line.ends_with('{') {
        indent_bytes
    } else {
        0
    }
}

fn char_at(text: &str, char_index: usize) -> Option<char> {
    text.chars().nth(char_index)
}

fn char_to_byte(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map_or(text.len(), |(byte_index, _)| byte_index)
}

#[cfg(test)]
mod tests {
    use super::{apply_smart_edit, delete_paired_opener, wrap_selected_text};

    #[test]
    fn paired_brackets_insert_and_skip_existing_closers() {
        let mut text = "(".to_owned();
        assert_eq!(apply_smart_edit(&mut text, 1, Some('('), false), Some(1));
        assert_eq!(text, "()");
        text.insert(1, ')');
        assert_eq!(apply_smart_edit(&mut text, 2, Some(')'), false), Some(1));
        assert_eq!(text, "()");

        let mut quotes = "\"".to_owned();
        assert_eq!(apply_smart_edit(&mut quotes, 1, Some('\"'), false), Some(1));
        quotes.insert(1, '\"');
        assert_eq!(apply_smart_edit(&mut quotes, 2, Some('\"'), false), Some(2));
        assert_eq!(quotes, "\"\"");
    }

    #[test]
    fn selected_text_is_wrapped_and_remains_selected_inside_brackets() {
        let previous = "value";
        let mut text = "(".to_owned();
        let range = wrap_selected_text(&mut text, previous, 1, &(0..5), '(').unwrap();
        assert_eq!(text, "(value)");
        assert_eq!(range, 1..6);

        let mut text = "[".to_owned();
        let range = wrap_selected_text(&mut text, previous, 1, &(0..5), '[').unwrap();
        assert_eq!(text, "[value]");
        assert_eq!(range, 1..6);

        let mut text = "{".to_owned();
        let range = wrap_selected_text(&mut text, previous, 1, &(0..5), '{').unwrap();
        assert_eq!(text, "{value}");
        assert_eq!(range, 1..6);
    }

    #[test]
    fn selected_text_is_wrapped_and_remains_selected_inside_quotes() {
        let previous = "مرحبا";
        let mut text = "\"".to_owned();
        let range = wrap_selected_text(&mut text, previous, 1, &(0..5), '\"').unwrap();
        assert_eq!(text, "\"مرحبا\"");
        assert_eq!(range, 1..6);

        let mut text = "'".to_owned();
        let range = wrap_selected_text(&mut text, previous, 1, &(0..5), '\'').unwrap();
        assert_eq!(text, "'مرحبا'");
        assert_eq!(range, 1..6);
    }

    #[test]
    fn backspace_removes_an_empty_pair_together() {
        let mut text = ")".to_owned();
        assert!(delete_paired_opener(&mut text, "()", 0));
        assert!(text.is_empty());
    }

    #[test]
    fn enter_indents_after_opening_brace_and_dedents_closing_brace() {
        let mut text = "fn main() {\n}".to_owned();
        let cursor = "fn main() {\n".chars().count();
        let cursor = apply_smart_edit(&mut text, cursor, None, true).unwrap();
        assert_eq!(text, "fn main() {\n    }");
        assert_eq!(cursor, "fn main() {\n    ".chars().count());
        text.insert(cursor, '}');
        let updated_cursor = apply_smart_edit(&mut text, cursor + 1, Some('}'), false).unwrap();
        assert_eq!(text, "fn main() {\n}");
        assert_eq!(updated_cursor, "fn main() {\n".chars().count());
    }
}
