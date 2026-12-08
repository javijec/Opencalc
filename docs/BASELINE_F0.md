# F0 — Baseline and parity contract (2026-12-08)

Stable main: `1c1bb0ccdf7c8b0e11f8c6e7a55a65f2ea6863fd` (merge of PR #2). Existing branches: main, feat/rust-slint-origin2026b-shell, fix/mdi-layout-and-menu-overflow. Migration branch: feat/gpui-migration. Keep main and the existing Slint UI; this is F0/F1 only.

Windows baseline: [run #47](https://github.com/javijec/Opencalc/actions/runs/48063100371) completed successfully. PR #2 [review and CI](https://github.com/javijec/Opencalc/pull/2) were clean for its reviewed head. The repository has no tracked Cargo.lock at this baseline; full dependency reproducibility is not claimed.

Build on Windows with Rust stable and MSVC tools: cargo check; cargo test; cargo build --release. Artifact: target/release/opencalc.exe. After extraction, cargo test -p opencalc-core runs framework-free tests; normal cargo test includes both packages.

## Reference capture protocol (manual, pending)
OriginPro 2026b reference screenshots and behavior are not available for inspection in this session. Preserve existing labels, order, dimensions and SVGs; do not claim pixel parity. Capture both applications with equivalent content, Windows theme, DPI (100% first), fonts and sizes: 1920x1080, 1150x680, minimum 960x560. Record actual build SHA, OS, scaling, viewport and steps. Store only permissible reference materials. Compare MDI, docks, menus, toolbars, Plot gallery and sheets. Repeat at higher DPI before replacing Slint.

| ID | Baseline behavior / expected parity | Evidence / status |
|---|---|---|
| DOC-001 | New Workbook, Graph, Notes; activate via Explorer; close; active document changes menus | Existing source and tests; visual pending |
| MDI-001 | Tile uses current viewport; Cascade fits; drag then arrange resets position | PR #2 tests, baseline CI; visual pending |
| MDI-002 | Resize/minimize/maximize/restore; no duplicate offsets | Existing source and tests; visual pending |
| MENU-001 | Window/Help reachable at 960px; document-dependent headers; View panel checkmarks | PR #2 / source; visual pending |
| CMD-001 | Only implemented commands dispatch; disabled entries inert | Existing command/catalog tests |
| TOOL-001 | Two top, left, right and bottom toolbars; SVG aliases, scrolling | Existing catalog tests; visual pending |
| PLOT-001 | 13 categories, reference template labels and thumbnails; no scientific plotting claimed | Catalog tests; visual pending |
| DOCK-001 | Explorer, Manager, Results toggle; splitter resize | Existing source; manual pending |
| SHEET-001 | Shared 48-row sample preview editing preserved; independent workbooks deferred to F6 | Existing source and tests; known limitation |
| SCI-001 | No scientific computation or format support advertised | README and disabled command catalog |

Implemented command IDs at baseline: new-book, new-graph, new-notes, close-active, exit, toggle-explorer, toggle-manager, toggle-results, cascade, tile, maximize-doc, maximize-app. The only enabled submenu keys are file-new and plot-2d. All other catalog entries remain inert.

## F1 constraints
Core must not depend on Slint/GPUI; frontend models are projections, not additional sources of truth. Keep demo rows separate from document lifecycle and defer actual independent sheet data to F6. Preserve all prior catalog content and regressions. No visual source files or proprietary assets changed. F1 is accepted only after PR CI and manual behavior checks; F2 must evaluate GPUI before replacing Slint.
