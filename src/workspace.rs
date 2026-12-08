//! Temporary Slint adapter. Canonical workspace and demo data are plain Rust.
use crate::{DocumentInfo, MenuHeader, MenuAction, PlotTile, SheetRow};
use opencalc_core::{types::{DocumentId, DocumentKind, DocumentWindow}, workspace::Workspace as CoreWorkspace, demo};
use opencalc_core::catalog::{menus, plots};
use slint::{Model, SharedString, VecModel};
use std::rc::Rc;

fn document(d: &DocumentWindow) -> DocumentInfo {
    let g = d.geometry;
    DocumentInfo { id: d.document.id.0, name: d.document.name.as_str().into(),
        kind: d.document.kind.as_str().into(), px: g.px, py: g.py, w: g.w, h: g.h,
        z: d.z, active: d.active, minimized: d.minimized, maximized: d.maximized }
}
fn sheet_row(v: &opencalc_core::types::SheetRow) -> SheetRow {
    SheetRow { index: v.index, x: v.x.as_str().into(), y: v.y.as_str().into(), z: v.z.as_str().into() }
}
fn headers_for(kind: &str) -> Vec<MenuHeader> {
    menus::headers_for(kind).into_iter().map(|v| MenuHeader {
        id: v.id, title: v.title.into(), offset: v.offset, width: v.width,
    }).collect()
}
fn menu_action(v: opencalc_core::types::MenuAction) -> MenuAction {
    MenuAction { title: v.title.into(), command: v.command.into(), enabled: v.enabled,
        checked: v.checked, entry_kind: v.entry_kind.into(), shortcut: v.shortcut.into(),
        submenu: v.submenu.into(), top: v.top, height: v.height }
}
pub fn menu_with_view_state(index: i32, explorer: bool, manager: bool, results: bool) -> Vec<MenuAction> {
    menus::menu_with_view_state(index, explorer, manager, results).into_iter().map(menu_action).collect()
}
pub fn submenu_for(key: &str) -> Vec<MenuAction> {
    menus::submenu_for(key).into_iter().map(menu_action).collect()
}
pub fn menu_height(entries: &[MenuAction]) -> i32 {
    // Geometry fields are supplied by the core catalog.
    entries.last().map(|e| e.top + e.height).unwrap_or(0)
}
pub fn plot_tiles_for(category: i32) -> Vec<PlotTile> {
    plots::plot_tiles_for(category).into_iter().map(|v| PlotTile {
        title: v.title.into(), col: v.col, row: v.row, icon_kind: v.icon_kind,
    }).collect()
}
pub use plots::plot_content_height;

pub struct Workspace {
    core: CoreWorkspace,
    demo_rows: Vec<opencalc_core::types::SheetRow>,
    pub documents: Rc<VecModel<DocumentInfo>>,
    pub rows: Rc<VecModel<SheetRow>>,
    pub menu_items: Rc<VecModel<MenuAction>>,
    pub submenu_items: Rc<VecModel<MenuAction>>,
    pub menu_headers: Rc<VecModel<MenuHeader>>,
}
impl Workspace {
    pub fn demo() -> Self {
        let core = CoreWorkspace::demo();
        let demo_rows = demo::rows();
        Self {
            documents: Rc::new(VecModel::from(core.documents().iter().map(document).collect::<Vec<_>>())),
            rows: Rc::new(VecModel::from(demo_rows.iter().map(sheet_row).collect::<Vec<_>>())),
            menu_items: Rc::new(VecModel::from(menus::menu_for(0).into_iter().map(menu_action).collect::<Vec<_>>())),
            submenu_items: Rc::new(VecModel::from(Vec::new())),
            menu_headers: Rc::new(VecModel::from(headers_for("workbook"))),
            core, demo_rows,
        }
    }
    pub fn active(&self) -> Option<DocumentInfo> { self.core.active().map(document) }

    // Preserve repeater instances during drag/resize. Remove only missing IDs,
    // append newly created windows, and notify only changed rows.
    fn sync(&self) {
        let desired = self.core.documents();
        for i in (0..self.documents.row_count()).rev() {
            if let Some(old) = self.documents.row_data(i) {
                if !desired.iter().any(|d| d.document.id.0 == old.id) { self.documents.remove(i); }
            }
        }
        for (i, d) in desired.iter().enumerate() {
            let next = document(d);
            match self.documents.row_data(i) {
                Some(old) if old != next => self.documents.set_row_data(i, next),
                None => self.documents.push(next),
                _ => {}
            }
        }
        let kind = self.core.active().map(|d| d.document.kind.as_str()).unwrap_or("none");
        let headers = headers_for(kind);
        if self.menu_headers.row_count() != headers.len()
            || headers.iter().enumerate().any(|(i,h)| self.menu_headers.row_data(i).as_ref() != Some(h)) {
            self.menu_headers.set_vec(headers);
        }
    }
    pub fn activate(&mut self, id: i32) { self.core.activate(DocumentId(id)); self.sync(); }
    pub fn create(&mut self, kind: DocumentKind) { self.core.create(kind); self.sync(); }
    pub fn close(&mut self, id: i32) { self.core.close(DocumentId(id)); self.sync(); }
    pub fn move_document(&mut self, id: i32, x: i32, y: i32) { self.core.move_document(DocumentId(id), x, y); self.sync(); }
    pub fn tile(&mut self, width: i32, height: i32) { self.core.tile(width, height); self.sync(); }
    pub fn cascade(&mut self, width: i32, height: i32) { self.core.cascade(width, height); self.sync(); }
    pub fn toggle_maximize(&mut self, id: i32) { self.core.toggle_maximize(DocumentId(id)); self.sync(); }
    pub fn resize_document(&mut self, id: i32, width: i32, height: i32) { self.core.resize_document(DocumentId(id), width, height); self.sync(); }
    pub fn minimize(&mut self, id: i32) { self.core.minimize(DocumentId(id)); self.sync(); }
    pub fn edit_cell(&mut self, row: i32, column: i32, value: SharedString) {
        demo::edit_cell(&mut self.demo_rows, row, column, value.to_string());
        if let Ok(i) = usize::try_from(row) {
            if let Some(v) = self.demo_rows.get(i) {
                let next = sheet_row(v);
                if self.rows.row_data(i).as_ref() != Some(&next) { self.rows.set_row_data(i, next); }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projection_tracks_core_and_retains_model_identity() {
        let mut w = Workspace::demo();
        let model = w.documents.clone();
        w.move_document(1, 900, 800);
        assert_eq!(model.row_data(1).unwrap().px, 900);
        w.tile(548, 547);
        assert_eq!(model.row_data(1).unwrap().px, 274);
        w.create(DocumentKind::Notes);
        assert_eq!(model.row_count(), 3);
        assert_eq!(w.active().unwrap().kind.as_str(), "notes");
        let id = w.active().unwrap().id;
        w.close(id);
        assert_eq!(model.row_count(), 2);
        assert_eq!(w.active().unwrap().kind.as_str(), "workbook");
        w.edit_cell(0, 1, "42".into());
        assert_eq!(w.rows.row_data(0).unwrap().y.as_str(), "42");
    }
}
