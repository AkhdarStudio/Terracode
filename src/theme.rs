use std::io::Cursor;
use std::ops::Range;
use std::sync::Arc;

use eframe::egui::{self, Color32, FontFamily, FontId, Stroke, TextFormat, TextStyle};
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, Theme, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

use crate::i18n::{self, Language, Text};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    #[default]
    WarmDark,
    WarmLight,
}

impl ThemeMode {
    pub fn toggle(&mut self) {
        *self = match self {
            Self::WarmDark => Self::WarmLight,
            Self::WarmLight => Self::WarmDark,
        };
    }

    pub fn is_dark(self) -> bool {
        matches!(self, Self::WarmDark)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub canvas: Color32,
    pub panel: Color32,
    pub top_bar: Color32,
    pub elevated: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
}

impl Palette {
    pub const TERRACOTTA: Color32 = Color32::from_rgb(0xDD, 0x75, 0x56);
    pub const WARM_CREAM: Color32 = Color32::from_rgb(0xF5, 0xEA, 0xD8);
    pub const WARM_DARK_CHARCOAL: Color32 = Color32::from_rgb(0x22, 0x1D, 0x1A);

    pub const fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::WarmDark => Self {
                canvas: Self::WARM_DARK_CHARCOAL,
                panel: Color32::from_rgb(0x1B, 0x17, 0x15),
                top_bar: Color32::from_rgb(0x16, 0x13, 0x11),
                elevated: Color32::from_rgb(0x2A, 0x24, 0x21),
                border: Color32::from_rgb(0x33, 0x2C, 0x28),
                text: Self::WARM_CREAM,
                muted: Color32::from_rgb(0x8C, 0x80, 0x77),
                accent: Self::TERRACOTTA,
            },
            ThemeMode::WarmLight => Self {
                canvas: Color32::from_rgb(0xFA, 0xF6, 0xF0),
                panel: Self::WARM_CREAM,
                top_bar: Color32::from_rgb(0xED, 0xE0, 0xCC),
                elevated: Color32::from_rgb(0xEF, 0xE7, 0xD8),
                border: Color32::from_rgb(0xDF, 0xD0, 0xBA),
                text: Self::WARM_DARK_CHARCOAL,
                muted: Color32::from_rgb(0x6E, 0x62, 0x59),
                accent: Self::TERRACOTTA,
            },
        }
    }
}

/// Central theme and syntax-highlighting service shared by all UI modules.
pub struct ThemeSystem {
    pub mode: ThemeMode,
    syntax_set: SyntaxSet,
    dark_syntax_theme: Theme,
    light_syntax_theme: Theme,
}

impl Default for ThemeSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl ThemeSystem {
    pub fn new() -> Self {
        Self {
            mode: ThemeMode::WarmDark,
            syntax_set: SyntaxSet::load_defaults_newlines(),
            dark_syntax_theme: parse_theme(DARK_SYNTAX_THEME),
            light_syntax_theme: parse_theme(LIGHT_SYNTAX_THEME),
        }
    }

    pub fn palette(&self) -> Palette {
        Palette::for_mode(self.mode)
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let palette = self.palette();
        let mut visuals = if self.mode.is_dark() {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };

        visuals.override_text_color = Some(palette.text);
        visuals.panel_fill = palette.panel;
        visuals.window_fill = palette.elevated;
        visuals.extreme_bg_color = palette.canvas;
        visuals.faint_bg_color = palette.panel;
        visuals.code_bg_color = palette.elevated;
        visuals.hyperlink_color = palette.accent;
        visuals.selection.bg_fill = palette.accent.linear_multiply(0.35);
        visuals.selection.stroke = Stroke::new(1.0_f32, palette.accent);
        visuals.window_stroke = Stroke::new(1.0_f32, palette.border);

        let rounding = egui::CornerRadius::same(7);
        for widget in [
            &mut visuals.widgets.noninteractive,
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
            &mut visuals.widgets.open,
        ] {
            widget.corner_radius = rounding;
            widget.bg_stroke = Stroke::new(1.0_f32, palette.border);
            widget.fg_stroke = Stroke::new(1.0_f32, palette.text);
        }
        visuals.widgets.noninteractive.bg_fill = palette.panel;
        visuals.widgets.inactive.bg_fill = palette.elevated;
        visuals.widgets.inactive.weak_bg_fill = palette.elevated;
        visuals.widgets.hovered.bg_fill = palette.border;
        visuals.widgets.hovered.weak_bg_fill = palette.border;
        visuals.widgets.active.bg_fill = palette.accent;
        visuals.widgets.active.weak_bg_fill = palette.accent;
        visuals.widgets.open.bg_fill = palette.elevated;
        visuals.widgets.open.weak_bg_fill = palette.elevated;

        ctx.set_visuals(visuals);
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(14.0, FontFamily::Monospace),
        );
        ctx.set_style(Arc::new(style));
    }

    /// Builds a syntax-colored galley for the multiline editor.
    pub fn layout_job(
        &self,
        source: &str,
        extension: Option<&str>,
        font_id: FontId,
        wrap_width: f32,
        highlights: &[Range<usize>],
        current_match: Option<usize>,
    ) -> egui::text::LayoutJob {
        let syntax = extension
            .and_then(|ext| self.syntax_set.find_syntax_by_extension(ext))
            .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());
        let syntax_theme = if self.mode.is_dark() {
            &self.dark_syntax_theme
        } else {
            &self.light_syntax_theme
        };
        let mut highlighter = HighlightLines::new(syntax, syntax_theme);
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = wrap_width;
        let mut source_offset = 0;

        for line in LinesWithEndings::from(source) {
            match highlighter.highlight_line(line, &self.syntax_set) {
                Ok(ranges) => {
                    for (style, text) in ranges {
                        let color = Color32::from_rgb(
                            style.foreground.r,
                            style.foreground.g,
                            style.foreground.b,
                        );
                        let mut format = TextFormat::simple(font_id.clone(), color);
                        format.italics = style.font_style.contains(FontStyle::ITALIC);
                        append_highlighted(
                            &mut job,
                            text,
                            source_offset,
                            &format,
                            highlights,
                            current_match,
                        );
                        source_offset += text.len();
                    }
                }
                Err(_) => {
                    let format = TextFormat::simple(font_id.clone(), self.palette().text);
                    append_highlighted(
                        &mut job,
                        line,
                        source_offset,
                        &format,
                        highlights,
                        current_match,
                    );
                    source_offset += line.len();
                }
            }
        }
        job
    }

    pub fn language_name(&self, extension: Option<&str>, language: Language) -> String {
        extension
            .and_then(|ext| self.syntax_set.find_syntax_by_extension(ext))
            .map(|syntax| syntax.name.clone())
            .unwrap_or_else(|| i18n::tr(language, Text::PlainText).to_owned())
    }
}

fn append_highlighted(
    job: &mut egui::text::LayoutJob,
    text: &str,
    global_start: usize,
    base_format: &TextFormat,
    matches: &[Range<usize>],
    current_match: Option<usize>,
) {
    let global_end = global_start + text.len();
    let mut cursor = global_start;

    for (index, range) in matches.iter().enumerate() {
        if range.end <= cursor || range.start >= global_end {
            continue;
        }
        let plain_end = range.start.min(global_end);
        if plain_end > cursor {
            job.append(
                &text[cursor - global_start..plain_end - global_start],
                0.0,
                base_format.clone(),
            );
        }

        let highlight_start = cursor.max(range.start);
        let highlight_end = global_end.min(range.end);
        if highlight_end > highlight_start {
            let mut format = base_format.clone();
            let alpha = if current_match == Some(index) { 140 } else { 78 };
            format.background = Color32::from_rgba_unmultiplied(0xDD, 0x75, 0x56, alpha);
            job.append(
                &text[highlight_start - global_start..highlight_end - global_start],
                0.0,
                format,
            );
            cursor = highlight_end;
        }
        if cursor >= global_end {
            return;
        }
    }

    if cursor < global_end {
        job.append(
            &text[cursor - global_start..],
            0.0,
            base_format.clone(),
        );
    }
}

fn parse_theme(source: &str) -> Theme {
    let mut reader = Cursor::new(source.as_bytes());
    ThemeSet::load_from_reader(&mut reader).unwrap_or_else(|_| {
        ThemeSet::load_defaults()
            .themes
            .get("base16-ocean.dark")
            .expect("syntect's built-in fallback theme is available")
            .clone()
    })
}

const DARK_SYNTAX_THEME: &str = r##"
%YAML 1.2
---
name: Terracode Warm Dark
settings:
  - settings:
      background: "#221D1A"
      foreground: "#F5EAD8"
      caret: "#DD7556"
      selection: "#332C28"
  - scope: "comment"
    settings:
      foreground: "#7C8574"
      font_style: italic
  - scope: "keyword, storage, storage.type"
    settings:
      foreground: "#DD7556"
  - scope: "string, constant.character"
    settings:
      foreground: "#E0A96D"
  - scope: "entity.name.function, support.function, variable.function"
    settings:
      foreground: "#9BB7D4"
  - scope: "entity.name.type, support.type"
    settings:
      foreground: "#DD7556"
"##;

const LIGHT_SYNTAX_THEME: &str = r##"
%YAML 1.2
---
name: Terracode Warm Light
settings:
  - settings:
      background: "#FAF6F0"
      foreground: "#221D1A"
      caret: "#DD7556"
      selection: "#DFD0BA"
  - scope: "comment"
    settings:
      foreground: "#5E6B54"
      font_style: italic
  - scope: "keyword, storage, storage.type, entity.name.type, support.type"
    settings:
      foreground: "#B84A27"
  - scope: "string, constant.character"
    settings:
      foreground: "#9E5B18"
  - scope: "entity.name.function, support.function, variable.function, variable, entity.name"
    settings:
      foreground: "#2B547E"
  - scope: "punctuation, meta.delimiter"
    settings:
      foreground: "#221D1A"
"##;
