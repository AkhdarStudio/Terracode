import * as monaco from 'monaco-editor/esm/vs/editor/editor.api';
import 'monaco-editor/esm/vs/basic-languages/rust/rust.contribution';
import 'monaco-editor/esm/vs/basic-languages/python/python.contribution';
import 'monaco-editor/esm/vs/basic-languages/markdown/markdown.contribution';
import 'monaco-editor/esm/vs/basic-languages/yaml/yaml.contribution';
import 'monaco-editor/esm/vs/basic-languages/shell/shell.contribution';
import 'monaco-editor/esm/vs/basic-languages/sql/sql.contribution';
import 'monaco-editor/esm/vs/basic-languages/xml/xml.contribution';
import 'monaco-editor/esm/vs/basic-languages/go/go.contribution';
import 'monaco-editor/esm/vs/basic-languages/java/java.contribution';
import 'monaco-editor/esm/vs/basic-languages/cpp/cpp.contribution';
import 'monaco-editor/esm/vs/basic-languages/csharp/csharp.contribution';
import 'monaco-editor/esm/vs/basic-languages/ini/ini.contribution';
import 'monaco-editor/esm/vs/language/json/monaco.contribution';
import 'monaco-editor/esm/vs/language/css/monaco.contribution';
import 'monaco-editor/esm/vs/language/html/monaco.contribution';
import 'monaco-editor/esm/vs/language/typescript/monaco.contribution';
import EditorWorker from 'monaco-editor/esm/vs/editor/editor.worker?worker';
import JsonWorker from 'monaco-editor/esm/vs/language/json/json.worker?worker';
import CssWorker from 'monaco-editor/esm/vs/language/css/css.worker?worker';
import HtmlWorker from 'monaco-editor/esm/vs/language/html/html.worker?worker';
import TsWorker from 'monaco-editor/esm/vs/language/typescript/ts.worker?worker';
import { Terminal } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import './styles.css';
import '@xterm/xterm/css/xterm.css';

interface MonacoWorkerEnvironment {
  getWorker: (_moduleId: string, label: string) => Worker;
}

(self as typeof self & { MonacoEnvironment: MonacoWorkerEnvironment }).MonacoEnvironment = {
  getWorker(_moduleId, label) {
    if (label === 'json') return new JsonWorker();
    if (label === 'css' || label === 'scss' || label === 'less') return new CssWorker();
    if (label === 'html' || label === 'handlebars' || label === 'razor') return new HtmlWorker();
    if (label === 'typescript' || label === 'javascript') return new TsWorker();
    return new EditorWorker();
  },
};

const messages = {
  en: {
    openFolder: 'Open folder', openWorkspace: 'Open a workspace', workspace: 'Workspace', noFolder: 'No folder open',
    explorer: 'Explorer', search: 'Search', openFiles: 'Open files', tools: 'Workspace tools', codeEditor: 'Code editor',
    searchWorkspace: 'Search workspace', ready: 'Ready', welcomeEyebrow: 'A calm space to build',
    welcomeTitle: 'Make room for good ideas.', welcomeCopy: 'Open a workspace to explore, edit, and search your files.',
    openFolderHint: 'to open a folder', terminal: 'Terminal', terminalIdle: 'Not running', newTerminal: 'New terminal',
    close: 'Close', plainText: 'Plain Text', noWorkspace: 'No workspace', refresh: 'Refresh',
    promptFile: 'New file name (relative to the workspace root):', folderCancelled: 'Folder selection cancelled.',
    folderOpened: 'Workspace opened.', noWorkspaceError: 'Open a workspace folder first.', fileCreated: 'File created.',
    fileSaved: 'File saved.', searchEmpty: 'Type to search in file contents.', noResults: 'No matching files or lines.',
    noFiles: 'This folder is empty.', loading: 'Loading…', terminalStarted: 'Terminal ready',
    closeUnsaved: 'This file has unsaved changes. Close it anyway?', searchPlaceholder: 'Search workspace',
    terminalError: 'Could not start terminal', fileError: 'Could not open file', genericError: 'Something went wrong',
  },
  ar: {
    openFolder: 'فتح مجلد', openWorkspace: 'افتح مساحة عمل', workspace: 'مساحة العمل', noFolder: 'لا يوجد مجلد مفتوح',
    explorer: 'المستكشف', search: 'بحث', openFiles: 'الملفات المفتوحة', tools: 'أدوات مساحة العمل', codeEditor: 'محرر الشيفرة',
    searchWorkspace: 'ابحث في مساحة العمل', ready: 'جاهز', welcomeEyebrow: 'مساحة هادئة للإنجاز',
    welcomeTitle: 'اترك مساحة للأفكار الجيدة.', welcomeCopy: 'افتح مساحة عمل لاستعراض ملفاتك وتحريرها والبحث فيها.',
    openFolderHint: 'لفتح مجلد', terminal: 'الطرفية', terminalIdle: 'غير مشغّلة', newTerminal: 'طرفية جديدة',
    close: 'إغلاق', plainText: 'نص عادي', noWorkspace: 'لا توجد مساحة عمل', refresh: 'تحديث',
    promptFile: 'اسم الملف الجديد (مسار نسبي من جذر مساحة العمل):', folderCancelled: 'تم إلغاء اختيار المجلد.',
    folderOpened: 'تم فتح مساحة العمل.', noWorkspaceError: 'افتح مجلد مساحة عمل أولاً.', fileCreated: 'تم إنشاء الملف.',
    fileSaved: 'تم حفظ الملف.', searchEmpty: 'اكتب للبحث في محتوى الملفات.', noResults: 'لم يتم العثور على ملفات أو أسطر مطابقة.',
    noFiles: 'هذا المجلد فارغ.', loading: 'جارٍ التحميل…', terminalStarted: 'الطرفية جاهزة',
    closeUnsaved: 'توجد تغييرات غير محفوظة. هل تريد إغلاق الملف؟', searchPlaceholder: 'ابحث في مساحة العمل',
    terminalError: 'تعذّر تشغيل الطرفية', fileError: 'تعذّر فتح الملف', genericError: 'حدث خطأ غير متوقع',
  },
} as const;

type Language = keyof typeof messages;
type MessageKey = keyof typeof messages.en;
type FileEntry = { path: string; name: string; isDirectory: boolean };
type WorkspaceInfo = { root: string; name: string };
type SearchMatch = { path: string; lineNumber: number; line: string };
type TerminalOutput = { sessionId: string; data: number[] };
type OpenDocument = { path: string; name: string; model: monaco.editor.ITextModel; dirty: boolean };

const $ = <T extends HTMLElement>(selector: string): T => {
  const element = document.querySelector<T>(selector);
  if (!element) throw new Error(`Missing app element: ${selector}`);
  return element;
};

const tree = $('#tree');
const tabs = $('#tabs');
const workspaceName = $('#workspace-name');
const welcome = $('#welcome');
const editorHost = $('#monaco-host');
const terminalPanel = $('#terminal-panel');
const terminalHost = $('#terminal-host');
const terminalStatus = $('#terminal-status');
const workspaceStatus = $('#workspace-status');
const fileLanguageStatus = $('#file-language');
const cursorStatus = $('#cursor-status');
const searchInput = $('#workspace-search') as HTMLInputElement;
const toastRegion = $('#toast-region');

let language: Language = localStorage.getItem('terracode-language') === 'ar' ? 'ar' : 'en';
let theme: 'dark' | 'light' = localStorage.getItem('terracode-theme') === 'light' ? 'light' : 'dark';
let workspace: WorkspaceInfo | null = null;
let openDocuments: OpenDocument[] = [];
let activePath: string | null = null;
let searchGeneration = 0;
let terminal: Terminal | null = null;
let fitAddon: FitAddon | null = null;
let terminalSessionId: string | null = null;
let stopTerminalListener: UnlistenFn | null = null;

monaco.editor.defineTheme('terracode-dark', {
  base: 'vs-dark', inherit: false,
  rules: [
    { token: '', foreground: 'F5EAD8' }, { token: 'comment', foreground: '7C8574', fontStyle: 'italic' },
    { token: 'keyword', foreground: 'DD7556' }, { token: 'keyword.control', foreground: 'DD7556' },
    { token: 'string', foreground: 'E0A96D' }, { token: 'string.escape', foreground: 'F0C58A' },
    { token: 'number', foreground: 'E0A96D' }, { token: 'type', foreground: 'DD7556' },
    { token: 'type.identifier', foreground: 'DD7556' }, { token: 'function', foreground: '9BB7D4' },
    { token: 'identifier', foreground: 'C3D0D9' }, { token: 'delimiter', foreground: 'F5EAD8' },
    { token: 'operator', foreground: 'F5EAD8' }, { token: 'constant', foreground: 'E0A96D' },
  ],
  colors: {
    'editor.background': '#221D1A', 'editor.foreground': '#F5EAD8', 'editorLineNumber.foreground': '#746960',
    'editorLineNumber.activeForeground': '#D6C5B0', 'editorCursor.foreground': '#DD7556',
    'editor.selectionBackground': '#5A382F', 'editor.inactiveSelectionBackground': '#42302B',
    'editor.lineHighlightBackground': '#29231F', 'editorIndentGuide.background1': '#332C28',
    'editorIndentGuide.activeBackground1': '#62564D', 'editorWidget.background': '#2A2421',
    'editorWidget.border': '#332C28', 'input.background': '#221D1A', 'input.border': '#332C28',
    'scrollbarSlider.background': '#8C807733', 'scrollbarSlider.hoverBackground': '#8C807755',
    'minimap.background': '#221D1A', 'focusBorder': '#DD7556',
  },
});
monaco.editor.defineTheme('terracode-light', {
  base: 'vs', inherit: false,
  rules: [
    { token: '', foreground: '221D1A' }, { token: 'comment', foreground: '5E6B54', fontStyle: 'italic' },
    { token: 'keyword', foreground: 'B84A27' }, { token: 'keyword.control', foreground: 'B84A27' },
    { token: 'string', foreground: '9E5B18' }, { token: 'string.escape', foreground: '83430F' },
    { token: 'number', foreground: '9E5B18' }, { token: 'type', foreground: 'B84A27' },
    { token: 'type.identifier', foreground: 'B84A27' }, { token: 'function', foreground: '2B547E' },
    { token: 'identifier', foreground: '2B547E' }, { token: 'delimiter', foreground: '221D1A' },
    { token: 'operator', foreground: '221D1A' }, { token: 'constant', foreground: '9E5B18' },
  ],
  colors: {
    'editor.background': '#FAF6F0', 'editor.foreground': '#221D1A', 'editorLineNumber.foreground': '#9B8C7D',
    'editorLineNumber.activeForeground': '#4D4036', 'editorCursor.foreground': '#B84A27',
    'editor.selectionBackground': '#EBC7B7', 'editor.inactiveSelectionBackground': '#EFE0D4',
    'editor.lineHighlightBackground': '#F5EEE6', 'editorIndentGuide.background1': '#DFD0BA',
    'editorIndentGuide.activeBackground1': '#B7A28A', 'editorWidget.background': '#EFE7D8',
    'editorWidget.border': '#DFD0BA', 'input.background': '#FAF6F0', 'input.border': '#DFD0BA',
    'scrollbarSlider.background': '#6E625933', 'scrollbarSlider.hoverBackground': '#6E625955',
    'minimap.background': '#FAF6F0', 'focusBorder': '#DD7556',
  },
});

const editor = monaco.editor.create(editorHost, {
  value: '', language: 'plaintext', theme: theme === 'dark' ? 'terracode-dark' : 'terracode-light',
  automaticLayout: true, fontFamily: '"IBM Plex Mono", "Cascadia Code", Consolas, monospace', fontSize: 13,
  lineHeight: 21, minimap: { enabled: true, scale: 1 }, scrollBeyondLastLine: false,
  smoothScrolling: true, cursorSmoothCaretAnimation: 'on', renderLineHighlight: 'gutter',
  padding: { top: 17, bottom: 24 }, roundedSelection: true, wordWrap: 'off',
  bracketPairColorization: { enabled: true }, guides: { bracketPairs: true, indentation: true },
  glyphMargin: false, folding: true, contextmenu: true, multiCursorModifier: 'alt',
  accessibilitySupport: 'auto', overviewRulerBorder: false,
});

editor.addAction({
  id: 'terracode-save', label: 'Save file', keybindings: [monaco.KeyMod.CtrlCmd | monaco.KeyCode.KeyS],
  run: async () => { await saveActiveDocument(); },
});
editor.onDidChangeModelContent(() => {
  const document = activeDocument();
  if (!document) return;
  document.dirty = true;
  renderTabs();
});
editor.onDidChangeCursorPosition(({ position }) => {
  cursorStatus.textContent = language === 'ar'
    ? `سطر ${position.lineNumber}، عمود ${position.column}`
    : `Ln ${position.lineNumber}, Col ${position.column}`;
});
editor.onDidChangeModel(() => updateLanguageStatus());

function text(key: MessageKey): string { return messages[language][key]; }

function applyLocalization(): void {
  document.documentElement.lang = language;
  document.documentElement.dir = language === 'ar' ? 'rtl' : 'ltr';
  document.title = 'Terracode';
  document.querySelectorAll<HTMLElement>('[data-i18n]').forEach((element) => {
    const key = element.dataset.i18n as MessageKey;
    element.textContent = text(key);
  });
  document.querySelectorAll<HTMLElement>('[data-i18n-title]').forEach((element) => {
    const key = element.dataset.i18nTitle as MessageKey;
    element.title = text(key);
  });
  document.querySelectorAll<HTMLElement>('[data-i18n-aria-label]').forEach((element) => {
    const key = element.dataset.i18nAriaLabel as MessageKey;
    element.setAttribute('aria-label', text(key));
  });
  document.querySelectorAll<HTMLInputElement>('[data-i18n-placeholder]').forEach((element) => {
    const key = element.dataset.i18nPlaceholder as MessageKey;
    element.placeholder = text(key);
  });
  $('#language-toggle').textContent = language === 'ar' ? 'EN' : 'عربي';
  $('#language-toggle').setAttribute('aria-label', language === 'ar' ? 'Switch to English' : 'التبديل إلى العربية');
  $('#open-folder').setAttribute('aria-label', text('openFolder'));
  $('#new-file').setAttribute('aria-label', language === 'ar' ? 'ملف جديد' : 'New file');
  $('#theme-toggle').setAttribute('aria-label', language === 'ar' ? 'تبديل المظهر' : 'Switch theme');
  $('#explorer-toggle').setAttribute('aria-label', text('explorer'));
  $('#search-toggle').setAttribute('aria-label', text('search'));
  $('#activity-terminal').setAttribute('aria-label', text('terminal'));
  searchInput.placeholder = text('searchPlaceholder');
  if (!workspace) workspaceName.textContent = text('noFolder');
  if (!terminalSessionId) terminalStatus.textContent = text('terminalIdle');
  updateLanguageStatus();
}

function showToast(message: string, error = false): void {
  const toast = document.createElement('div');
  toast.className = `toast${error ? ' is-error' : ''}`;
  toast.textContent = message;
  toastRegion.append(toast);
  window.setTimeout(() => toast.remove(), 3600);
}

function notifyError(error: unknown, fallback: MessageKey): void {
  const detail = error instanceof Error ? error.message : String(error);
  showToast(`${text(fallback)}: ${detail}`, true);
}

function activeDocument(): OpenDocument | undefined {
  return openDocuments.find((document) => document.path === activePath);
}

function extensionOf(path: string): string {
  return path.split(/[./\\]/).pop()?.toLowerCase() ?? '';
}

function languageOf(path: string): string {
  const extension = extensionOf(path);
  const map: Record<string, string> = {
    rs: 'rust', ts: 'typescript', tsx: 'typescript', js: 'javascript', jsx: 'javascript', mjs: 'javascript',
    cjs: 'javascript', json: 'json', jsonc: 'json', html: 'html', htm: 'html', css: 'css', scss: 'scss',
    less: 'less', md: 'markdown', mdx: 'markdown', py: 'python', toml: 'ini', yaml: 'yaml', yml: 'yaml',
    sh: 'shell', bash: 'shell', sql: 'sql', xml: 'xml', svg: 'xml', go: 'go', java: 'java',
    c: 'c', h: 'c', cpp: 'cpp', hpp: 'cpp', cs: 'csharp', php: 'php', rb: 'ruby',
  };
  return map[extension] ?? 'plaintext';
}

function updateLanguageStatus(): void {
  const document = activeDocument();
  fileLanguageStatus.textContent = document ? languageOf(document.path) : text('plainText');
  workspaceStatus.textContent = workspace?.name ?? text('noWorkspace');
}

function renderTabs(): void {
  tabs.replaceChildren();
  for (const openDocument of openDocuments) {
    const tab = window.document.createElement('div');
    tab.className = `file-tab${openDocument.path === activePath ? ' is-active' : ''}`;
    tab.setAttribute('role', 'tab');
    tab.setAttribute('aria-selected', String(openDocument.path === activePath));
    const title = window.document.createElement('span');
    title.className = 'tab-title';
    title.textContent = openDocument.name;
    title.title = openDocument.path;
    tab.append(title);
    if (openDocument.dirty) {
      const dirty = window.document.createElement('span');
      dirty.className = 'dirty-indicator';
      dirty.textContent = '•';
      dirty.setAttribute('aria-label', language === 'ar' ? 'تغييرات غير محفوظة' : 'Unsaved changes');
      tab.append(dirty);
    }
    const close = window.document.createElement('button');
    close.className = 'tab-close';
    close.type = 'button';
    close.textContent = '×';
    close.title = text('close');
    close.setAttribute('aria-label', `${text('close')} ${openDocument.name}`);
    close.addEventListener('click', (event) => {
      event.stopPropagation();
      closeDocument(openDocument.path);
    });
    tab.append(close);
    tab.addEventListener('click', () => activateDocument(openDocument.path));
    tabs.append(tab);
  }
}

function activateDocument(path: string): void {
  const document = openDocuments.find((item) => item.path === path);
  if (!document) return;
  activePath = path;
  editor.setModel(document.model);
  welcome.classList.add('is-hidden');
  editorHost.classList.add('is-visible');
  renderTabs();
  updateLanguageStatus();
}

async function openFile(path: string, name?: string): Promise<void> {
  const existing = openDocuments.find((document) => document.path === path);
  if (existing) { activateDocument(path); return; }
  try {
    const content = await invoke<string>('read_file', { path });
    const model = monaco.editor.createModel(content, languageOf(path), monaco.Uri.parse(`file:///${encodeURI(path.replaceAll('\\', '/'))}`));
    const document: OpenDocument = { path, name: name ?? path.split(/[\\/]/).pop() ?? path, model, dirty: false };
    openDocuments = [...openDocuments, document];
    activateDocument(path);
  } catch (error) {
    notifyError(error, 'fileError');
  }
}

function closeDocument(path: string): void {
  const document = openDocuments.find((item) => item.path === path);
  if (!document) return;
  if (document.dirty && !window.confirm(text('closeUnsaved'))) return;
  const wasActive = path === activePath;
  document.model.dispose();
  openDocuments = openDocuments.filter((item) => item.path !== path);
  if (wasActive) {
    const next = openDocuments.at(-1);
    activePath = next?.path ?? null;
    if (next) activateDocument(next.path);
    else {
      editor.setModel(null);
      editorHost.classList.remove('is-visible');
      welcome.classList.remove('is-hidden');
      updateLanguageStatus();
    }
  }
  renderTabs();
}

async function saveActiveDocument(): Promise<void> {
  const document = activeDocument();
  if (!document) return;
  try {
    await invoke('write_file', { path: document.path, content: document.model.getValue() });
    document.dirty = false;
    renderTabs();
    showToast(text('fileSaved'));
  } catch (error) {
    notifyError(error, 'genericError');
  }
}

async function openWorkspace(): Promise<void> {
  try {
    const result = await invoke<WorkspaceInfo | null>('open_folder');
    if (!result) return;
    workspace = result;
    workspaceName.textContent = workspace.name;
    workspaceName.title = workspace.root;
    searchInput.value = '';
    await refreshTree();
    workspaceStatus.textContent = workspace.name;
    showToast(text('folderOpened'));
  } catch (error) {
    notifyError(error, 'genericError');
  }
}

function renderEntries(entries: FileEntry[], parent: HTMLElement): void {
  parent.replaceChildren();
  if (entries.length === 0) {
    const empty = document.createElement('div');
    empty.className = 'tree-message';
    empty.textContent = text('noFiles');
    parent.append(empty);
    return;
  }
  for (const entry of entries) {
    const row = document.createElement('div');
    row.className = `tree-row${entry.path === activePath ? ' is-active' : ''}`;
    row.setAttribute('role', 'treeitem');
    row.setAttribute('aria-label', entry.name);
    row.setAttribute('aria-expanded', entry.isDirectory ? 'false' : '');
    const chevron = document.createElement('span');
    chevron.className = 'tree-chevron';
    chevron.textContent = entry.isDirectory ? '›' : '';
    const icon = document.createElement('span');
    icon.className = 'tree-icon';
    icon.textContent = entry.isDirectory ? '▱' : '·';
    const label = document.createElement('span');
    label.className = 'tree-name';
    label.textContent = entry.name;
    row.append(chevron, icon, label);
    parent.append(row);
    if (entry.isDirectory) {
      let expanded = false;
      let childContainer: HTMLDivElement | null = null;
      row.addEventListener('click', async () => {
        expanded = !expanded;
        row.setAttribute('aria-expanded', String(expanded));
        chevron.textContent = expanded ? '⌄' : '›';
        if (!expanded) { childContainer?.remove(); childContainer = null; return; }
        if (!childContainer) {
          childContainer = document.createElement('div');
          childContainer.className = 'tree-children';
          const loading = document.createElement('div');
          loading.className = 'tree-message';
          loading.textContent = text('loading');
          childContainer.append(loading);
          row.after(childContainer);
          try {
            const children = await invoke<FileEntry[]>('read_dir_lazy', { path: entry.path });
            if (expanded && childContainer.isConnected) renderEntries(children, childContainer);
          } catch (error) {
            notifyError(error, 'genericError');
            childContainer.remove();
            childContainer = null;
            expanded = false;
            row.setAttribute('aria-expanded', 'false');
            chevron.textContent = '›';
          }
        }
      });
    } else {
      row.addEventListener('click', () => { void openFile(entry.path, entry.name); });
    }
  }
}

async function refreshTree(): Promise<void> {
  if (!workspace) {
    tree.replaceChildren();
    return;
  }
  try {
    const entries = await invoke<FileEntry[]>('read_dir_lazy', { path: null });
    renderEntries(entries, tree);
  } catch (error) {
    tree.replaceChildren();
    notifyError(error, 'genericError');
  }
}

function renderSearchResults(results: SearchMatch[]): void {
  tree.replaceChildren();
  if (results.length === 0) {
    const empty = document.createElement('div');
    empty.className = 'tree-message';
    empty.textContent = text('noResults');
    tree.append(empty);
    return;
  }
  for (const result of results) {
    const button = document.createElement('button');
    button.className = 'search-result';
    button.type = 'button';
    const file = document.createElement('strong');
    file.textContent = `${result.path}:${result.lineNumber}`;
    const snippet = document.createElement('code');
    snippet.textContent = result.line;
    button.append(file, snippet);
    button.addEventListener('click', async () => {
      await openFile(result.path);
      const model = activeDocument()?.model;
      if (model) editor.revealLineInCenter(result.lineNumber);
    });
    tree.append(button);
  }
}

let searchTimer = 0;
searchInput.addEventListener('input', () => {
  window.clearTimeout(searchTimer);
  const query = searchInput.value.trim();
  if (!query) { searchGeneration++; void refreshTree(); return; }
  if (!workspace) {
    tree.replaceChildren();
    const message = document.createElement('div');
    message.className = 'tree-message';
    message.textContent = text('noWorkspaceError');
    tree.append(message);
    return;
  }
  searchTimer = window.setTimeout(async () => {
    const generation = ++searchGeneration;
    try {
      const results = await invoke<SearchMatch[]>('search_workspace', { query });
      if (generation === searchGeneration && searchInput.value.trim() === query) renderSearchResults(results);
    } catch (error) {
      notifyError(error, 'genericError');
    }
  }, 220);
});

async function createNewFile(): Promise<void> {
  if (!workspace) { showToast(text('noWorkspaceError'), true); return; }
  const path = window.prompt(text('promptFile'))?.trim();
  if (!path) return;
  try {
    await invoke('create_file', { path, content: '' });
    await refreshTree();
    await openFile(path, path.split(/[\\/]/).pop());
    showToast(text('fileCreated'));
  } catch (error) {
    notifyError(error, 'genericError');
  }
}

function applyTheme(): void {
  document.documentElement.classList.toggle('theme-light', theme === 'light');
  monaco.editor.setTheme(theme === 'dark' ? 'terracode-dark' : 'terracode-light');
  if (terminal) terminal.options.theme = terminalTheme();
  localStorage.setItem('terracode-theme', theme);
}

function terminalTheme(): Record<string, string> {
  return theme === 'dark'
    ? { background: '#191513', foreground: '#F5EAD8', cursor: '#DD7556', selectionBackground: '#5A382F', black: '#221D1A', red: '#DD7556', green: '#9CA77F', yellow: '#E0A96D', blue: '#9BB7D4', magenta: '#C39BB7', cyan: '#86B6B0', white: '#F5EAD8', brightBlack: '#8C8077', brightRed: '#E48769', brightGreen: '#B2BD96', brightYellow: '#F0C58A', brightBlue: '#B5CCE1', brightMagenta: '#D0AAC5', brightCyan: '#A5CBC5', brightWhite: '#FFF8EF' }
    : { background: '#F1E9DD', foreground: '#221D1A', cursor: '#B84A27', selectionBackground: '#EBC7B7', black: '#221D1A', red: '#B84A27', green: '#5E6B54', yellow: '#9E5B18', blue: '#2B547E', magenta: '#815D77', cyan: '#426F69', white: '#FAF6F0', brightBlack: '#6E6259', brightRed: '#C85E41', brightGreen: '#718263', brightYellow: '#AF6A20', brightBlue: '#3F6791', brightMagenta: '#96718C', brightCyan: '#56817B', brightWhite: '#FFFFFF' };
}

async function ensureTerminal(): Promise<void> {
  if (terminalSessionId || !workspace) return;
  if (!terminal) {
    terminal = new Terminal({
      cursorBlink: true, convertEol: true, scrollback: 3000, fontSize: 12,
      fontFamily: '"IBM Plex Mono", "Cascadia Mono", Consolas, monospace', theme: terminalTheme(),
      allowProposedApi: false,
    });
    fitAddon = new FitAddon();
    terminal.loadAddon(fitAddon);
    terminal.open(terminalHost);
    terminal.onData((data) => {
      if (!terminalSessionId) return;
      void invoke('write_terminal', { sessionId: terminalSessionId, data: [...new TextEncoder().encode(data)] })
        .catch((error: unknown) => notifyError(error, 'terminalError'));
    });
    terminal.onResize(({ cols, rows }) => {
      if (terminalSessionId) void invoke('resize_terminal', { sessionId: terminalSessionId, columns: cols, rows }).catch(() => undefined);
    });
  }
  fitAddon?.fit();
  try {
    stopTerminalListener?.();
    stopTerminalListener = await listen<TerminalOutput>('terminal-output', (event) => {
      if (event.payload.sessionId === terminalSessionId) terminal?.write(new Uint8Array(event.payload.data));
    });
    terminalSessionId = await invoke<string>('start_terminal', {
      columns: terminal.cols || 80,
      rows: terminal.rows || 24,
    });
    terminalStatus.textContent = text('terminalStarted');
    terminal.focus();
  } catch (error) {
    terminalSessionId = null;
    notifyError(error, 'terminalError');
  }
}

async function toggleTerminal(): Promise<void> {
  const opening = terminalPanel.classList.contains('is-hidden');
  terminalPanel.classList.toggle('is-hidden', !opening);
  if (opening) {
    await ensureTerminal();
    window.setTimeout(() => { fitAddon?.fit(); terminal?.focus(); }, 30);
  }
}

async function closeTerminal(): Promise<void> {
  terminalPanel.classList.add('is-hidden');
  if (terminalSessionId) {
    try { await invoke('close_terminal', { sessionId: terminalSessionId }); } catch { /* the session may have exited */ }
  }
  terminalSessionId = null;
  stopTerminalListener?.();
  stopTerminalListener = null;
  terminal?.clear();
  terminalStatus.textContent = text('terminalIdle');
}

$('#open-folder').addEventListener('click', () => { void openWorkspace(); });
$('#welcome-open-folder').addEventListener('click', () => { void openWorkspace(); });
$('#new-file').addEventListener('click', () => { void createNewFile(); });
$('#refresh-tree').addEventListener('click', () => { void refreshTree(); });
$('#language-toggle').addEventListener('click', () => {
  language = language === 'en' ? 'ar' : 'en';
  localStorage.setItem('terracode-language', language);
  applyLocalization();
});
$('#theme-toggle').addEventListener('click', () => {
  theme = theme === 'dark' ? 'light' : 'dark';
  applyTheme();
});
$('#terminal-toggle').addEventListener('click', () => { void toggleTerminal(); });
$('#activity-terminal').addEventListener('click', () => { void toggleTerminal(); });
$('#explorer-toggle').addEventListener('click', () => {
  const sidebar = $('#sidebar');
  const layout = $('.workspace-layout');
  const collapsed = sidebar.classList.toggle('is-collapsed');
  layout.classList.toggle('is-sidebar-collapsed', collapsed);
  $('#explorer-toggle').setAttribute('aria-expanded', String(!collapsed));
  $('#explorer-toggle').classList.toggle('is-active', !collapsed);
  $('#search-toggle').classList.remove('is-active');
  editor.layout();
});
$('#search-toggle').addEventListener('click', () => {
  const sidebar = $('#sidebar');
  sidebar.classList.remove('is-collapsed');
  $('.workspace-layout').classList.remove('is-sidebar-collapsed');
  $('#explorer-toggle').setAttribute('aria-expanded', 'true');
  $('#explorer-toggle').classList.add('is-active');
  $('#search-toggle').classList.add('is-active');
  searchInput.focus();
  editor.layout();
});
$('#terminal-close').addEventListener('click', () => { void closeTerminal(); });
$('#terminal-new').addEventListener('click', () => { void closeTerminal().then(() => { terminalPanel.classList.remove('is-hidden'); return ensureTerminal(); }); });

window.addEventListener('resize', () => fitAddon?.fit());
window.addEventListener('keydown', (event) => {
  const modifier = event.ctrlKey || event.metaKey;
  if (modifier && event.key.toLowerCase() === 'o') {
    event.preventDefault();
    void openWorkspace();
  } else if (modifier && event.key === '`') {
    event.preventDefault();
    void toggleTerminal();
  }
});

applyLocalization();
applyTheme();
renderTabs();
