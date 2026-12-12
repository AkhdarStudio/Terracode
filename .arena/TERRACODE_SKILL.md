# Terracode — Project Skill & Design System

> **Status:** Authoritative product, visual-design, and implementation specification.  
> **Owner:** AkhdarStudio  
> **Applies to:** All future Terracode design, documentation, and Rust implementation work.

## 1. Product Vision & Identity

- **Product name:** Terracode
- **Publisher:** AkhdarStudio
- **Concept:** A fast, lightweight, native desktop code editor built in Rust. Its layout and productivity model take inspiration from VS Code, while its visual language is a warm, paper-like, minimalist interface inspired by the calm cream and dark-charcoal qualities of Claude's UI.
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
| Keywords and types | Terracotta `#DD7556` | Terracotta `#DD7556` |
| Strings | Warm Amber `#C88A4B` | Warm Amber `#E0A96D` |
| Functions and identifiers | Soft Slate `#4A6B82` | Soft Slate `#9BB7D4` |
| Comments | Muted Olive `#7A8470` | Muted Olive `#7C8574` |

Syntax colors must remain distinguishable from each theme's canvas and from one another. If contrast is inadequate in actual rendering, report the issue and propose a deliberate token revision here; do not introduce an undocumented substitute.

## 4. UI Geometry & Typography

- Use generous, consistent padding; prioritize a calm hierarchy over dense chrome.
- Prefer ultra-subtle **1px** borders using the relevant theme's border token.
- Use soft rounded corners in the **6px–8px** range for buttons, tabs, inputs, and similar controls. Keep the system consistent across widgets.
- Keep panel and toolbar geometry aligned. Avoid gratuitous separators, shadows, gradients, or animation.
- Use clean monospace typography for source code and terminal output. UI labels may use a readable system sans-serif; keep sizing and hierarchy consistent.
- Preserve keyboard focus visibility and readable contrast in both themes. Do not communicate errors, selection, or state by color alone.

## 5. Rust Stack & Architecture

### 5.1 Required Crates

- `eframe` and `egui` — native application shell and immediate-mode UI.
- `egui_extras` — supplementary widgets and SVG/image support, with required features enabled deliberately.
- `syntect` — source syntax parsing and highlighting with Terracode's custom warm palettes.
- `rfd` — native file and folder dialogs.
- `portable-pty` — future integrated terminal backend; introduce and wire it in the terminal phase, not as a reason to block the initial editor.

Select mutually compatible crate versions when implementation begins. Prefer stable releases compatible with the installed Rust toolchain; validate actual feature names and platform constraints rather than guessing. Keep dependencies purposeful and document any addition or replacement.

### 5.2 Required Module Boundaries

Keep application responsibilities in these modules as the project grows:

- `src/main.rs` — process entry point and native application launch.
- `src/app.rs` — application state, top-level composition, lifecycle, and cross-panel coordination.
- `src/theme.rs` — canonical color tokens, light/dark visuals, syntax themes, and theme switching.
- `src/explorer.rs` — workspace tree, file selection, and lazy-loading behavior.
- `src/editor.rs` — open documents, tabs, editing, syntax presentation, dirty state, and save behavior.
- `src/search.rs` — in-file find/replace, quick file switching, and workspace text search UI/state.
- `src/i18n.rs` — supported languages, localized UI strings, formatting helpers, and language-specific layout/font support.
- `src/terminal.rs` — terminal panel and PTY integration, implemented in its planned phase.

Keep functions cohesive and module APIs explicit. Avoid placing all application logic in `main.rs` or `app.rs`. Add modules only when a clear responsibility justifies them; update the plan/spec when the architecture changes.

## 6. Engineering & Agent Rules

1. **Read this file before starting any Terracode task.** Treat it as the source of truth for identity, colors, architecture, and implementation constraints.
2. Read `.arena/PLAN.md` alongside this skill. Keep it current: check off completed work as each phase progresses, and record blockers or scope changes rather than silently skipping them.
3. Work in the current repository branch. Do not create Rust source files before the user authorizes implementation; planning/documentation work is separate from coding.
4. Make changes in small, reviewable increments. After each completed phase, run `cargo check` and resolve errors before marking that phase complete. If the Rust toolchain or target platform is unavailable, state that plainly; never claim a check passed when it was not run.
5. Preserve user data and unsaved editor contents. File operations must handle errors visibly and avoid destructive defaults.
6. Keep UI behavior accessible: keyboard navigation, visible focus, useful labels, and sensible empty/error states.
7. Do not add colors outside the approved tokens without documenting and approving them here first.
8. Update the roadmap and relevant documentation whenever implementation or architectural decisions change.
9. **Never hardcode user-facing UI strings** in widgets, buttons, tooltips, dialogs, or status bars. Every visible label, hint, accessibility/help string, and UI-generated status/error message must come from `src/i18n.rs`; dynamic filenames, paths, and source-language identifiers remain data and must not be translated. Add translations for both English and Arabic whenever a new UI string is introduced.

## 7. Licensing

Terracode is source-available under the AkhdarStudio End User License Agreement in the root `LICENSE` file; it is **not** licensed under Apache-2.0 or an open-source license. The EULA permits use of official AkhdarStudio releases for personal, educational, or commercial software development, and local source viewing/compilation for personal or educational use. Redistribution, public or private distribution of derivatives, and unauthorized use of the Terracode/AkhdarStudio names or branding are prohibited without prior written permission. The root `LICENSE` is the authoritative text; refer to it for the complete terms.

## 8. Definition of Done (per phase)

A phase is complete only when its planned behavior is implemented, its changes are reviewed for consistency with this specification, `cargo check` passes cleanly (or an unavailable toolchain is explicitly documented), and the corresponding checklist items in `.arena/PLAN.md` are updated.
