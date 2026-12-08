//! Workspace document lifecycle and canonical MDI state.
use crate::{mdi, types::{Document, DocumentId, DocumentKind, DocumentWindow, Geometry}};

pub struct Workspace {
    documents: Vec<DocumentWindow>,
    next_id: i32,
    next_book: i32,
    next_graph: i32,
    next_notes: i32,
    z: i32,
}
fn window(id: i32, name: &str, kind: DocumentKind, geometry: Geometry, z: i32, active: bool) -> DocumentWindow {
    DocumentWindow {
        document: Document { id: DocumentId(id), name: name.into(), kind },
        geometry, z, active, minimized: false, maximized: false,
    }
}
impl Workspace {
    pub fn new() -> Self {
        Self { documents: Vec::new(), next_id: 1, next_book: 1, next_graph: 1, next_notes: 1, z: 0 }
    }
    pub fn demo() -> Self {
        Self {
            documents: vec![
                window(2, "Graph1", DocumentKind::Graph, Geometry { px: 350, py: 120, w: 550, h: 400 }, 1, false),
                window(1, "Book1", DocumentKind::Workbook, Geometry { px: 36, py: 26, w: 660, h: 440 }, 2, true),
            ],
            next_id: 3, next_book: 2, next_graph: 2, next_notes: 1, z: 3,
        }
    }
    pub fn documents(&self) -> &[DocumentWindow] { &self.documents }
    pub fn active(&self) -> Option<&DocumentWindow> { self.documents.iter().find(|d| d.active) }
    pub fn activate(&mut self, id: DocumentId) {
        if !self.documents.iter().any(|d| d.document.id == id) { return; }
        self.z += 1;
        for d in &mut self.documents {
            d.active = d.document.id == id;
            if d.active { d.z = self.z; d.minimized = false; }
        }
    }
    pub fn create(&mut self, kind: DocumentKind) {
        let (name, w, h) = match kind {
            DocumentKind::Graph => { let n = self.next_graph; self.next_graph += 1; (format!("Graph{n}"), 550, 400) },
            DocumentKind::Notes => { let n = self.next_notes; self.next_notes += 1; (format!("Notes{n}"), 480, 300) },
            DocumentKind::Workbook => { let n = self.next_book; self.next_book += 1; (format!("Book{n}"), 660, 440) },
        };
        let id = self.next_id;
        self.next_id += 1;
        self.z += 1;
        for d in &mut self.documents { d.active = false; }
        let offset = (id % 9) * 24 + 20;
        self.documents.push(window(id, &name, kind, Geometry { px: offset, py: offset, w, h }, self.z, true));
    }
    pub fn close(&mut self, id: DocumentId) {
        if let Some(i) = self.documents.iter().position(|d| d.document.id == id) {
            self.documents.remove(i);
            if let Some(next) = self.documents.iter().max_by_key(|d| d.z).map(|d| d.document.id) {
                self.activate(next);
            }
        }
    }
    pub fn move_document(&mut self, id: DocumentId, x: i32, y: i32) {
        if let Some(d) = self.documents.iter_mut().find(|d| d.document.id == id && !d.maximized) {
            d.geometry.px = x;
            d.geometry.py = y;
        }
    }
    pub fn tile(&mut self, width: i32, height: i32) { mdi::tile(&mut self.documents, width, height); }
    pub fn cascade(&mut self, width: i32, height: i32) { mdi::cascade(&mut self.documents, width, height); }
    pub fn toggle_maximize(&mut self, id: DocumentId) {
        let Some(was) = self.documents.iter().find(|d| d.document.id == id).map(|d| d.maximized) else { return };
        self.activate(id);
        if let Some(d) = self.documents.iter_mut().find(|d| d.document.id == id) {
            d.maximized = !was;
            d.minimized = false;
        }
    }
    pub fn resize_document(&mut self, id: DocumentId, width: i32, height: i32) {
        if let Some(d) = self.documents.iter_mut().find(|d| d.document.id == id && !d.maximized && !d.minimized) {
            d.geometry.w = width.clamp(350, 2400);
            d.geometry.h = height.clamp(240, 1800);
        }
    }
    pub fn minimize(&mut self, id: DocumentId) {
        if let Some(d) = self.documents.iter_mut().find(|d| d.document.id == id) { d.minimized = !d.minimized; }
    }
}
impl Default for Workspace { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_and_close() {
        let mut w = Workspace::demo();
        w.create(DocumentKind::Workbook);
        let active = &w.active().unwrap().document;
        assert_eq!(active.name, "Book2");
        let id = active.id;
        w.close(id);
        assert_eq!(w.documents().len(), 2);
        assert_eq!(w.active().unwrap().document.id, DocumentId(1));
        w.create(DocumentKind::Workbook);
        assert_ne!(w.active().unwrap().document.id, id);
    }
    #[test]
    fn arrangements_use_actual_viewport_and_replace_dragged_positions() {
        let mut w = Workspace::demo();
        w.move_document(DocumentId(1), 900, 800);
        assert_eq!(w.documents()[1].geometry.px, 900);
        w.tile(548, 547);
        for (i,d) in w.documents().iter().enumerate() {
            assert_eq!(d.geometry, Geometry { px: i as i32 * 274, py: 0, w: 274, h: 547 });
        }
        w.create(DocumentKind::Notes);
        w.tile(359, 421);
        for d in w.documents() {
            let g = d.geometry;
            assert!(g.px >= 0 && g.py >= 0 && g.w > 0 && g.h > 0);
            assert!(g.px + g.w <= 359 && g.py + g.h <= 421);
        }
        w.move_document(DocumentId(1), -400, 900);
        w.toggle_maximize(DocumentId(1));
        w.cascade(358, 420);
        for d in w.documents() {
            let g = d.geometry;
            assert!(g.px >= 0 && g.py >= 0 && g.w > 0 && g.h > 0);
            assert!(g.px + g.w <= 358 && g.py + g.h <= 420);
            assert!(!d.maximized && !d.minimized);
        }
        assert!(w.documents()[1].geometry.px > w.documents()[0].geometry.px);
    }
    #[test]
    fn invalid_viewport_is_ignored() {
        let mut w = Workspace::demo();
        let before = w.documents().to_vec();
        w.tile(0, 547);
        w.cascade(548, 0);
        assert_eq!(w.documents(), before.as_slice());
    }
    #[test]
    fn resize_document_clamps() {
        let mut w = Workspace::demo();
        w.resize_document(DocumentId(1), 180, 190);
        let g = w.documents()[1].geometry;
        assert_eq!((g.w,g.h), (350,240));
        w.resize_document(DocumentId(1), 700, 500);
        let g = w.documents()[1].geometry;
        assert_eq!((g.w,g.h), (700,500));
    }
    #[test]
    fn maximize_restore_doc() {
        let mut w = Workspace::demo();
        let g = w.active().unwrap().geometry;
        w.toggle_maximize(DocumentId(1));
        assert!(w.active().unwrap().maximized);
        w.move_document(DocumentId(1), 0, 0);
        w.toggle_maximize(DocumentId(1));
        assert!(!w.active().unwrap().maximized);
        assert_eq!(w.active().unwrap().geometry, g);
    }
    #[test]
    fn empty_workspace_and_unknown_ids() {
        let mut w = Workspace::new();
        w.activate(DocumentId(5));
        w.tile(548, 547);
        w.cascade(548, 547);
        assert!(w.active().is_none());
        w.create(DocumentKind::Workbook);
        let before = w.documents().to_vec();
        w.close(DocumentId(5));
        w.move_document(DocumentId(5), 10, 20);
        assert_eq!(w.documents(), before.as_slice());
    }
}
