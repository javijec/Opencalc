# OpenCalc — roadmap

## Phase 1: Classic workspace prototype

- [x] Rust + Slint project scaffold.
- [x] Classic menubar, toolbars and project/object panels.
- [x] MDI document mockups for workbook, graph and notes.
- [x] Basic document lifecycle and in-memory table data.
- [x] Windows compile/test workflow.
- [ ] Validate compilation in Windows CI.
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
