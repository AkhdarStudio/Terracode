---
name: terracode-frontend-design
description: Guidance for distinctive, intentional, high-density desktop UI design when building or reshaping Terracode (Tauri v2 + Monaco code editor). Helps with aesthetic direction, spatial hierarchy, typography, and making choices that don't read as generic wireframes.
---

# Terracode Frontend Design

Approach this as the design lead at a product studio known for crafting high-craft, native desktop developer tools (inspired by Zed and Cursor). The user has already rejected layouts that felt like loose web wireframes or generic templates, and needs a sharp, intentional desktop IDE: make deliberate, opinionated choices about surface elevation, typography, contrast, and spatial density that are specific to a code editor.

## Ground your designs in the subject matter

Terracode is a native desktop code editor built with Tauri v2 and Monaco. Every design decision must serve a developer's primary job: reading, writing, and navigating code with zero friction and maximum screen real estate. Build with real IDE constraints throughout—never treat the application like a marketing webpage, dashboard, or SaaS-card grid.

## Design principles

In a desktop code editor, the code canvas is the primary workspace. Open with the code editor dominating at least 70% of the viewport, surrounded by quiet, disciplined chrome. Never waste vertical or horizontal pixels on decorative headers, outer margins, or padded containers.

### Typography

Typography carries the clarity of the tool. Use two clearly distinct families:

- **UI sans-serif** (such as `Inter` or `IBM Plex Sans Arabic`) for the sidebar, tabs, and menus.
- **Monospace** (such as `JetBrains Mono` or `Fira Code`) for the editor canvas, breadcrumbs, line numbers, and status bar.

Choose your type scale deliberately with high legibility:

- Keep UI navigation labels compact (`12px` to `13px`) with intentional weights.
- Ensure Monaco syntax highlighting and editor text have sharp, high-contrast legibility against the editor background—never washed-out or low-contrast.

### Anti-patterns

Avoid these default AI-generated UI treatments; they are the commonest tells of a generic prototype:

- Duplicating the OS window title bar with an inner application header bar below it.
- Using tracked-out ALL-CAPS labels for panels (use `Explorer` instead of `EXPLORER`).
- Wrapping panels in rounded cards with drop shadows or outer margins.
- Bloated vertical line-heights (`32px+`) in the file explorer tree that make it look like a webpage list.

### Structure

Visual structure is information. Structural devices like `1px` hairline borders, subtle surface brightness shifts (`3%–5%` elevation differences), and `1px` vertical indent guides encode panel hierarchy cleanly without visual noise.

### Motion

Use motion sparingly and deliberately. Only animate direct user actions (such as smoothly collapsing a sidebar or sliding open the bottom terminal drawer) with fast, crisp transitions (`120ms–150ms`). Avoid decorative hover elevations or page-load animations.

## Process: plan, review against the brief, build, critique

For calibration, AI-generated code editors right now cluster around some poor defaults:

1. **Double Headers:** Rendering an inner title bar containing the app name right below the OS window frame, wasting precious vertical space.
2. **Loose Wireframe Trees:** Excessive vertical padding between file rows, misaligned folder chevrons, and floating icons with no visual alignment grid.
3. **Unmerged Chrome:** Floating tab bars with harsh borders, unaligned close buttons (`×`), and clipped breadcrumb bars (`src > file.ts`).
4. **Low-Contrast Syntax:** Pale, washed-out code colors against light/cream backgrounds that strain the eyes.
5. **Cluttered Toolbars:** Exposing every secondary icon permanently instead of hiding them until hover.

Work in two passes.

### Pass 1: Plan

First, brainstorm a short design plan based on Terracode's IDE requirements: create a compact token system with color, type, layout, and principles.

- **Color:** Define the core base palette as 4–6 named hex values (editor canvas, sidebar surface, active/inactive tab surfaces, `1px` hairline border, muted UI text, and high-contrast syntax/primary accent).
- **Type:** Specify the UI sans-serif and Monospace typefaces, exact pixel sizes (`12px` UI, `13px–14px` code), and line heights (`22px–24px` for tree rows).
- **Layout:** Define the spatial geometry using exact pixel dimensions and an ASCII wireframe to verify alignment before coding:

  ```text
  +-------------------------------------------------------------------+
  | [Side] [Tab: extension.ts  • ×] [+]             [Layout Toggles]  | <- 36px Unified Top Bar
  +----+--------------+-----------------------------------------------+
  |    | Explorer ... | src > extension.ts                            | <- 24px Breadcrumbs
  | 40 | v project    |-----------------------------------------------|
  | px |   > src      |  1  import * as vscode from 'vscode';         |
  |    |     file.ts  |  2  export function activate() {              | <- High-Contrast
  | Bar|              |  3    // Sharp, legible Monaco editor         |    Monaco Canvas
  |    |   (24px row  |  4  }                                         |
  | [*]|    height)   |                                               |
  +----+--------------+-----------------------------------------------+
  | Ln 1, Col 1   UTF-8   TypeScript                      Terracode   | <- 24px Status Bar
  +-------------------------------------------------------------------+
  ```

- **Principles:** State the exact spatial rules for this pass:
  - Merge window chrome/tabs into a single `36px` top bar with `12px` horizontal tab padding.
  - Restrict the far-left activity bar to `40px–42px` width with `18px` icons (`1.5px` stroke) and `12px` bottom padding above the status bar.
  - Enforce `22px–24px` row height and `12px` per-level indentation in the file tree with `14px` icons.
  - Dock the AI assistant panel on the right (`320px–380px` resizable/collapsible) with a clean bottom-pinned input box, toggled from the top-right toolbar (`8px` icon gaps).

### Pass 2: Review and build

Then review that plan against the IDE brief before building: if any part of it introduces unnecessary padding, duplicate bars, or low-contrast colors — revise that part first. Only after confirming the spatial precision of your design plan should you write the code.

When writing CSS/styles, keep selector specificities clean and predictable so layout heights (`36px` top bar, `24px` tree rows, `24px` status bar) never bloat or cancel each other out.

## Restraint and self-critique

Spend your boldness on code clarity and spatial precision. Keep every surrounding panel quiet and disciplined, and cut any border, shadow, or icon that does not serve immediate developer utility.

Build to a quality floor: crisp keyboard focus rings, clean resizing handles, high-contrast syntax tokens, and responsive panel collapsing.

Critique your own work after every change—inspect the resulting layout against the ASCII wireframe above and remove any remaining visual clutter.
