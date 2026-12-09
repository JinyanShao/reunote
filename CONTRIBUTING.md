# Contributing to reunote

Thank you for your interest in contributing to `reunote`!

## Prerequisites

- **Node.js** 20+ and `npm`
- **Rust** 1.82+ (`rustup` or `rust-toolchain.toml`)
- **macOS** 13+ with Xcode Command Line Tools (for Tauri native builds and Rust tests)

## Local Development

```bash
npm ci
npm run dev          # Vite dev server on http://127.0.0.1:5273 (uses in-memory mock backend)
npm run app:dev      # Run the full Tauri desktop app against the dev server
```

## Running Checks

Every pull request runs the CI workflow (`.github/workflows/ci.yml`). Please run these locally before submitting changes:

```bash
# Frontend typecheck, unit tests (Vitest), and production build
npm run typecheck
npm test
npm run build:fast

# Rust unit and integration tests
cd src-tauri && cargo test
```

## Pull Request Guidelines

1. Keep changes focused and well-scoped.
2. Add or update unit tests for new frontend (`src/**/*.test.ts(x)` or `tests/`) or Rust (`src-tauri/tests/`) behavior.
3. Preserve local-first privacy guarantees — never introduce telemetry or third-party tracking.
4. Update `CHANGELOG.md` or `docs/` when adding user-facing features or changing architecture.
