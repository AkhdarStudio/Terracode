# Terracode — Project Skill & Design System

> **Status:** Authoritative product, visual-design, and implementation specification.  
> **Owner:** AkhdarStudio  
> **Applies to:** All future Terracode design, documentation, and Rust implementation work.

## 1. Product Vision & Identity

- **Product name:** Terracode
- **Publisher:** AkhdarStudio
- **Concept:** A native desktop code editor with a Rust backend on Tauri v2 and a modern web frontend powered by Monaco Editor. Its layout and productivity model take inspiration from VS Code, while its visual language is a warm, paper-like, minimalist interface inspired by the calm cream and dark-charcoal qualities of Claude's UI.
- **User promise:** Keep the editor responsive and focused, with familiar coding workflows and a comfortable visual environment for long sessions. Eye comfort is a design objective; do not claim medical prevention or treatment of eye strain.
- **Design principles:**
  1. **Native speed first.** Keep startup and interaction lightweight; avoid unnecessary background work and heavyweight UI layers.
  2. **Familiar, not cluttered.** Use a recognizable editor structure—workspace explorer, tabs, editing canvas, status bar, and optional terminal—without copying another product's branding.
  3. **Warm by default.** The default experience is Warm Dark Mode, using soft charcoal rather than black and cream rather than stark white.
  4. **Readable and predictable.** Maintain clear contrast, consistent spacing, stable keyboard shortcuts, and explicit unsaved/error states.
  5. **Functional before decorative.** Visual treatments must preserve editor usability, keyboard access, and legible code.

## 2. Official Brand Assets

Use the existing SVGs in `assets/branding/`; do not redraw, recolor, or substitute them without an explicit design decision.

| Path | Artwork and intended use |
| --- | --- |
| `assets/branding/brackets-logo-dark-terracotta.svg` | Dark charcoal `#221D1A` background with a terracotta `#DD7556` brackets icon. Suitable for dark surfaces where a contained mark is needed. |
| `assets/branding/brackets-logo-dark-transparent.svg` | Transparent background with a terracotta `#DD7556` icon. Suitable for headers and UI on dark surfaces. |
| `assets/branding/brackets-logo-light-cream.svg` | Terracotta `#DD7556` background with a warm cream `#F5EAD8` icon. Suitable for the Welcome screen and app icon. |
| `assets/branding/brackets-logo-light-transparent.svg` | Transparent background with a warm cream `#F5EAD8` icon. Suitable for headers and UI on dark surfaces. |

Use the transparent mark when the surrounding surface should remain visible. Choose the contained logo variant only when its built-in background is appropriate. Preserve aspect ratio and provide meaningful alternative text wherever the UI framework supports it.

## 3. Strict Color System

The hex values below are canonical. **Never drift, approximate, or silently replace them.** Use named theme tokens in implementation rather than scattering raw colors through widgets. Any additional color requires an explicit design-system update in this file before use.

### 3.1 Core Brand Triad

| Token | Name | Hex |
| --- | --- | --- |
| `terracotta` | Terracotta | `#DD7556` |
| `warm_cream` | Warm Cream | `#F5EAD8` |
| `warm_dark_charcoal` | Warm Dark Charcoal | `#221D1A` |

### 3.2 Warm Dark Mode (Default)

| UI token | Hex | Role |
| --- | --- | --- |
| Editor canvas | `#221D1A` | Main code-editing surface |
| Sidebar and panels | `#1B1715` | Explorer and persistent panel surfaces |
| Top bar and tab bar | `#161311` | Window chrome, toolbar, and editor tabs |
| Elevated cards and modals | `#2A2421` | Dialogs, menus, tooltips, and elevated surfaces |
| Subtle borders | `#332C28` | Low-emphasis dividers and outlines |
| Primary text | `#F5EAD8` | Main labels and readable code/UI content |
| Muted text | `#8C8077` | Secondary labels and inactive metadata |
| Accent | `#DD7556` | Focus, selection, active controls, and key highlights |

### 3.3 Warm Light Mode

| UI token | Hex | Role |
| --- | --- | --- |
| Editor canvas | `#FAF6F0` | Main code-editing surface |
| Sidebar and panels | `#F5EAD8` | Explorer and persistent panel surfaces |
| Top bar and tab bar | `#EDE0CC` | Window chrome, toolbar, and editor tabs |
| Elevated cards and modals | `#EFE7D8` | Dialogs, menus, tooltips, and elevated surfaces |
| Subtle borders | `#DFD0BA` | Low-emphasis dividers and outlines |
| Primary text | `#221D1A` | Main labels and readable code/UI content |
| Muted text | `#6E6259` | Secondary labels and inactive metadata |
| Accent | `#DD7556` | Focus, selection, active controls, and key highlights |

### 3.4 Warm Syntax Highlighting

| Syntax role | Light theme | Dark theme |
| --- | --- | --- |
| Keywords and types | Deep Terracotta `#B84A27` | Terracotta `#DD7556` |
| Strings | Rich Amber `#9E5B18` | Warm Amber `#E0A96D` |
| Functions and identifiers | Deep Slate Blue `#2B547E` | Soft Slate `#9BB7D4` |
| Comments | Muted Olive `#5E6B54` | Muted Olive `#7C8574` |
| Plain text and punctuation | Warm Dark Charcoal `#221D1A` | Warm Cream `#F5EAD8` |

Syntax colors must remain distinguishable from each theme's canvas and from one another. If contrast is inadequate in actual rendering, report the issue and propose a deliberate token revision here; do not introduce an undocumented substitute.

## 4. UI Geometry & Typography

- Follow `.arena/UI_DESIGN_SKILL.md` for IDE-specific spatial design: keep the code canvas dominant (at least 70% of the usable width), use a compact 36px unified tab/toolbar row, a 40px activity rail, 22px–24px explorer rows, and a 24px status bar. Do not add a duplicate branded title strip or decorative card framing.
- Use generous, consistent padding only where it protects a clear hierarchy; preserve screen space for code.
- Prefer ultra-subtle **1px** borders using the relevant theme's border token.
- Use soft rounded corners in the **6px–8px** range for buttons, tabs, inputs, and similar controls. Keep the system consistent across widgets.
- Keep panel and toolbar geometry aligned. Avoid gratuitous separators, shadows, gradients, or animation.
- Use clean monospace typography for source code and terminal output. UI labels may use a readable system sans-serif; keep sizing and hierarchy consistent.
- Preserve keyboard focus visibility and readable contrast in both themes. Do not communicate errors, selection, or state by color alone.

## 5. Tauri + Web Architecture

### 5.1 Runtime stack

- **Tauri v2 + Rust** in `src-tauri/` — native application lifecycle, safe workspace commands, OS dialogs, and PTY management.
- **Monaco Editor** in `ui/` — bundled editor engine with line numbers, minimap, multi-cursor editing, language-aware highlighting, and built-in Find/Replace (`Ctrl+F` / `Ctrl+H`). Keep the code editor strictly LTR in both UI languages.
- **Vite + TypeScript** — small frontend build pipeline; avoid unnecessary frameworks and runtime dependencies.
- **xterm.js + portable-pty** — terminal emulator in the UI, backed by a real native PTY session in Rust.
- **Tauri plugins** — `tauri-plugin-dialog` for native folder picking and `tauri-plugin-fs` where frontend file APIs are deliberately needed. Workspace reads/writes should go through validated Rust commands.

Keep crate and npm versions compatible and committed via lockfiles. Build the frontend before embedding it in the native binary. Linux CI must install Tauri's WebKit/GTK development dependencies; Windows CI must produce a release `.exe` using the system WebView2 runtime.

### 5.2 Boundaries and commands

- `src-tauri/src/main.rs` — Tauri builder, application state, IPC command registration, workspace file operations, search, and PTY session lifecycle.
- `src-tauri/tauri.conf.json` — window properties, embedded frontend, CSP, and official app icon.
- `src-tauri/capabilities/` — least-privilege permissions for the main window.
- `ui/src/main.ts` — bilingual UI composition, document tabs, Monaco lifecycle, native command calls, and terminal event wiring.
- `ui/src/styles.css` — brand tokens, light/dark mode, responsive layout, and RTL/LTR rules.
- `ui/index.html` — accessible semantic application shell and official brand marks.
- `ui/package.json` — frontend tooling and bundled runtime dependencies.

The Rust IPC surface includes `open_folder`, `read_dir_lazy`, `read_file`, `write_file`, `create_file`, `search_workspace`, and terminal start/write/resize/close commands. Resolve file paths only within the selected canonical workspace, avoid following workspace symlinks during search, and surface failures instead of panicking. PTY child processes must be terminated when their sessions close.

### 5.3 Arabic and English

Use localized dictionaries for every user-facing label, hint, accessibility name, and generated UI message. Set the application document's `lang` and `dir` to `en/ltr` or `ar/rtl`, use the bundled IBM Plex Sans Arabic font for Arabic UI, and keep Monaco and xterm explicitly LTR. Do not apply Arabic reshaping to Unicode text; rely on browser shaping and bidi support.

## 6. Engineering & Agent Rules

1. **Read this file and `.arena/UI_DESIGN_SKILL.md` before any Terracode UI task.** Treat them as the source of truth for identity, colors, architecture, and desktop spatial design.
2. Read `.arena/PLAN.md` alongside this skill. Keep it current: check off completed work as each phase progresses, and record blockers or scope changes rather than silently skipping them.
3. Work only in the current repository branch. Do not create Rust source files before the user authorizes implementation; planning/documentation work is separate from coding.
4. Make changes in small, reviewable increments. Run `npm ci` and `npm run build` for frontend changes, plus `cargo check --workspace --all-targets`, `cargo test --workspace`, and `cargo fmt --all --check` for Rust changes. If a toolchain or target platform is unavailable, state that plainly; never claim a check passed when it was not run.
5. Preserve user data and unsaved editor contents. File operations must handle errors visibly and avoid destructive defaults.
6. Keep UI behavior accessible: keyboard navigation, visible focus, useful labels, and sensible empty/error states.
7. Do not add colors outside the approved tokens without documenting and approving them here first.
8. Update the roadmap and relevant documentation whenever implementation or architectural decisions change.
9. **Never hardcode user-facing UI strings** outside the English/Arabic dictionaries in `ui/src/main.ts`; dynamic filenames, paths, and source-language identifiers remain data and must not be translated. Add both English and Arabic entries whenever a new UI string is introduced.

## 7. Licensing

Terracode's first-party source, name, and branding are source-available under the AkhdarStudio EULA in root `LICENSE`. The EULA is not an open-source license and governs Terracode first-party materials only. Third-party dependencies and fonts retain their separate upstream licenses; do not claim AkhdarStudio owns or relicenses them. Keep `THIRD-PARTY-NOTICES.md`, package/crate lockfiles, and the bundled font's OFL notice with applicable distributions.

## 8. Definition of Done (per phase)

A phase is complete only when planned behavior is implemented, its changes are reviewed against this specification, `npm run build` and the Rust workspace checks pass in CI, the Windows release artifact is produced when packaging changes, and `.arena/PLAN.md` accurately records verified work and remaining runtime/visual tests.
