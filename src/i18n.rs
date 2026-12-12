use std::sync::Arc;

use eframe::egui::{self, Align, FontFamily, Layout};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    Arabic,
}

impl Language {
    pub fn toggle(&mut self) {
        *self = match self {
            Self::English => Self::Arabic,
            Self::Arabic => Self::English,
        };
    }

    pub fn is_rtl(self) -> bool {
        matches!(self, Self::Arabic)
    }

    pub fn layout(self, cross_align: Align) -> Layout {
        if self.is_rtl() {
            Layout::right_to_left(cross_align)
        } else {
            Layout::left_to_right(cross_align)
        }
    }
}

#[derive(Clone, Copy)]
pub enum Text {
    AppTitle,
    OpenFolder,
    NewFile,
    Save,
    SaveShortcut,
    WorkspacePath,
    FileSaved,
    Explorer,
    SourceControl,
    RunAndDebug,
    Extensions,
    Settings,
    Workspace,
    RefreshWorkspace,
    NoFolderOpened,
    ChooseFolder,
    WelcomeTitle,
    WelcomeSubtitle,
    LineColumn,
    Utf8,
    PlainText,
    ThemeLight,
    ThemeDark,
    SwitchLanguage,
    FindHint,
    ReplaceHint,
    MatchCase,
    MatchCaseToggle,
    PreviousMatch,
    NextMatch,
    CloseFind,
    ClosePanel,
    ReplaceOne,
    ReplaceAll,
    MatchCount,
    TypeToFind,
    NoResults,
    QuickOpen,
    CommandPaletteHint,
    GoToFileCommand,
    ShowRunCommands,
    SearchForText,
    OpenQuickChat,
    GoToSymbol,
    StartDebugging,
    RunTask,
    MoreCommands,
    GoToFileHotkey,
    ShowRunCommandsHotkey,
    SearchForTextHotkey,
    OpenQuickChatHotkey,
    GoToSymbolHotkey,
    StartDebuggingHotkey,
    RunTaskHotkey,
    MoreCommandsHotkey,
    Problems,
    Output,
    DebugConsole,
    Terminal,
    Ports,
    SearchFiles,
    IndexingWorkspace,
    OpenWorkspaceFirst,
    NavigateOpenClose,
    NoMatchingFiles,
    Untitled,
    NewFileShortcut,
    CloseTab,
    SaveBeforeClose,
    Saved,
    CouldNotOpen,
    BinaryFile,
    InvalidUtf8File,
    CouldNotSave,
    CouldNotReadFolder,
}

pub fn text(language: Language, key: Text) -> &'static str {
    use Language::{Arabic, English};
    use Text::*;

    match language {
        English => match key {
            AppTitle => "Terracode",
            OpenFolder => "Open Folder",
            NewFile => "New File",
            Save => "Save",
            SaveShortcut => "Save (Ctrl+S)",
            WorkspacePath => "Workspace: {path}",
            FileSaved => "File saved",
            Explorer => "EXPLORER",
            SourceControl => "Source Control",
            RunAndDebug => "Run and Debug",
            Extensions => "Extensions",
            Settings => "Settings",
            Workspace => "WORKSPACE",
            RefreshWorkspace => "Refresh workspace root",
            NoFolderOpened => "No folder opened",
            ChooseFolder => "Choose Folder…",
            WelcomeTitle => "Welcome to Terracode",
            WelcomeSubtitle => "A warm, focused space for your next idea.",
            LineColumn => "Ln {line}, Col {column}",
            Utf8 => "UTF-8",
            PlainText => "Plain Text",
            ThemeLight => "Light theme",
            ThemeDark => "Dark theme",
            SwitchLanguage => "Switch language",
            FindHint => "Find · Ctrl+F",
            ReplaceHint => "Replace · Ctrl+H",
            MatchCase => "Match case",
            MatchCaseToggle => "Aa",
            PreviousMatch => "Previous match",
            NextMatch => "Next match",
            CloseFind => "Close find",
            ClosePanel => "Close panel",
            ReplaceOne => "Replace",
            ReplaceAll => "Replace All",
            MatchCount => "{position} of {count}",
            TypeToFind => "Type to find",
            NoResults => "No results",
            QuickOpen => "QUICK OPEN",
            CommandPaletteHint => "Search files by name (append : to go to line or @ to go to symbol)",
            GoToFileCommand => "Go to File",
            ShowRunCommands => "Show and Run Commands",
            SearchForText => "Search for Text",
            OpenQuickChat => "Open Quick Chat",
            GoToSymbol => "Go to Symbol in Editor",
            StartDebugging => "Start Debugging",
            RunTask => "Run Task",
            MoreCommands => "More",
            GoToFileHotkey => "⌘  P",
            ShowRunCommandsHotkey => "⇧  ⌘  P",
            SearchForTextHotkey => "⇧  ⌘  F",
            OpenQuickChatHotkey => "⇧  ⌥  ⌘  L",
            GoToSymbolHotkey => "⇧  ⌘  O",
            StartDebuggingHotkey => "F5",
            RunTaskHotkey => "⌘  ⇧  B",
            MoreCommandsHotkey => "?",
            Problems => "PROBLEMS",
            Output => "OUTPUT",
            DebugConsole => "DEBUG CONSOLE",
            Terminal => "TERMINAL",
            Ports => "PORTS",
            SearchFiles => "Search files by name…",
            IndexingWorkspace => "Indexing workspace…",
            OpenWorkspaceFirst => "Open a workspace folder first.",
            NavigateOpenClose => "↑ ↓ to navigate · Enter to open · Esc to close",
            NoMatchingFiles => "No matching files.",
            Untitled => "untitled",
            NewFileShortcut => "New file (Ctrl+N)",
            CloseTab => "Close tab",
            SaveBeforeClose => "Save this file before closing its tab.",
            Saved => "Saved",
            CouldNotOpen => "Could not open {path}: {error}",
            BinaryFile => "{path} appears to be a binary file",
            InvalidUtf8File => "{path} is not valid UTF-8 text",
            CouldNotSave => "Could not save {path}: {error}",
            CouldNotReadFolder => "Unable to read folder: {error}",
        },
        Arabic => match key {
            AppTitle => "Terracode",
            OpenFolder => "فتح مجلد",
            NewFile => "ملف جديد",
            Save => "حفظ",
            SaveShortcut => "حفظ (Ctrl+S)",
            WorkspacePath => "مساحة العمل: {path}",
            FileSaved => "تم حفظ الملف",
            Explorer => "المستكشف",
            SourceControl => "التحكم بالمصدر",
            RunAndDebug => "التشغيل والتنقيح",
            Extensions => "الامتدادات",
            Settings => "الإعدادات",
            Workspace => "مساحة العمل",
            RefreshWorkspace => "تحديث جذر مساحة العمل",
            NoFolderOpened => "لم يُفتح أي مجلد",
            ChooseFolder => "اختر مجلدًا…",
            WelcomeTitle => "مرحبًا بك في Terracode",
            WelcomeSubtitle => "مساحة هادئة ودافئة لأفكارك القادمة.",
            LineColumn => "السطر {line}، العمود {column}",
            Utf8 => "UTF-8",
            PlainText => "نص عادي",
            ThemeLight => "المظهر الفاتح",
            ThemeDark => "المظهر الداكن",
            SwitchLanguage => "تغيير اللغة",
            FindHint => "بحث · Ctrl+F",
            ReplaceHint => "استبدال · Ctrl+H",
            MatchCase => "مطابقة حالة الأحرف",
            MatchCaseToggle => "Aa",
            PreviousMatch => "النتيجة السابقة",
            NextMatch => "النتيجة التالية",
            CloseFind => "إغلاق البحث",
            ClosePanel => "إغلاق اللوحة",
            ReplaceOne => "استبدال",
            ReplaceAll => "استبدال الكل",
            MatchCount => "{position} من {count}",
            TypeToFind => "اكتب للبحث",
            NoResults => "لا توجد نتائج",
            QuickOpen => "فتح سريع",
            CommandPaletteHint => "ابحث عن ملف؛ أضف : للانتقال إلى سطر أو @ للبحث عن رمز",
            GoToFileCommand => "الانتقال إلى ملف",
            ShowRunCommands => "عرض الأوامر وتشغيلها",
            SearchForText => "البحث عن نص",
            OpenQuickChat => "فتح محادثة سريعة",
            GoToSymbol => "الانتقال إلى رمز في المحرر",
            StartDebugging => "بدء التنقيح",
            RunTask => "تشغيل مهمة",
            MoreCommands => "المزيد",
            GoToFileHotkey => "⌘  P",
            ShowRunCommandsHotkey => "⇧  ⌘  P",
            SearchForTextHotkey => "⇧  ⌘  F",
            OpenQuickChatHotkey => "⇧  ⌥  ⌘  L",
            GoToSymbolHotkey => "⇧  ⌘  O",
            StartDebuggingHotkey => "F5",
            RunTaskHotkey => "⌘  ⇧  B",
            MoreCommandsHotkey => "?",
            Problems => "المشكلات",
            Output => "المخرجات",
            DebugConsole => "وحدة التنقيح",
            Terminal => "الطرفية",
            Ports => "المنافذ",
            SearchFiles => "ابحث عن ملف باسمه…",
            IndexingWorkspace => "جارٍ فهرسة مساحة العمل…",
            OpenWorkspaceFirst => "افتح مجلد مساحة عمل أولًا.",
            NavigateOpenClose => "↑ ↓ للتنقل · Enter للفتح · Esc للإغلاق",
            NoMatchingFiles => "لا توجد ملفات مطابقة.",
            Untitled => "بلا عنوان",
            NewFileShortcut => "ملف جديد (Ctrl+N)",
            CloseTab => "إغلاق علامة التبويب",
            SaveBeforeClose => "احفظ الملف قبل إغلاق علامة التبويب.",
            Saved => "تم الحفظ",
            CouldNotOpen => "تعذّر فتح {path}: {error}",
            BinaryFile => "يبدو أن {path} ملف ثنائي",
            InvalidUtf8File => "الملف {path} ليس نصًا صالحًا بترميز UTF-8",
            CouldNotSave => "تعذّر حفظ {path}: {error}",
            CouldNotReadFolder => "تعذّرت قراءة المجلد: {error}",
        },
    }
}

/// Shape Arabic presentation forms and reorder bidirectional text for egui's LTR text renderer.
/// The logical source text is never modified; only UI labels use this presentation string.
pub fn shape_text(_language: Language, value: &str) -> String {
    if !autonomo_arabic_reshaper::contains_arabic_letters(value) {
        return value.to_owned();
    }

    value
        .split_inclusive('\n')
        .map(|line| {
            let (content, newline) = line.strip_suffix('\n').map_or((line, ""), |s| (s, "\n"));
            let shaped = autonomo_arabic_reshaper::apply_arabic_shaping(content);
            let bidi = unicode_bidi::BidiInfo::new(&shaped, None);
            let mut visual = String::with_capacity(shaped.len());
            for paragraph in &bidi.paragraphs {
                visual.push_str(&bidi.reorder_line(paragraph, paragraph.range.clone()));
            }
            visual.push_str(newline);
            visual
        })
        .collect()
}

/// Translate and shape a UI label before rendering.
pub fn tr(language: Language, key: Text) -> String {
    shape_text(language, text(language, key))
}

pub fn format(language: Language, key: Text, values: &[(&str, &str)]) -> String {
    let rendered = values
        .iter()
        .fold(text(language, key).to_owned(), |message, (name, value)| {
            let value = if language.is_rtl() {
                format!("\u{202A}{value}\u{202C}")
            } else {
                (*value).to_owned()
            };
            message.replace(&format!("{{{name}}}"), &value)
        });
    shape_text(language, &rendered)
}

pub fn install_fonts(ctx: &egui::Context) {
    const ARABIC_FONT: &[u8] = include_bytes!("../assets/fonts/IBMPlexSansArabic-Regular.ttf");

    let mut fonts = egui::FontDefinitions::default();
    let font_name = "terracode_plex_arabic".to_owned();
    fonts.font_data.insert(
        font_name.clone(),
        Arc::new(egui::FontData::from_static(ARABIC_FONT)),
    );
    if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
        family.push(font_name.clone());
    }
    if let Some(family) = fonts.families.get_mut(&FontFamily::Monospace) {
        family.push(font_name);
    }
    ctx.set_fonts(fonts);
}

pub fn line_column(language: Language, line: usize, column: usize) -> String {
    format(
        language,
        Text::LineColumn,
        &[("line", &line.to_string()), ("column", &column.to_string())],
    )
}

pub fn match_count(language: Language, position: usize, count: usize) -> String {
    format(
        language,
        Text::MatchCount,
        &[("position", &position.to_string()), ("count", &count.to_string())],
    )
}


#[cfg(test)]
mod tests {
    use super::{format, shape_text, text, Language, Text};

    #[test]
    fn english_is_the_default_and_language_can_toggle() {
        let mut language = Language::default();
        assert_eq!(language, Language::English);
        language.toggle();
        assert_eq!(language, Language::Arabic);
        assert!(language.is_rtl());
        language.toggle();
        assert_eq!(language, Language::English);
        assert!(!language.is_rtl());
    }

    #[test]
    fn translations_interpolate_dynamic_values() {
        let formatted = format(Language::Arabic, Text::WorkspacePath, &[("path", "/tmp/project")]);
        assert!(formatted.contains("/tmp/project"));
        assert!(formatted.chars().any(|character| ('\u{FE70}'..='\u{FEFF}').contains(&character)));
        assert_eq!(text(Language::Arabic, Text::OpenFolder), "فتح مجلد");
    }

    #[test]
    fn shaping_keeps_ltr_paths_in_mixed_arabic_text_readable() {
        let mixed = shape_text(Language::Arabic, "افتح src/main.rs الآن");
        assert!(mixed.contains("src/main.rs"));
        assert!(mixed.chars().any(|character| ('\u{FE70}'..='\u{FEFF}').contains(&character)));
        assert_eq!(shape_text(Language::English, "src/main.rs"), "src/main.rs");
    }
}
