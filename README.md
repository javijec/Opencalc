# OpenCalc

Visual-first open-source recreation of a classic scientific desktop workspace inspired by **OriginPro 2026b**. It is **not** OriginPro or an OriginLab product, and uses no proprietary OriginLab binaries or UI assets.

## Status

**Phase 1 prototype.** Rust 2021 + Slint 1.16; no scientific computations or file compatibility yet. The UI is a *structural approximation*, not a visually verified 1:1 clone. Only basic document-management and sample spreadsheet-editing interactions are implemented.

## Build (Windows 11)

Install Rust via https://rustup.rs and the MSVC C++ build tools. Then:

```powershell
cargo check
cargo test
cargo test -p opencalc-core  # no GUI framework compiled
cargo run
cargo build --release
```

The compiled executable will be `target/release/opencalc.exe`. The GitHub Actions workflow automatically checks Rust and creates a Windows build artifact.

## Prototype interactions

- **File**: New Workbook, Graph, Notes; close active document.
- **Project Explorer**: select/activate a document.
- **Window**: cascade or tile document windows.
- **Workbook**: edit sample X/Y/Z cells (stored in RAM, shared across workbooks for now).
- **View**: toggle Project Explorer, Object Manager and Results Log.
- **Format**: placeholder Axis and Plot Details dialogs.
- Features lacking implementation are disabled.

## Architecture

`crates/core` contains pure Rust document identities, workspace/MDI operations, typed commands, demo data and visual catalogs. The root package is the temporary Slint adapter; no GPUI dependency is introduced yet. See [F0 baseline and parity matrix](docs/BASELINE_F0.md).

## Roadmap

See [docs/ROADMAP.md](docs/ROADMAP.md). The priority is to validate the GUI on Windows and improve fidelity against legitimate screenshots taken from OriginPro 2026b, while keeping the eventual scientific engine separate.

## Licensing

The project currently declares GPL-3.0-or-later; before redistribution, include the license text and review Slint licensing options. No AlphaPlot code has been integrated.

## Iconography

The classic toolbars use SVG icons from [Lucide](https://lucide.dev), stored under `assets/icons/` and bundled by Slint at build time. The relevant ISC/MIT notices are kept in `assets/icons/LUCIDE_LICENSE.txt`. No proprietary OriginPro icon files are used. Disabled actions are still disabled; an icon does not imply an implemented scientific feature.
