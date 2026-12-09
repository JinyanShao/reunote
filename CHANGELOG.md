# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-09-05

### Added
- **Infinite Canvas**: Pan/zoom workspace with rich-text blocks, sticky notes, images, shapes, LaTeX formulas, code blocks, file attachments, audio, and PDF pages.
- **Rich Text**: TipTap-based block editor with `/` slash menu, floating selection toolbar, Markdown shortcuts, tables, task lists, and syntax-highlighted code blocks.
- **Vector Ink**: Pressure-sensitive pen, highlighter, whole-stroke eraser, lasso selection, and shape tools powered by `perfect-freehand`.
- **Organization & Search**: Notebook → Section → Page hierarchy with nested sub-pages, `#tags`, `[[backlinks]]`, substring-friendly `⌘K` search, favorites, trash, and up to 50 version snapshots per page.
- **Import & Export**: Export to Markdown, PNG, or PDF; import Markdown, images, files, and multi-page PDFs for annotation; full-library `.jinyanbak` backup and restore.
- **Optional BYOK AI**: Support for OpenAI-compatible and Anthropic Messages endpoints, inline text actions, canvas-level actions (Tidy up, Smart layout, Mind map, Sticky wall, Write it up, Translate page), streaming chat, and multimodal OCR.
- **Local-First Storage**: Bundled SQLite (`rusqlite`) database and local attachments directory with zero cloud sync or account requirements.
