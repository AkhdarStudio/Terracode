# Terracode Engineering Roadmap

> Track implementation in phases. Check items only after they are implemented and verified; keep blocked work unchecked and note the blocker. Read `.arena/TERRACODE_SKILL.md` before starting each task.
>
> **Phase 1 progress:** Core source files are implemented and rustfmt-formatted. GitHub Actions run [48947244556](https://github.com/AkhdarStudio/Terracode/actions/runs/48947244556) passed `cargo check` and `cargo fmt --check` on commit `2338375`. The local sandbox still lacks `cargo`, `rustc`, and `rustfmt`; native launch and interactive/visual smoke tests remain pending, so Phase 1 is not fully complete.

## Phase 1: Core Foundation, Theme Engine & Basic Editor

### Project foundation
- [x] Create `Cargo.toml` with compatible stable versions of `eframe`, `egui`, `egui_extras` (including deliberate SVG/image support), `syntect`, and `rfd`; reserve `portable-pty` for Phase 3 unless an earlier, justified need appears.
- [x] Establish the native application entry point in `src/main.rs` and type-check it with the stable Rust toolchain in GitHub Actions.
- [ ] Launch the native window and verify it on a desktop runtime (not available in this sandbox).
- [x] Create `src/app.rs` for application state, lifecycle, and top-level layout composition.
- [x] Establish the Phase 1 module boundaries in `src/theme.rs`, `src/explorer.rs`, and `src/editor.rs`; reserve `src/search.rs` and `src/terminal.rs` for their planned phases.

### Theme engine and brand integration
- [x] Implement `src/theme.rs` with the full Warm Dark (default) and Warm Light token palettes from `.arena/TERRACODE_SKILL.md`.
- [x] Configure `egui::Visuals` for both modes, including 1px subtle borders, consistent 6px–8px corner radii, control states, readable text, and visible focus states.
- [x] Define a custom `syntect` theme using the approved light/dark warm syntax palettes for keywords/types, strings, functions/identifiers, and comments.
- [x] Add theme switching and ensure all panels and controls use centralized theme tokens rather than hard-coded UI colors.
- [x] Load and embed/reference the official SVG marks needed for the header and Welcome screen from `assets/branding/` using the `egui_extras` SVG loader; preserve aspect ratio and choose marks appropriate to each surface.
- [x] Wire the appropriate logo into the top header and the contained light logo into the Welcome screen.
- [ ] Visually verify logo readability against both themes (blocked: native app cannot be launched without a desktop runtime).

### Workspace explorer
- [x] Implement `src/explorer.rs` with native folder selection through `rfd` and a workspace root model.
- [x] Build a navigable file tree with expandable folders, selection feedback, and useful empty/error states.
- [x] Make directory traversal lazy-loading so folders are read only when expanded; handle inaccessible paths without crashing.
- [x] Open a selected file in the editor and prevent unsupported/binary files from being treated as editable text without warning.

### Editor, tabs, and status
- [x] Implement `src/editor.rs` with multiple open document tabs and a clear active-tab state.
- [x] Display line numbers and syntax highlighting while keeping source text readable and selection/cursor behavior correct.
- [x] Track document dirty state and show an unsaved dot (`•`) on modified tabs; clear it only after a successful save.
- [x] Implement `Ctrl+S` saving, including Save As for untitled documents, error feedback, and safe handling of file encoding/newline behavior.
- [x] Add a bottom status bar with current line/column (`Ln`, `Col`), encoding, and detected/selected language.
- [x] Wire explorer, editor, tab, status bar, header, and Welcome screen through `src/app.rs` without collapsing module boundaries.

### Phase gate
- [x] Run `cargo fmt --check` and `cargo check`; fix all errors and warnings introduced by this phase (GitHub Actions run `48947244556` passed both).
- [ ] Manually smoke-test launch, both themes, SVG rendering, folder selection, lazy expansion, opening files, tabs, dirty state, saving, and status updates.
- [ ] Review behavior and visual tokens against `.arena/TERRACODE_SKILL.md`, update this roadmap, and record any platform limitations.

## Phase 2: Productivity & Search

> Implementation and automated verification are complete on commit `1722bd3`; GitHub Actions run [48949838537](https://github.com/AkhdarStudio/Terracode/actions/runs/48949838537) passed `cargo check`, `cargo test`, and formatting. Native UI/visual smoke tests remain pending because this sandbox has no desktop runtime.

- [x] Implement in-file Find (`Ctrl+F`) in `src/search.rs`, including next/previous navigation, match count, and clear empty/no-match states; matcher/navigation tests pass in CI.
- [x] Add Replace (`Ctrl+H`) with replace-one and replace-all actions that preserve document dirty-state tracking; replacement logic and editor integration pass CI.
- [ ] Visually verify the terracotta match highlight remains legible in both themes and does not obscure the selection/caret (native UI smoke test pending).
- [x] Implement a Quick File Switcher (`Ctrl+P`) that fuzzy-searches workspace files and opens a selected result in a tab; fuzzy ranking and exclusion tests pass in CI.
- [x] Keep quick switching responsive by moving workspace traversal and fuzzy scoring off the UI thread.
- [x] Add editor auto-closing for paired brackets and quotes, including selection wrapping, backspace pair deletion, and skipping existing closing characters; unit tests pass in CI.
- [x] Wrap a non-empty selection with its matching bracket/quote pair and keep the selected text selected; tests cover `()`, `[]`, `{}`, `""`, and `''`.
- [x] Add smart indentation after `{`/`:` and dedent closing braces; unit tests pass in CI.
- [ ] Verify smart-indentation behavior remains predictable with paste and undo (interactive test pending).
- [x] Establish English/Arabic localization in `src/i18n.rs`, including the bundled Arabic font fallback, RTL localized bars/dialogs, and LTR code/path surfaces.
- [ ] Visually smoke-test Arabic glyph fallback, RTL layout, and LTR code/path behavior (native UI unavailable in this sandbox).
- [ ] Verify keyboard shortcuts do not conflict with native text editing or platform conventions (interactive test pending; discoverable labels/help are implemented).
- [x] Run `cargo fmt --check`, `cargo check`, and `cargo test`; GitHub Actions run `48949838537` passed all three.
- [ ] Smoke-test search, replace, switcher, bracket pairing, indentation, English/Arabic font fallback, and both themes before closing the phase.

## Phase 3: Integrated Terminal & Workspace Tools

- [ ] Design the terminal panel lifecycle, session model, resize behavior, and platform support before starting a PTY process.
- [ ] Implement `src/terminal.rs` using `portable-pty`; launch a shell safely, propagate resize/input/output, and terminate child processes cleanly when sessions close.
- [ ] Add a collapsible bottom Terminal panel toggled by `Ctrl+\``; ensure it coexists with the status bar and does not steal editor focus unexpectedly.
- [ ] Style terminal background, foreground, selection, and caret with Terracode's approved warm dark/light tokens; keep terminal text monospace.
- [ ] Handle PTY startup failures, missing shells, process exit, and unsupported platforms with user-visible messages instead of panics.
- [ ] Add global workspace text search (`Ctrl+Shift+F`) in the left sidebar, with file filters, match navigation, and useful result context.
- [ ] Keep workspace search cancellable and responsive; exclude generated/build directories such as `/target/` from default traversal.
- [ ] Run `cargo fmt --check` and `cargo check`; smoke-test terminal launch/input/resize/exit and workspace search before checking off the phase.

## Phase 4: Polish, Settings & Packaging

- [ ] Define a versioned settings model and persist user preferences safely (last opened folder, font size, active theme).
- [ ] Restore preferences on launch, validate stored values, and degrade gracefully if settings are missing, corrupt, or inaccessible.
- [ ] Add controls for font size and active theme; persist changes and verify the editor, explorer, dialogs, and terminal reflect them consistently.
- [ ] Bundle the custom window icon using the official brand assets; preserve correct platform-specific formats and test light/dark suitability.
- [ ] Review accessibility, keyboard-only navigation, contrast, focus visibility, empty states, error messages, and unsaved-change protection.
- [ ] Audit startup time, memory use, redraw behavior, and workspace responsiveness; optimize release profile only where measurements justify it.
- [ ] Document build/run/package steps and supported platforms; verify clean builds from a fresh checkout.
- [ ] Run `cargo fmt --check`, `cargo check`, relevant tests, and release builds for supported targets; record any unavailable targets or toolchain blockers.
- [ ] Final review against `.arena/TERRACODE_SKILL.md`; mark only verified tasks complete and document remaining work.
