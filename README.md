# Personal Dashboard

A local-first Rust desktop dashboard prototype built with GPUI and GPUI Kit.

## Requirements

- Rust 1.100 or newer with the MSVC toolchain
- Windows 10 or newer
- Visual Studio 2022 with the **Desktop development with C++** workload
- CMake on `PATH`

GPUI Kit's current Windows installation guide describes these native build requirements.

## Run

```powershell
cargo run
```

Run the data-model tests with:

```powershell
cargo test
```

## Prototype pages

- **Home:** add/remove and reorder summary widgets
- **Tasks:** add, complete, and delete tasks
- **Notes:** create and delete quick notes
- **Daily agenda:** add and remove time-labelled items
- **Focus:** start, pause, and reset a 25-minute timer
- **System status:** local data/connection summary; no fabricated hardware metrics
- **Settings:** toggle home widgets

The app supports light/dark themes and starts on the second display when one is available. Discord and external service integrations are intentionally out of scope for this prototype.

## Local data

On Windows, data is stored in `%APPDATA%\PersonalDashboard\dashboard.json`. No account or network connection is required.
