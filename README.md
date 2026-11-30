# FuelLog

FuelLog is a macOS-focused personal nutrition application built with Tauri 2, React, TypeScript, and Vite.

## Current phase

Phase 1 establishes the interface foundation: a responsive application shell, typed navigation across ten workspaces, and Light, Dark, and System appearance preferences. Nutrition tracking, food data, recipes, analytics, goals, AI assistance, and persistence are intentionally not implemented yet.

The frontend is organized into reusable layout components, UI primitives, page views, hooks, typed navigation, and style tokens. This keeps future SQLite-backed Tauri commands and separate AI windows isolated from the application shell.

## Development

```bash
npm run dev
npm run tauri dev
```

Build the frontend with:

```bash
npm run build
```
