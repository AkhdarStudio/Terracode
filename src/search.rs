use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use eframe::egui::{self, Align2, Id, RichText, Vec2};

use crate::i18n::{self, Language, Text};
use crate::theme::Palette;

#[derive(Default)]
pub struct FindReplace {
    pub visible: bool,
    replace_visible: bool,
    query: String,
    replacement: String,
    case_sensitive: bool,
    matches: Vec<Range<usize>>,
    current: Option<usize>,
    focus_query: bool,
}

impl FindReplace {
    pub fn open_find(&mut self, replace: bool) {
        self.visible = true;
        self.replace_visible = replace;
        self.focus_query = true;
        self.current = None;
    }

    pub fn refresh(&mut self, source: &str) {
        self.recompute(source);
    }

    pub fn current_match(&self) -> Option<usize> {
        self.current
    }

    pub fn current_range(&self) -> Option<Range<usize>> {
        self.current.and_then(|index| self.matches.get(index)).cloned()
    }

    pub fn query_state(&self) -> (String, bool) {
        (self.query.clone(), self.case_sensitive)
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        source: &mut String,
        palette: Palette,
        language: Language,
    ) -> bool {
        if !self.visible {
            return false;
        }

        let mut previous = false;
        let mut next = false;
        let mut replace_one = false;
        let mut replace_all = false;
        let mut close = false;
        let mut text_changed = false;
        let mut query_changed = false;
        let mut case_changed = false;

        egui::Frame::new()
            .fill(palette.elevated)
            .stroke(egui::Stroke::new(1.0_f32, palette.border))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.with_layout(language.layout(egui::Align::Center), |ui| {
                    let query_response = ui.with_layout(
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| ui.add(
                            egui::TextEdit::singleline(&mut self.query)
                                .id(Id::new("terracode-find-query"))
                                .hint_text(i18n::tr(language, Text::FindHint))
                                .desired_width(220.0),
                        ),
                    ).inner;
                    if self.focus_query {
                        query_response.request_focus();
                        self.focus_query = false;
                    }
                    query_changed = query_response.changed();
                    if ui
                        .selectable_label(self.case_sensitive, i18n::tr(language, Text::MatchCaseToggle))
                        .on_hover_text(i18n::tr(language, Text::MatchCase))
                        .clicked()
                    {
                        self.case_sensitive = !self.case_sensitive;
                        case_changed = true;
                    }
                    if query_changed || case_changed {
                        self.recompute(source);
                    }

                    let count = self.matches.len();
                    let position = self.current.map_or(0, |index| index + 1);
                    ui.label(
                        RichText::new(i18n::match_count(language, position, count))
                            .small()
                            .color(palette.muted),
                    );
                    if self.query.is_empty() {
                        ui.label(
                            RichText::new(i18n::tr(language, Text::TypeToFind))
                                .small()
                                .color(palette.muted),
                        );
                    } else if count == 0 {
                        ui.label(
                            RichText::new(i18n::tr(language, Text::NoResults))
                                .small()
                                .color(palette.muted),
                        );
                    }
                    previous = ui.add_sized([24.0, 24.0], egui::Button::image(crate::icons::image("arrow-up", palette.muted, 14.0)))
                        .on_hover_text(i18n::tr(language, Text::PreviousMatch)).clicked();
                    next = ui.add_sized([24.0, 24.0], egui::Button::image(crate::icons::image("arrow-down", palette.muted, 14.0)))
                        .on_hover_text(i18n::tr(language, Text::NextMatch)).clicked();

                    if self.replace_visible {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.replacement)
                                    .id(Id::new("terracode-replace-value"))
                                    .hint_text(i18n::tr(language, Text::ReplaceHint))
                                    .desired_width(180.0),
                            );
                        });
                        replace_one = ui.button(i18n::tr(language, Text::ReplaceOne)).clicked();
                        replace_all = ui.button(i18n::tr(language, Text::ReplaceAll)).clicked();
                    }
                    close = ui.add_sized([24.0, 24.0], egui::Button::image(crate::icons::image("x", palette.muted, 14.0)))
                        .on_hover_text(i18n::tr(language, Text::CloseFind)).clicked();
                });
            });

        if previous {
            self.step_previous();
        }
        if next {
            self.step_next();
        }
        if replace_one {
            text_changed |= self.replace_current(source);
        }
        if replace_all {
            text_changed |= self.replace_all(source);
        }
        if text_changed {
            self.recompute(source);
        }
        if close || ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.visible = false;
        }
        text_changed
    }

    fn recompute(&mut self, source: &str) {
        self.matches = find_matches(source, &self.query, self.case_sensitive);
        self.current = match (self.matches.len(), self.current) {
            (0, _) => None,
            (_, Some(index)) => Some(index.min(self.matches.len() - 1)),
            (_, None) => Some(0),
        };
    }

    fn step_next(&mut self) {
        if !self.matches.is_empty() {
            self.current = Some(self.current.map_or(0, |index| (index + 1) % self.matches.len()));
        }
    }

    fn step_previous(&mut self) {
        if !self.matches.is_empty() {
            self.current = Some(self.current.map_or(self.matches.len() - 1, |index| {
                if index == 0 { self.matches.len() - 1 } else { index - 1 }
            }));
        }
    }

    fn replace_current(&mut self, source: &mut String) -> bool {
        let Some(range) = self.current.and_then(|index| self.matches.get(index)).cloned() else {
            return false;
        };
        if source.get(range.clone()) == Some(self.replacement.as_str()) {
            self.step_next();
            return false;
        }
        source.replace_range(range, &self.replacement);
        true
    }

    fn replace_all(&mut self, source: &mut String) -> bool {
        let mut changed = false;
        for range in self.matches.iter().rev() {
            if source.get(range.clone()) != Some(self.replacement.as_str()) {
                source.replace_range(range.clone(), &self.replacement);
                changed = true;
            }
        }
        changed
    }
}

pub(crate) fn find_matches(source: &str, query: &str, case_sensitive: bool) -> Vec<Range<usize>> {
    let query_chars: Vec<char> = query.chars().collect();
    let source_chars: Vec<(usize, char)> = source.char_indices().collect();
    if query_chars.is_empty() || query_chars.len() > source_chars.len() {
        return Vec::new();
    }

    let mut matches = Vec::new();
    let mut index = 0;
    while index + query_chars.len() <= source_chars.len() {
        let equal = source_chars[index..index + query_chars.len()]
            .iter()
            .map(|(_, character)| *character)
            .zip(query_chars.iter().copied())
            .all(|(left, right)| {
                if case_sensitive {
                    left == right
                } else {
                    left.to_lowercase().to_string() == right.to_lowercase().to_string()
                }
            });
        if equal {
            let start = source_chars[index].0;
            let end = source_chars
                .get(index + query_chars.len())
                .map_or(source.len(), |(byte_index, _)| *byte_index);
            matches.push(start..end);
            index += query_chars.len();
        } else {
            index += 1;
        }
    }
    matches
}

#[derive(Default)]
pub struct QuickFileSwitcher {
    open: bool,
    query: String,
    root: Option<PathBuf>,
    files: Vec<PathBuf>,
    results: Vec<(PathBuf, i64)>,
    selected: usize,
    loading: bool,
    receiver: Option<Receiver<Vec<PathBuf>>>,
    search_receiver: Option<Receiver<(String, Vec<(PathBuf, i64)>)>>,
    searching: bool,
    focus_query: bool,
}

impl QuickFileSwitcher {
    pub fn open(&mut self, root: Option<PathBuf>) {
        self.open = true;
        self.query.clear();
        self.results.clear();
        self.files.clear();
        self.selected = 0;
        self.root = root;
        self.focus_query = true;
        self.search_receiver = None;
        self.searching = false;

        if let Some(root) = self.root.clone() {
            let (sender, receiver) = mpsc::channel();
            self.receiver = Some(receiver);
            self.loading = true;
            thread::spawn(move || {
                let _ = sender.send(collect_files(&root, 20_000));
            });
        } else {
            self.receiver = None;
            self.loading = false;
        }
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        palette: Palette,
        language: Language,
    ) -> Option<PathBuf> {
        if !self.open {
            return None;
        }
        self.poll_files();
        self.poll_search();
        if self.loading || self.searching {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }

        let (escape, up, down, enter) = ctx.input(|input| {
            (
                input.key_pressed(egui::Key::Escape),
                input.key_pressed(egui::Key::ArrowUp),
                input.key_pressed(egui::Key::ArrowDown),
                input.key_pressed(egui::Key::Enter),
            )
        });
        if escape {
            self.open = false;
            return None;
        }
        if up && !self.results.is_empty() {
            self.selected = self.selected.saturating_sub(1);
        }
        if down && !self.results.is_empty() {
            self.selected = (self.selected + 1).min(self.results.len().saturating_sub(1).min(29));
        }
        if enter {
            if let Some((path, _)) = self.results.get(self.selected) {
                let path = path.clone();
                self.open = false;
                return Some(path);
            }
        }

        let mut chosen = None;
        egui::Window::new(i18n::tr(language, Text::QuickOpen))
            .id(Id::new("terracode-quick-file-switcher"))
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .collapsible(false)
            .resizable(false)
            .title_bar(false)
            .frame(
                egui::Frame::new()
                    .fill(palette.elevated)
                    .stroke(egui::Stroke::new(1.0_f32, palette.border))
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.with_layout(language.layout(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(i18n::tr(language, Text::QuickOpen))
                                .small()
                                .strong()
                                .color(palette.muted),
                        );
                    });
                    let response = ui
                        .with_layout(
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.query)
                                        .id(Id::new("terracode-quick-open-query"))
                                        .hint_text(i18n::tr(language, Text::SearchFiles))
                                        .desired_width(560.0),
                                )
                            },
                        )
                        .inner;
                    if self.focus_query {
                        response.request_focus();
                        self.focus_query = false;
                    }
                    if response.changed() {
                        self.selected = 0;
                        self.recompute_results();
                    }

                    if self.loading {
                        ui.with_layout(language.layout(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(i18n::tr(language, Text::IndexingWorkspace))
                                    .color(palette.muted),
                            );
                        });
                    } else if self.root.is_none() {
                        ui.with_layout(language.layout(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(i18n::tr(language, Text::OpenWorkspaceFirst))
                                    .color(palette.muted),
                            );
                        });
                    } else if self.results.is_empty() {
                        ui.with_layout(language.layout(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(i18n::tr(language, Text::NoMatchingFiles))
                                    .color(palette.muted),
                            );
                        });
                    } else {
                        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                            for (index, (path, _score)) in self.results.iter().take(30).enumerate() {
                                let is_selected = index == self.selected;
                                let label = self
                                    .root
                                    .as_deref()
                                    .and_then(|root| path.strip_prefix(root).ok())
                                    .unwrap_or(path);
                                let response = ui
                                    .with_layout(
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            ui.selectable_label(
                                                is_selected,
                                                i18n::shape_text(language, &label.display().to_string()),
                                            )
                                        },
                                    )
                                    .inner;
                                if response.clicked() {
                                    chosen = Some(path.clone());
                                }
                            }
                        });
                        ui.with_layout(language.layout(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(i18n::tr(language, Text::NavigateOpenClose))
                                    .small()
                                    .color(palette.muted),
                            );
                        });
                    }
                });
            });

        if let Some(path) = chosen {
            self.open = false;
            Some(path)
        } else {
            None
        }
    }

    fn poll_files(&mut self) {
        let Some(receiver) = self.receiver.as_ref() else {
            return;
        };
        match receiver.try_recv() {
            Ok(files) => {
                self.files = files;
                self.loading = false;
                self.receiver = None;
                self.recompute_results();
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.loading = false;
                self.receiver = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }

    fn poll_search(&mut self) {
        let Some(receiver) = self.search_receiver.as_ref() else {
            return;
        };
        match receiver.try_recv() {
            Ok((query, results)) => {
                if query == self.query {
                    self.results = results;
                    self.selected = self.selected.min(self.results.len().saturating_sub(1).min(29));
                }
                self.searching = false;
                self.search_receiver = None;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.searching = false;
                self.search_receiver = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }

    fn recompute_results(&mut self) {
        let files = self.files.clone();
        let root = self.root.clone();
        let query = self.query.clone();
        let (sender, receiver) = mpsc::channel();
        self.search_receiver = Some(receiver);
        self.searching = true;
        thread::spawn(move || {
            let mut results: Vec<_> = files
                .iter()
                .filter_map(|path| {
                    fuzzy_score(path, root.as_deref(), &query).map(|score| (path.clone(), score))
                })
                .collect();
            results.sort_by(|(path_a, score_a), (path_b, score_b)| {
                score_a.cmp(score_b).then_with(|| path_a.cmp(path_b))
            });
            let _ = sender.send((query, results));
        });
    }
}

fn collect_files(root: &Path, limit: usize) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            if files.len() >= limit {
                break;
            }
            let path = entry.path();
            let name = entry.file_name();
            if name == ".git" || name == "target" {
                continue;
            }
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                pending.push(path);
            } else if file_type.is_file() {
                files.push(path);
            }
        }
        if files.len() >= limit {
            break;
        }
    }
    files.sort();
    files
}

fn fuzzy_score(path: &Path, root: Option<&Path>, query: &str) -> Option<i64> {
    if query.is_empty() {
        return Some(0);
    }
    let display = root
        .and_then(|root| path.strip_prefix(root).ok())
        .unwrap_or(path)
        .to_string_lossy()
        .to_lowercase();
    let query = query.to_lowercase();
    let mut candidate = display.chars().enumerate();
    let mut last_index = None;
    let mut score = 0_i64;
    for wanted in query.chars() {
        let (index, _) = candidate.find(|(_, actual)| *actual == wanted)?;
        score += match last_index {
            Some(previous) if index == previous + 1 => 0,
            Some(previous) => (index - previous - 1) as i64 + 2,
            None => index as i64,
        };
        last_index = Some(index);
    }
    let name = path.file_name()?.to_string_lossy().to_lowercase();
    if name.starts_with(&query) {
        score -= 100;
    }
    score += (display.len() / 40) as i64;
    Some(score)
}

#[cfg(test)]
mod tests {
    use super::{collect_files, find_matches, fuzzy_score, FindReplace};
    use std::fs;
    use std::path::Path;

    #[test]
    fn find_matches_tracks_utf8_byte_ranges_and_case_sensitivity() {
        assert_eq!(find_matches("café Café", "Café", false), vec![0..5, 6..11]);
        assert_eq!(find_matches("café Café", "Café", true), vec![6..11]);
    }

    #[test]
    fn find_replace_navigates_and_handles_single_and_all_replacements() {
        let mut source = "cat cat".to_owned();
        let mut find = FindReplace {
            query: "cat".to_owned(),
            replacement: "dog".to_owned(),
            matches: find_matches(&source, "cat", false),
            current: Some(0),
            ..Default::default()
        };
        find.step_next();
        assert_eq!(find.current, Some(1));
        find.step_previous();
        assert_eq!(find.current, Some(0));
        assert!(find.replace_current(&mut source));
        assert_eq!(source, "dog cat");
        find.recompute(&source);
        assert!(find.replace_all(&mut source));
        assert_eq!(source, "dog dog");
    }

    #[test]
    fn fuzzy_score_prefers_filename_prefix_and_rejects_non_matches() {
        let prefix = fuzzy_score(Path::new("src/search.rs"), Some(Path::new(".")), "se");
        let scattered = fuzzy_score(Path::new("src/editor.rs"), Some(Path::new(".")), "se");
        assert!(prefix.is_some());
        assert!(scattered.is_some());
        assert!(prefix.unwrap() < scattered.unwrap());
        assert_eq!(fuzzy_score(Path::new("src/main.rs"), None, "xyz"), None);
    }

    #[test]
    fn file_index_skips_git_and_target_directories() {
        use std::time::{SystemTime, UNIX_EPOCH};

        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("terracode-index-{}-{stamp}", std::process::id()));
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::create_dir_all(root.join("target")).unwrap();
        fs::write(root.join("README.md"), "readme").unwrap();
        fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
        fs::write(root.join(".git/config"), "git").unwrap();
        fs::write(root.join("target/output"), "build").unwrap();

        let files = collect_files(&root, 100);
        assert!(files.contains(&root.join("README.md")));
        assert!(files.contains(&root.join("src/main.rs")));
        assert!(!files.iter().any(|path| path.starts_with(root.join(".git"))));
        assert!(!files.iter().any(|path| path.starts_with(root.join("target"))));
        fs::remove_dir_all(root).unwrap();
    }
}
