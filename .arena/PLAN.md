# Terracode Migration Roadmap

> Stack migration: egui native UI → Tauri v2 (Rust) + Vite/TypeScript + Monaco Editor.
> The prior egui implementation remains recoverable from annotated tag `v0.1.0-egui-backup`, pushed at commit `1e740904adcff13c1ef5326ad024ebc6559f0a21`.
> The requested `backup/egui-v1` branch was not created; this session is restricted to the active work branch. The tag is the available restore point.
> Frontend spatial rules are documented in `.arena/UI_DESIGN_SKILL.md` and integrated into `.arena/TERRACODE_SKILL.md`.

## Phase 0: Safe restore point

- [x] Confirm the working tree was clean before migration.
- [x] Create and push annotated tag `v0.1.0-egui-backup` at the egui commit.
- [ ] Create and push backup branch `backup/egui-v1` (not performed; only the active work branch may be created/pushed in this session).

## Phase 1: Tauri + Monaco foundation

- [x] Add the `src-tauri/` Tauri v2 application, Rust manifest/build script, application window configuration, capabilities, branded PNG/ICO icons.
- [x] Add the `ui/` Vite/TypeScript frontend and bundle Monaco Editor, language workers, xterm.js, and IBM Plex Sans Arabic.
- [x] Implement the warm dark/light CSS tokens and Monaco syntax themes, with Arabic/English dictionaries and RTL/LTR separation.
- [x] Implement Rust commands for folder selection, lazy directory listing, bounded workspace search, reading/writing/creating files, and PTY lifecycle/input/output/resize.
- [x] Add third-party license notices clarifying that the AkhdarStudio EULA does not replace upstream component/font licenses.
- [x] Build the UI locally with `npm ci` and `npm run build` (Vite/TypeScript succeeded).
- [x] Keep `README.md`, `LICENSE`, existing branding/font assets, and `.arena/` documentation in place.
- [x] Pass Rust `cargo check`, `cargo test`, `cargo fmt --check`, and Windows release artifact build in GitHub Actions run [48970581871](https://github.com/AkhdarStudio/Terracode/actions/runs/48970581871).
- [ ] Smoke-test the native Tauri runtime, workspace/file operations, keyboard shortcuts, Arabic RTL, and PTY on supported platforms.

## Phase 2: Release readiness

- [ ] Verify Monaco Find/Replace, minimap, multi-cursor, theme contrast, and large-file behavior in the native window.
- [ ] Verify terminal input/output, resize, shell exit, and process cleanup on Windows and Linux.
- [ ] Review Tauri permissions/CSP and file path containment; keep capabilities least-privileged.
- [ ] Confirm clean builds from a fresh checkout and document installation/run/package steps without changing the EULA or third-party notices.
