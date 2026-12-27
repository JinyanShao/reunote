# Architecture

`reunote` is a local-first macOS desktop application built with **Tauri 2 (Rust)** and **React 18 + TypeScript**.

## High-Level Overview

```
┌───────────────────────────────────────────────────────────┐
│                    React + Vite WebView                   │
│  CanvasStage · TipTap RichText · AIPanel · Zustand Store  │
└───────────────────────────┬───────────────────────────────┘
                            │ Tauri IPC (invoke / Channel)
┌───────────────────────────▼───────────────────────────────┐
│                    Tauri 2 Rust Core                      │
│  commands.rs · db.rs (SQLite) · files.rs · ai.rs (SSE)    │
└───────────────────────────┬───────────────────────────────┘
                            │
        ~/Library/Application Support/com.jinyanshao.reunote/
        ├── reunote.db
        └── attachments/
```

## Frontend (`src/`)

- **Canvas (`src/components/canvas/`)**: Infinite 2D pan/zoom stage (`CanvasStage.tsx`), element rendering (`ElementView.tsx`), selection/stroke toolbars, and AI agent preview overlay (`AgentPreviewOverlay.tsx`).
- **Rich Text (`src/components/editor/`)**: TipTap / ProseMirror editor with slash command menu (`SlashMenu.tsx`), tables, task lists, code highlighting (`lowlight`), and LaTeX math (`katex`).
- **Ink (`src/lib/ink.ts`)**: Converts pointer/stylus pressure samples via `perfect-freehand` into vector SVG paths so strokes remain sharp at any zoom level.
- **State & Agent (`src/lib/store.ts`, `src/lib/agent/`)**: Zustand store managing notebooks, sections, pages, elements, and 120-step undo/redo history, plus canvas-level AI tools and layout skills.
- **Browser Preview (`src/lib/mockBackend.ts`, `src/lib/api.ts`)**: When running outside Tauri (e.g., `npm run dev`), `api.ts` falls back to an in-memory mock backend with seeded sample pages.

## Backend (`src-tauri/src/`)

- `commands.rs`: Tauri command handlers exposed to the frontend.
- `db.rs`: Bundled SQLite (`rusqlite`) schema, migrations, full-library queries, tags, backlinks, and version snapshots.
- `files.rs`: Local attachment storage (`attachments/`) and `.jinyanbak` backup archive handling.
- `ai.rs`: Direct `reqwest` HTTP client streaming SSE responses back to the WebView over a Tauri `Channel`. API keys are stored in local SQLite and sent between the WebView and Rust over Tauri IPC for settings management; outbound HTTP requests originate from the Rust layer directly to the configured endpoint.
