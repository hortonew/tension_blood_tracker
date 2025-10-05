# Tension

A cross-platform blood pressure tracking application built with Tauri, Rust, and vanilla JavaScript.

![Main Screen](images/main.png)

![Trends](images/trend.png)

## Tech Stack

- **Backend**: Rust (Tauri 2.0)
- **Frontend**: Vanilla JavaScript, HTML, CSS
- **Database**: SQLite (rusqlite)
- **Charts**: Chart.js
- **Targets**: Desktop (macOS, Windows, Linux) & Android

## Key Features

- Blood pressure reading tracking with timestamps
- Data visualization with Chart.js
- CSV/PDF export functionality
- SQLite-based local storage
- Export/Import functionality for data backup

## Development

### Prerequisites

- Rust (latest stable)
- [just](https://github.com/casey/just) command runner
- Platform-specific tools for Tauri (see [Tauri Prerequisites](https://v2.tauri.app/start/prerequisites/))

### Quick Start

```bash
# List available commands
just

# Run in development mode
just dev

# Build for production
just run
```

### Android Development

```bash
# Initialize Android
just android-rebuild

# Run on Android emulator
just android

# Build and install debug APK to device
just debug
```

### IOS Development

Possible, but I haven't set it up.

## Project Structure

- `src/` - Frontend (HTML, CSS, JS)
- `src-tauri/src/` - Rust backend
  - `backup.rs` - Backup functionality
  - `config.rs` - User configuration
  - `db.rs` - Database operations
  - `export.rs` - CSV/PDF export
  - `health_ranges.rs` - Health metrics
  - `lib.rs` - Main library file/entry point
  - `models.rs` - Data models
  - `readings.rs` - Reading management
