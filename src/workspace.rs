//! In-memory document model for OpenCalc's visual-only first phase.
use crate::{DocumentInfo, MenuAction, SheetRow};
use slint::{Model, SharedString, VecModel};
use std::rc::Rc;

pub struct Workspace {
    pub documents: Rc<VecModel<DocumentInfo>>,
    pub rows: Rc<VecModel<SheetRow>>,
    pub menu_items: Rc<VecModel<MenuAction>>,
    next_id: i32,
    next_book: i32,
    next_graph: i32,
    next_notes: i32,
    z: i32,
}

fn doc(id: i32, name: &str, kind: &str, px: i32, py: i32, w: i32, h: i32, z: i32, active: bool) -> DocumentInfo {
    DocumentInfo { id, name: name.into(), kind: kind.into(), px, py, w, h, z, active, minimized: false, maximized: false }
}

impl Workspace {
    pub fn demo() -> Self {
        let rows: Vec<SheetRow> = (1..=48).map(|n| {
            let x = n as f64 / 5.;
            let y = (-x / 5.).exp() * (x * 2.).sin();
            SheetRow { index: n, x: format!("{x:.2}").into(), y: format!("{y:.5}").into(), z: SharedString::default() }
        }).collect();
        Self {
            documents: Rc::new(VecModel::from(vec![
                doc(2, "Graph1", "graph", 350, 120, 550, 400, 1, false),
                doc(1, "Book1", "workbook", 36, 26, 660, 440, 2, true),
            ])),
            rows: Rc::new(VecModel::from(rows)),
            menu_items: Rc::new(VecModel::from(menu_for(0))),
            next_id: 3, next_book: 2, next_graph: 2, next_notes: 1, z: 3,
        }
    }

    pub fn active(&self) -> Option<DocumentInfo> {
        (0..self.documents.row_count()).filter_map(|i| self.documents.row_data(i)).find(|d| d.active)
    }

    pub fn activate(&mut self, id: i32) {
        if !(0..self.documents.row_count()).any(|i| self.documents.row_data(i).is_some_and(|d| d.id == id)) { return; }
        self.z += 1;
        for i in 0..self.documents.row_count() {
            if let Some(mut d) = self.documents.row_data(i) {
                d.active = d.id == id;
                if d.active { d.z = self.z; d.minimized = false; }
                self.documents.set_row_data(i, d);
            }
        }
    }

    pub fn create(&mut self, kind: &str) {
        let (name, w, h) = match kind {
            "graph" => { let n=self.next_graph; self.next_graph+=1; (format!("Graph{n}"), 550, 400) },
            "notes" => { let n=self.next_notes; self.next_notes+=1; (format!("Notes{n}"), 480, 300) },
            _ => { let n=self.next_book; self.next_book+=1; (format!("Book{n}"), 660, 440) },
        };
        let id=self.next_id;
        self.next_id+=1;
        self.z+=1;
        for i in 0..self.documents.row_count() {
            if let Some(mut d) = self.documents.row_data(i) { d.active=false; self.documents.set_row_data(i,d); }
        }
        let offset=(id % 9)*24;
        self.documents.push(doc(id,&name,kind,offset+20,offset+20,w,h,self.z,true));
    }

    pub fn close(&mut self, id: i32) {
        if let Some(i)=(0..self.documents.row_count()).find(|&i| self.documents.row_data(i).is_some_and(|d| d.id==id)) {
            self.documents.remove(i);
            if let Some(d)=(0..self.documents.row_count()).filter_map(|j| self.documents.row_data(j)).max_by_key(|d| d.z) {
                self.activate(d.id);
            }
        }
    }

    pub fn tile(&mut self) {
        let n=self.documents.row_count();
        if n==0 {return}
        let cols=if n<3 { n } else { 2 };
        let rows=n.div_ceil(cols);
        for i in 0..n {
            if let Some(mut d)=self.documents.row_data(i) {
                d.px=(i%cols) as i32*(930/cols as i32);
                d.py=(i/cols) as i32*(610/rows as i32);
                d.w=930/cols as i32;
                d.h=610/rows as i32;
                d.minimized=false; d.maximized=false;
                self.documents.set_row_data(i,d);
            }
        }
    }
    pub fn cascade(&mut self) {
        for i in 0..self.documents.row_count() {
            if let Some(mut d)=self.documents.row_data(i) {
                d.px=20+i as i32*30; d.py=20+i as i32*30; d.minimized=false; d.maximized=false;
                self.documents.set_row_data(i,d);
            }
        }
    }

    pub fn toggle_maximize(&mut self, id: i32) {
        let was_maximized = (0..self.documents.row_count())
            .filter_map(|i| self.documents.row_data(i))
            .find(|d| d.id == id)
            .map(|d| d.maximized);
        let Some(was_maximized) = was_maximized else { return; };
        self.activate(id);
        for i in 0..self.documents.row_count() {
            if let Some(mut d) = self.documents.row_data(i) {
                if d.id == id {
                    d.maximized = !was_maximized;
                    d.minimized = false;
                    self.documents.set_row_data(i, d);
                    break;
                }
            }
        }
    }

    pub fn resize_document(&mut self, id: i32, width: i32, height: i32) {
        for i in 0..self.documents.row_count() {
            if let Some(mut d) = self.documents.row_data(i) {
                if d.id == id && !d.maximized && !d.minimized {
                    d.w = width.clamp(350, 2400);
                    d.h = height.clamp(240, 1800);
                    self.documents.set_row_data(i,d);
                    break;
                }
            }
        }
    }

    pub fn minimize(&mut self, id: i32) {
        for i in 0..self.documents.row_count() {
            if let Some(mut d)=self.documents.row_data(i) {
                if d.id == id { d.minimized = !d.minimized; self.documents.set_row_data(i,d); break; }
            }
        }
    }

    pub fn edit_cell(&mut self, row: i32, column: i32, text: SharedString) {
        let Ok(row)=usize::try_from(row) else {return};
        if let Some(mut data)=self.rows.row_data(row) {
            match column {0=>data.x=text,1=>data.y=text,2=>data.z=text,_=>return};
            self.rows.set_row_data(row,data);
        }
    }
}

pub fn menu_for(index: i32) -> Vec<MenuAction> {
    let entries: &[(&str,&str,bool)] = match index {
        0 => &[("New Workbook","new-book",true),("New Graph","new-graph",true),("New Notes","new-notes",true),("Open Project...","open",false),("Save Project","save",false),("Close Window","close-active",true),("Exit","exit",true)],
        1 => &[("Undo","undo",false),("Redo","redo",false),("Copy","copy",false),("Paste","paste",false)],
        2 => &[("Project Explorer","toggle-explorer",true),("Object Manager","toggle-manager",true),("Results Log","toggle-results",true)],
        3 => &[("Import Wizard...","import",false),("Recalculate","recalculate",false)],
        4 => &[("2D Line","new-graph",true),("2D Scatter","new-graph",true),("3D Surface","3d",false)],
        5 => &[("Set Column Values...","set-column",false)],
        6 => &[("Add New Sheets","new-sheet",false)],
        7 => &[("Nonlinear Curve Fit...","nlsf",false),("FFT...","fft",false)],
        8 => &[("Descriptive Statistics","stats",false)],
        9 => &[("Axis...","axis",true),("Plot Details...","plot-details",true)],
        10 => &[("Options...","options",false)],
        11 => &[("Maximize / Restore Application","maximize-app",true),("Maximize / Restore Document","maximize-doc",true),("Cascade","cascade",true),("Tile","tile",true)],
        12 => &[("About OpenCalc","about",true)],
        _ => &[],
    };
    entries.iter().map(|&(title,command,enabled)| MenuAction {title:title.into(),command:command.into(),enabled}).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn add_and_close() {
        let mut w=Workspace::demo();
        w.create("workbook");
        assert_eq!(w.active().unwrap().name.as_str(),"Book2");
        w.close(w.active().unwrap().id);
        assert_eq!(w.documents.row_count(),2);
    }
    #[test] fn resize_document_clamps() {
        let mut w = Workspace::demo();
        w.resize_document(1, 180, 190);
        let book = w.documents.row_data(1).unwrap();
        assert_eq!(book.w, 350);
        assert_eq!(book.h, 240);
        w.resize_document(1, 700, 500);
        let book = w.documents.row_data(1).unwrap();
        assert_eq!(book.w, 700);
        assert_eq!(book.h, 500);
    }

    #[test] fn maximize_restore_doc() {
        let mut w = Workspace::demo();
        w.toggle_maximize(1);
        assert!(w.active().unwrap().maximized);
        w.toggle_maximize(1);
        assert!(!w.active().unwrap().maximized);
    }

    #[test] fn edit() {
        let mut w=Workspace::demo();
        w.edit_cell(0,1,"42".into());
        assert_eq!(w.rows.row_data(0).unwrap().y.as_str(),"42");
    }
}
