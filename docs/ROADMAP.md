# OpenCalc — roadmap

## Native Rust migration — F0 / F1

- F0: stable baseline recorded in [BASELINE_F0.md](BASELINE_F0.md); Windows CI confirmed on baseline; manual reference captures pending.
- F1: dependency-free `opencalc-core`, typed commands and document identities, MDI geometry and catalogs extracted; Slint remains the temporary adapter. `cargo test -p opencalc-core` tests the core independently. PR CI and manual parity verification are required before declaring acceptance.
- F2 (next, separate PR): GPUI spike and component/theme system, only after the F1 gate. No GPUI or renderer migration in F0/F1.
- Later: F3 MDI, F4 docks, F5 menus/toolbars, F6 independent scientific sheets, F7 plots, F8 math, F9 persistence/distribution.


## Phase 1: Classic workspace prototype

- [x] Rust + Slint project scaffold.
- [x] Classic menubar, toolbars and project/object panels.
- [x] MDI document mockups for workbook, graph and notes.
- [x] Basic document lifecycle and in-memory table data.
- [x] Windows compile/test workflow.
- [x] Validate compilation in Windows CI (baseline main run #47).
- [ ] Compare reference screenshots from OriginPro 2026b (1920×1080, 100% scaling).
- [ ] Accurate docking, resizing and persistence of MDI/window positions.
- [ ] Distinct workbook models per document, per-sheet data and real graph rendering.

## Future

Implement a scientific engine, importing/exporting, analysis dialogs and integration/adapters for AlphaPlot when useful.

No OriginLab resources are included; the interface is an independent implementation.

## Classic workspace layout polish
- Project Explorer and Object Manager splitters can be dragged to resize panels.
- Worksheet header, metadata bands, and data grid align on a consistent 525px viewport.
- Cells are visually clipped and have single-line numeric editing; a fourth preview column is shown.
- New workbook widths provide room for the wider worksheet.

## UI refinement: visible labels and MDI resizing
- Menu captions, worksheet labels, column headings, and MDI title text now use explicit offset and natural text metrics.
- New bottom-right resize handles update the in-memory Rust document geometry; tests validate minimum sizes.
- Continued development uses only original code and placeholder icons, not OriginLab assets.

## OriginPro 2026b classic menu bar priority
- [x] Independent Slint menu-bar component (ui/origin_menu.slint).
- [x] Variable top-level menu widths and documented Preferences menu.
- [x] Context-sensitive menubar: workbook/graph/notes.
- [x] Styled dropdown items, shortcuts, disabled commands, dividers, simple submenus.
- [ ] Compare with actual OriginPro 2026b reference captures for pixel-accurate sizes and content.
- [ ] Complete nested submenu hover and keyboard navigation (Alt/F10/Escape).
- [ ] Add remaining official command hierarchy; menu appearance does not imply implementation.

## OriginPro 2026b reference screenshot matching — File/Edit
- Corrected the 16-title menu order, including Restructure, from the user's actual OriginPro 2026b screenshot.
- Replaced provisional File and Edit hierarchies with the pictured entries, relative order, separators, submenu arrows, visible shortcuts, and disabled states.
- Visible but not yet implemented commands produce a clear preview-only status instead of pretending to perform scientific actions.
- Other menu dropdowns still require individual reference screenshots.

## Menu disabled-state consistency
- File and Edit dropdown text and shortcut font sizes now match other menus (12px and 11px).
- All menu definitions use a central whitelist of working commands. Placeholder and unsupported actions are grey and their event handlers are disabled.
- Submenus without implemented actions are grey and cannot be opened. The File > New and Plot > Basic 2D submenus remain available because they create demonstration documents.
- Removed the fake "not implemented" command dialog; nothing is invoked from grey menu entries.
- Added tests scanning all menu definitions and submenu entries for unimplemented commands.

## Full menu bar reference (13 screenshots, 2026b Learning Edition)
- Recreated the user-supplied View, Data, Column, Worksheet, Restructure, Analysis, Statistics, Format, Tools, Preferences, Connectivity, Window and Help dropdowns: visible item sequence, separators, shortcuts, and submenu indicators.
- Plot remains provisional pending its reference screenshot. File/Edit were implemented from previous screenshots.
- Unsupported commands and submenus remain grey and inert, consistent with the user's request.
- Added checkmark visual states, with dynamic Project Explorer / Object Manager / Results Log visibility when opening View.
- Menu width adapts to longer captions. Exact pixel matching and interaction are still subject to manual Windows screenshot comparison.

## Plot Gallery (OriginPro 2026b screenshot set)
- [x] Plot menu is now a distinct two-pane gallery, not an ordinary textual dropdown.
- [x] 13 selectable categories with template grids, 253 transcribed template labels from user screenshots.
- [x] Responsive geometry, vertical scrolling, left sidebar highlighting, Graph Maker/Template Library/Template Center placeholders.
- [x] 16 original scientifically styled SVG miniature icons: no OriginLab proprietary artwork copied.
- [x] Plot templates remain grey and inert because the scientific plotting engine is not yet implemented.
- [ ] Pixel-perfect iconography per template and hover/tooltip behavior; verify against screenshots on Windows.

## Complete reference toolbar chrome (OriginPro 2026b screenshot set)
- [x] Dedicated Slint components: ToolbarStrip, ToolbarCell, ToolbarGlyph, AppsDock, OriginStatusBar.
- [x] Toolbars: upper first/second row, left vertical, right vertical, bottom horizontal, status.
- [x] Icon catalog and layout data live in src/toolbar.rs, with five bar specifications and independent Rust tests for command safety.
- [x] 39 additional Lucide SVG icons bundled with original ISC/MIT notices; existing Lucide SVGs reused.
- [x] Scrollable horizontal and vertical strips preserve layout at different app window sizes.
- [x] Disabled controls are grey and do not dispatch commands. New workbook/notes/graph and Project Explorer, Object Manager and Results Log remain interactive.
- [x] Left/right tools reserve their own widths without covering workbooks or graph documents. Right Apps dock shows inactive cards.
- [ ] Pixel-level visual calibration against the reference screenshot at identical Windows scaling and DPI.
- [ ] Toolbar docking customization, keyboard shortcuts and persisted UI geometry.

## Screenshot review after all five toolbars (Oct 20 2026)
- [x] Replace silent fallback to spreadsheet glyph for missing aliases (chart-bar, plot, graph, text-x/y/z). Unknown icon keys now fail explicitly and are tested.
- [x] Improve inactive toolbar icon contrast while preserving grey disabled state and zero click actions.
- [x] Strengthen toolbar group separators for legibility.
- [x] Increase Project Explorer default width closer to reference; add golden folder tree icon.
- [x] Align Apps dock as centered icon/label tiles and Object Manager with highlighted active sheet.
- [ ] Side-by-side screenshot verification with installed Windows version and tune DPI/spacing.
- [ ] Replace remaining approximate toolbar icon families with independently drawn scientifically accurate pictograms.

## Unified disabled commands and menu typography
- The File/Edit/main/submenu dropdown labels now read a single Slint `dropdown-font-size: 12px` setting.
- Unsupported commands are consistently grey (including keyboard shortcut text and submenu arrows), and their TouchAreas are disabled.
- Rust command handler validates an explicit implemented-command allowlist: no placeholder dialog or status change for unknown commands.
- Unit test verifies disabled placeholder commands cannot dispatch.
