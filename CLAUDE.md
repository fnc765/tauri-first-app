# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a **Tauri v2 application** called "VRChat Image Manager" - a system tray application for managing VRChat screenshots. The app is built with:
- **Frontend**: Vanilla TypeScript + Vite
- **Backend**: Rust with Tauri framework
- **Package Manager**: pnpm

## Development Commands

### Running the Application
```bash
pnpm dev          # Start development server (runs vite dev server + Tauri)
pnpm tauri dev    # Alternative: directly run Tauri dev mode
```

### Building
```bash
pnpm build        # Build frontend (TypeScript compilation + Vite build)
pnpm tauri build  # Build complete Tauri application with installers
```

### Running Tauri CLI
```bash
pnpm tauri [command]  # Execute any Tauri CLI command
```

## Architecture

### Application Structure
The app follows a **system tray application pattern** with no visible window on startup:
- Window starts **invisible** (`visible: false` in tauri.conf.json:19)
- Accessed via **system tray icon** with left-click or menu
- Closing the window **hides** it instead of quitting (src-tauri/src/lib.rs:154-161)
- App exits only when "Quit" is selected from tray menu

### Frontend-Backend Communication
- **Tauri Commands**: Rust functions exposed to frontend via `#[tauri::command]` macro
  - `load_settings` - Loads settings from store (lib.rs:30)
  - `save_settings` - Saves settings and applies autostart preference (lib.rs:59)
  - `reset_settings` - Clears all settings and disables autostart (lib.rs:80)
- **Invoked from TypeScript** using `invoke()` from `@tauri-apps/api/core`

### Data Persistence
- Uses **tauri-plugin-store** for settings persistence
- Settings stored in `settings.json` with schema:
  ```typescript
  {
    vrchatFolder: string,    // Path to VRChat screenshots folder
    autoStart: boolean,      // Enable/disable autostart on boot
    checkUpdates: boolean    // Enable/disable update checks (not fully implemented)
  }
  ```

### Rust Backend Architecture (src-tauri/src/lib.rs)
Key components initialized in `setup()` closure:
1. **Tray Icon**: Created with custom menu (Settings, Quit)
2. **Tray Events**:
   - Left-click shows settings window
   - Menu items trigger settings window or app exit
3. **Window Event Handler**: Intercepts close events to hide instead of quit
4. **Plugins**: Loaded in specific order - updater, opener, dialog, store, autostart

### Plugin Usage
- **tauri-plugin-updater**: Automatic updates via GitHub Releases (see UPDATER_SETUP.md)
- **tauri-plugin-autostart**: System startup integration
- **tauri-plugin-store**: Persistent key-value storage
- **tauri-plugin-dialog**: Native file/folder picker dialogs
- **tauri-plugin-process**: App relaunch after updates

## Important Configuration Details

### Tauri Configuration (src-tauri/tauri.conf.json)
- **Build commands**:
  - Before dev: `pnpm dev` (starts Vite dev server on :1420)
  - Before build: `pnpm build` (compiles TypeScript + bundles with Vite)
- **Bundle**: `createUpdaterArtifacts: true` - generates update manifests for auto-updater
- **Updater**: Configured to check GitHub Releases for updates

### Capabilities System
Desktop capability defined in `src-tauri/capabilities/desktop.json`:
- Grants updater permissions (check, download, install)
- Applied to "main" window only

### Library Naming Convention
The Rust library uses suffix `_lib` in name (`tauri_first_app_lib`) to avoid naming conflicts on Windows (see Cargo.toml:14 comment).

## Auto-Update System

### Release Workflow
The GitHub Actions workflow (`.github/workflows/release.yml`) is triggered on version tags:
1. Tag push with format `v*` (e.g., `v0.2.0`)
2. Automated build for Windows (can be extended for macOS/Linux)
3. Signing with `TAURI_SIGNING_PRIVATE_KEY` secret
4. Draft release created with installers and `latest.json`

### Version Synchronization
When releasing, update **all three** version fields:
- `src-tauri/Cargo.toml` → `version`
- `src-tauri/tauri.conf.json` → `version`
- `package.json` → `version`

### Release Process
```bash
# Update versions in all three files above, then:
git add .
git commit -m "Release vX.Y.Z"
git tag vX.Y.Z
git push origin main
git push origin vX.Y.Z
```

## TypeScript Implementation Notes

### Update Check Flow (src/main.ts:113-160)
1. Disables button and shows "Checking..." state
2. Calls `check()` from updater plugin
3. If update available, prompts user with version info
4. Downloads with progress callback
5. Installs and relaunches app
6. Handles errors with toast notifications

### UI Patterns
- **Toast notifications**: Created dynamically with 3s auto-dismiss (main.ts:87-104)
- **Settings form**: Direct DOM manipulation, no framework
- **Right-click disabled**: Context menu prevented globally (main.ts:182)

## Security Considerations

### Signing Keys
- **Private key**: `tauri-first-app.key` - MUST stay in .gitignore, never commit
- **Public key**: Embedded in tauri.conf.json:43
- **GitHub Secret**: Store private key as `TAURI_SIGNING_PRIVATE_KEY`

### CSP
Currently set to `null` in tauri.conf.json:26 - consider implementing for production.

## UI/UX Design
The application uses a custom design with:
- Japanese language UI
- Toggle switches for boolean settings
- Folder picker for VRChat directory
- Single-window settings interface (700x670, non-resizable, centered)
- System tray as primary interaction point

## Development Notes

### Windows-Specific
- Library naming workaround required (see Cargo.toml comment)
- Uses `#![windows_subsystem = "windows"]` to prevent console window in release builds (main.rs:2)

### Currently Unimplemented
- Startup update check automation (UI toggle exists but no implementation)
- Actual image management functionality (only settings UI implemented)
- macOS and Linux platform support in CI/CD
