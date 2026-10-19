//! In-memory document model for OpenCalc's visual-only first phase.
use crate::{DocumentInfo, MenuHeader, MenuAction, SheetRow};
use slint::{Model, SharedString, VecModel};
use std::rc::Rc;

pub struct Workspace {
    pub documents: Rc<VecModel<DocumentInfo>>,
    pub rows: Rc<VecModel<SheetRow>>,
    pub menu_items: Rc<VecModel<MenuAction>>,
    pub submenu_items: Rc<VecModel<MenuAction>>,
    pub menu_headers: Rc<VecModel<MenuHeader>>,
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
            submenu_items: Rc::new(VecModel::from(Vec::new())),
            menu_headers: Rc::new(VecModel::from(headers_for("workbook"))),
            next_id: 3, next_book: 2, next_graph: 2, next_notes: 1, z: 3,
        }
    }

    pub fn active(&self) -> Option<DocumentInfo> {
        (0..self.documents.row_count()).filter_map(|i| self.documents.row_data(i)).find(|d| d.active)
    }

    fn sync_headers(&self) {
        let kind = self.active().map(|d| d.kind.to_string()).unwrap_or_default();
        self.menu_headers.set_vec(headers_for(&kind));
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
        self.sync_headers();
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
        self.sync_headers();
    }

    pub fn close(&mut self, id: i32) {
        if let Some(i)=(0..self.documents.row_count()).find(|&i| self.documents.row_data(i).is_some_and(|d| d.id==id)) {
            self.documents.remove(i);
            if let Some(d)=(0..self.documents.row_count()).filter_map(|j| self.documents.row_data(j)).max_by_key(|d| d.z) {
                self.activate(d.id);
            } else {
                self.sync_headers();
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

// Stable IDs allow the menu bar to change with the active window without
// binding actions to their temporary horizontal index.
pub fn headers_for(kind: &str) -> Vec<MenuHeader> {
    let ids: &[i32] = match kind {
        "graph" => &[0,1,2,3,4,15,7,8,16,9,10,13,11,12],
        "notes" => &[0,1,2,9,10,13,11,12],
        "none" => &[0,1,2,10,13,11,12],
        _ => &[0,1,2,3,4,5,6,7,8,9,10,13,14,11,12],
    };
    let mut position=3;
    ids.iter().map(|&id| {
        let (title,width) = match id {
            0 => ("File",39), 1 => ("Edit",40), 2 => ("View",46),
            3 => ("Data",46), 4 => ("Plot",42), 5 => ("Column",67),
            6 => ("Worksheet",83), 7 => ("Analysis",73),
            8 => ("Statistics",77), 9 => ("Format",64),
            10 => ("Tools",53), 11 => ("Window",66),
            12 => ("Help",44), 13 => ("Preferences",91),
            14 => ("Connectivity",90), 15 => ("Insert",51),
            16 => ("Gadgets",67), _ => ("Structure",72)
        };
        let header=MenuHeader { id, title: title.into(), offset: position, width };
        position+=width;
        header
    }).collect()
}

// Each row: label|command|shortcut. "!" means visually present but unavailable;
// "@name" opens a submenu. A single dash inserts a Windows-style separator.
fn parse_menu(source: &str) -> Vec<MenuAction> {
    let mut top=0;
    source.lines().map(str::trim).filter(|line| !line.is_empty()).map(|line| {
        let (title,cmd,shortcut) = if line=="-" {("-","","")} else {
            let mut parts=line.splitn(3,'|');
            (parts.next().unwrap_or(""),parts.next().unwrap_or("!"),parts.next().unwrap_or(""))
        };
        let separator=title=="-";
        let submenu=cmd.strip_prefix('@').unwrap_or("");
        let kind=if separator {"separator"} else if !submenu.is_empty() {"submenu"} else {"item"};
        let height=if separator {9} else {25};
        let action=MenuAction {
            title: if separator { "".into() } else {title.into()},
            command: if !separator && submenu.is_empty() && cmd!="!" {cmd.into()} else {"".into()},
            enabled: !separator && cmd!="!" && !cmd.is_empty(),
            entry_kind: kind.into(),
            shortcut: shortcut.into(),
            submenu: submenu.into(),
            top,
            height,
        };
        top+=height;
        action
    }).collect()
}

pub fn menu_height(entries: &[MenuAction]) -> i32 {
    entries.last().map(|e|e.top+e.height).unwrap_or(0)
}

pub fn menu_for(index:i32) -> Vec<MenuAction> {
    let source = match index {
        0 => r#"
New|@file-new|
Open...|!|Ctrl+O
Open Recent|@recent|
-
Save Project|!|Ctrl+S
Save Project As...|!|
-
Import Wizard...|!|Ctrl+3
Export Graphs...|!|
-
Close Window|close-active|Ctrl+W
Exit|exit|
"#,
        1 => r#"
Undo|!|Ctrl+Z
Redo|!|Ctrl+Y
-
Cut|!|Ctrl+X
Copy|!|Ctrl+C
Paste|!|Ctrl+V
Delete|!|Del
-
Select All|!|Ctrl+A
Find...|!|Ctrl+F
"#,
        2 => r#"
Project Explorer|toggle-explorer|Alt+1
Object Manager|toggle-manager|Alt+8
Results Log|toggle-results|Alt+2
Command Window|!|Alt+3
-
Toolbars...|!|Ctrl+T
Status Bar|!|
-
Show Grid|!|
"#,
        3 => r#"
Import from File|@data-import|
Connect to File|!|
Re-import Directly|!|Ctrl+4
-
Sort Worksheet|!|
Filter|!|
-
Recalculate|!|
"#,
        4 => r#"
Basic 2D|@plot-2d|
Multi-Panel/Axis|!|
Contour|!|
3D and Contour|!|
-
Plot Setup...|!|
Template Library...|!|
"#,
        5 => r#"
Set Column Values...|!|
Add New Columns|!|
Move Columns|!|
-
Set as X|!|
Set as Y|!|
Set as Z|!|
-
Column Properties...|!|
"#,
        6 => r#"
Add New Sheets|!|
Duplicate Worksheet|!|
-
Worksheet Query...|!|
Unstack Columns...|!|
Pivot Table...|!|
-
Worksheet Properties...|!|
"#,
        7 => r#"
Mathematics|@analysis-math|
Fitting|@analysis-fit|
Peaks and Baseline|!|
Signal Processing|@analysis-signal|
-
Linear Fit...|!|
Nonlinear Curve Fit...|!|
"#,
        8 => r#"
Descriptive Statistics|@stats-descriptive|
Hypothesis Testing|!|
ANOVA|!|
Regression|!|
-
Statistics on Columns...|!|
"#,
        9 => r#"
Axis...|axis|
Plot Details...|plot-details|
-
Page...|!|
Layer...|!|
Theme Organizer...|!|
"#,
        10 => r#"
Fitting Function Builder...|!|F8
Fitting Function Organizer...|!|F9
-
Code Builder...|!|
Apps...|!|
Customize...|!|
"#,
        11 => r#"
Cascade|cascade|
Tile Horizontally|tile|
Tile Vertically|tile|
-
Maximize / Restore Document|maximize-doc|
Maximize / Restore Application|maximize-app|
-
Close Window|close-active|Ctrl+W
"#,
        12 => r#"
Origin Help (reference)|!|F1
Learning Center...|!|
App Center...|!|F10
-
About OpenCalc|about|
"#,
        13 => r#"
Options...|!|Ctrl+U
Theme Organizer...|!|F7
-
Custom Menu Organizer...|!|
System Variables...|!|
-
Reset Workspace...|!|
"#,
        14 => r#"
Data Connector...|!|
Manage Connectors...|!|
-
Database Query...|!|
"#,
        15 => r#"
Text...|!|
Legend...|!|
Axis...|axis|
-
Function Plot...|!|
"#,
        16 => r#"
Quick Fit...|!|
Statistics...|!|
Integrate...|!|
FFT...|!|
-
Vertical Cursor...|!|
"#,
        _ => "",
    };
    parse_menu(source)
}

pub fn submenu_for(key:&str) -> Vec<MenuAction> {
    let source=match key {
        "file-new" => r#"
Workbook|new-book|Ctrl+N
Graph|new-graph|
Notes|new-notes|
-
Matrixbook|!|
Function Plot|!|
"#,
        "recent" => "No recent projects|!|",
        "data-import" => r#"
Import Wizard...|!|Ctrl+3
Single ASCII...|!|Ctrl+K
Excel...|!|
CSV...|!|
"#,
        "plot-2d" => r#"
Line|new-graph|
Scatter|new-graph|
Line + Symbol|new-graph|
Column|new-graph|
Area|new-graph|
"#,
        "analysis-math" => "Differentiate...|!|\nIntegrate...|!|\nNormalize Columns...|!|",
        "analysis-fit" => "Linear Fit...|!|\nPolynomial Fit...|!|\nNonlinear Curve Fit...|!|",
        "analysis-signal" => "FFT...|!|\nSmooth...|!|\nDigital Filter...|!|",
        "stats-descriptive" => "Statistics on Columns...|!|\nStatistics on Rows...|!|",
        _ => "",
    };
    parse_menu(source)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn menu_header_changes_with_active_document() {
        let mut w=Workspace::demo();
        assert!(w.menu_headers.iter().any(|h| h.title.as_str()=="Worksheet"));
        assert!(w.menu_headers.iter().any(|h| h.title.as_str()=="Preferences"));
        w.activate(2);
        assert!(w.menu_headers.iter().any(|h| h.title.as_str()=="Gadgets"));
        assert!(!w.menu_headers.iter().any(|h| h.title.as_str()=="Column"));
    }

    #[test] fn menu_rows_and_submenus() {
        let file=menu_for(0);
        assert!(file.iter().any(|entry| entry.submenu.as_str()=="file-new"));
        assert!(file.iter().any(|entry| entry.entry_kind.as_str()=="separator"));
        assert!(menu_height(&file)>0);
        assert!(submenu_for("file-new").iter().any(|e| e.command.as_str()=="new-book"));
    }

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
