//! In-memory document model for OpenCalc's visual-only first phase.
use crate::{DocumentInfo, MenuHeader, MenuAction, PlotTile, SheetRow};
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

    /// Keep the Rust document model as the single source of window positions.
    pub fn move_document(&mut self, id: i32, x: i32, y: i32) {
        for i in 0..self.documents.row_count() {
            if let Some(mut d) = self.documents.row_data(i) {
                if d.id == id && !d.maximized {
                    d.px = x;
                    d.py = y;
                    self.documents.set_row_data(i, d);
                    break;
                }
            }
        }
    }

    pub fn tile(&mut self, width: i32, height: i32) {
        let n = self.documents.row_count();
        if n == 0 || width <= 0 || height <= 0 { return; }
        let cols = (if n < 3 { n } else { 2 }).min(width as usize);
        let rows = n.div_ceil(cols);
        // Partition at cell boundaries so integer remainders never escape the viewport.
        let boundary = |i: usize, count: usize, extent: i32| {
            (i as i64 * i64::from(extent) / count as i64) as i32
        };
        for i in 0..n {
            if let Some(mut d) = self.documents.row_data(i) {
                let col = i % cols;
                let row = i / cols;
                d.px = boundary(col, cols, width);
                d.py = boundary(row, rows, height).min(height - 1);
                d.w = (boundary(col + 1, cols, width) - d.px).max(1);
                d.h = (boundary(row + 1, rows, height) - d.py).max(1);
                d.minimized = false;
                d.maximized = false;
                self.documents.set_row_data(i, d);
            }
        }
    }

    pub fn cascade(&mut self, width: i32, height: i32) {
        if width <= 0 || height <= 0 { return; }
        let n = self.documents.row_count();
        if n == 0 { return; }
        let steps = n.saturating_sub(1).max(1) as i64;
        // Reserve room for window contents; reduce staggering in narrow workspaces.
        let margin_x = 20.min(width / 10);
        let margin_y = 20.min(height / 10);
        let step_x = 30.min(i64::from((width / 3 - margin_x).max(0)) / steps) as i32;
        let step_y = 30.min(i64::from((height / 3 - margin_y).max(0)) / steps) as i32;
        for i in 0..n {
            if let Some(mut d) = self.documents.row_data(i) {
                d.px = margin_x + i as i32 * step_x;
                d.py = margin_y + i as i32 * step_y;
                d.w = d.w.clamp(1, width - d.px);
                d.h = d.h.clamp(1, height - d.py);
                d.minimized = false;
                d.maximized = false;
                self.documents.set_row_data(i, d);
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
        _ => &[0,1,2,3,4,5,6,17,7,8,9,10,13,14,11,12],
    };
    let mut position=25;
    ids.iter().map(|&id| {
        let (title,width) = match id {
            0 => ("File",44), 1 => ("Edit",46), 2 => ("View",52),
            3 => ("Data",54), 4 => ("Plot",47), 5 => ("Column",73),
            6 => ("Worksheet",103), 17 => ("Restructure",96),
            7 => ("Analysis",79), 8 => ("Statistics",82), 9 => ("Format",63),
            10 => ("Tools",57), 11 => ("Window",70),
            12 => ("Help",47), 13 => ("Preferences",105),
            14 => ("Connectivity",111), 15 => ("Insert",53),
            16 => ("Gadgets",69), _ => ("Other",72)
        };
        let header=MenuHeader { id, title: title.into(), offset: position, width };
        position+=width;
        header
    }).collect()
}

// Only implemented actions can be enabled. Unknown or UI-only commands are grey
// and non-interactive, even if a menu definition accidentally labels them active.
pub fn working_command(command: &str) -> bool {
    matches!(command,
        "new-book" | "new-graph" | "new-notes" |
        "close-active" | "exit" |
        "toggle-explorer" | "toggle-manager" | "toggle-results" |
        "cascade" | "tile" | "maximize-doc" | "maximize-app")
}

// A submenu may be opened only if it contains a working action.
fn working_submenu(key: &str) -> bool {
    matches!(key, "file-new" | "plot-2d")
}

// Each row: label|command|shortcut. "!" and "~" are unavailable.
// "@name" opens a submenu, if implemented. A dash inserts a separator.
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
        let height=if separator {9} else {27};
        let enabled = !separator && if submenu.is_empty() {
            working_command(cmd)
        } else {
            working_submenu(submenu)
        };
        let action=MenuAction {
            title: if separator { "".into() } else {title.into()},
            command: if enabled && submenu.is_empty() {cmd.into()} else {"".into()},
            enabled,
            checked: matches!(title,
                "Status Bar" | "Mini Toolbars" | "Apps" | "Actively Update Plots" |
                "Snap Windows" | "Use Online Help" | "1 Book1"),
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

// Enabled View-panel commands reflect the actual application visibility.
pub fn menu_with_view_state(index: i32, explorer: bool, manager: bool, results: bool) -> Vec<MenuAction> {
    let mut entries=menu_for(index);
    if index==2 {
        for entry in &mut entries {
            match entry.title.as_str() {
                "Project Explorer" => entry.checked=explorer,
                "Object Manager" => entry.checked=manager,
                "Results Log" => entry.checked=results,
                _ => {}
            }
        }
    }
    entries
}

pub fn menu_height(entries: &[MenuAction]) -> i32 {
    entries.last().map(|e|e.top+e.height).unwrap_or(0)
}

pub fn menu_for(index:i32) -> Vec<MenuAction> {
    let source = match index {
        // OriginPro 2026b Learning Edition File/Edit menu screenshots.
        // "~" and "!" are both displayed as disabled until implemented.
        0 => r#"
New|@file-new|
Sample Projects...|~|
Clone current Project...|~|
-
Open...|~|Ctrl+O
Open From Cloud...|~|
Append...|~|
Close|close-active|
-
Save Project|~|Ctrl+S
Save Project As...|~|
Save Project to Cloud...|~|
-
Save Window As...|~|Ctrl+\ Ctrl+W
Save Template As...|~|
-
Save Workbook As Analysis Template...|~|
Add Word Bookmarks to Analysis Template...|~|
Batch Processing...|~|
-
Print...|~|Ctrl+P
Print Preview|~|
Page Setup...|~|
-
Export|@file-export|
Recent Exports|@recent-exports|
-
Recent Books|@recent-books|
Recent Graphs|@recent-graphs|
Recent Projects|@recent-projects|
-
Properties...|~|Ctrl+Alt+P
-
Exit|exit|
"#,
        1 => r#"
Cannot undo|!|Ctrl+Z
Redo|!|Ctrl+Y
-
Repeat last Action|~|Ctrl+Backspace
Reopen Last Analysis Dialog...|!|Ctrl+Shift+Backspace
-
Cut|!|Ctrl+X
Copy|@edit-copy|
Paste|~|Ctrl+V
Paste (Insert)|!|
Paste Transpose|!|
-
Paste Link|!|Ctrl+Alt+V
Paste Link Transpose|!|
Paste Special|!|
-
Select...|~|
-
Insert|!|
Delete|!|
-
Clear|!|Delete
Remove Links...|~|
Edit Bad Cell Formula...|~|
Remove Operations for|@edit-remove-operations|
-
Set As Begin|!|
Set As End|!|
Reset to Full Range|!|
-
Find in Project Files...|~|Ctrl+Shift+F12
-
Project Browser...|~|F3
Find in Sheet...|~|Ctrl+F
Replace...|~|Ctrl+H
Go to...|~|Ctrl+G
Merge (Embedded) Graphs...|~|
-
Edit Mode|~|Ctrl+Alt+B
"#,
        2 => r#"
Toolbars...|!|Ctrl+T
Hide Toolbars|!|Ctrl+Alt+R
Reset Workspace|!|
-
Status Bar|!|
Mini Toolbars|!|Ctrl+Shift+T
-
Formula Bar|!|Ctrl+Alt+F
Highlight Formula/Linked Cells|!|Ctrl+E
Show Formulas|!|Ctrl+Grave
-
Command Window|!|Alt+3
Code Builder|!|Alt+4
-
Apps|!|Alt+9
Project Explorer|toggle-explorer|Alt+1
Object Manager|toggle-manager|Alt+8
View Windows|@view-windows|
-
Results Log|toggle-results|Alt+2
View Mode|@view-mode|
-
Messages Log|!|Alt+6
Smart Hint Log|!|Alt+7
-
Actively Update Plots|!|
-
Arrange Graphs|!|
Page Break Preview Lines|!|
Unfreeze/Freeze Panes|!|Ctrl+Shift+F
Column List View|!|Ctrl+W
"#,
        3 => r#"
Connect to File|@connect-file|
Connect to Cloud...|!|
Connect to Web...|!|
Connect to Database|@connect-db|
-
Connect Multiple Files...|!|
-
Clone Import...|!|
Re-Import Directly|!|Ctrl+4
Re-Import...|!|
Import All Connected Data|!|
-
Import From File|@data-import|
Show Select Filter dialog|!|
-
Define Name...|!|Ctrl+L
Name Manager...|!|Ctrl+F3
-
Recent Imports|!|Ctrl+\ Ctrl+I
Recent Data Imports|@recent-data-imports|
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
Set As|@column-set-as|
Set as Categorical|!|
-
Set Column Values...|!|Ctrl+Q
Set Multiple Columns Values...|!|Ctrl+Shift+Q
-
Fill with User Formula|@column-fill-formula|
Fill Column With|@column-fill|
-
Flash Fill|!|Ctrl+Shift+E
Smart Formula|!|Ctrl+Shift+Enter
-
Set Sampling Interval...|!|
Show X Column...|!|
-
Add New Columns...|!|Ctrl+Alt+D
Select Columns...|!|
-
Filter|@column-filter|
Mask|@column-mask|
Mask Cells by Condition...|!|
-
Text to Columns...|!|
Reverse Order|!|
-
Hide/Unhide Columns|@column-hide|
Move Columns|@column-move|
Swap Columns...|!|
-
Slide Show of Dependent Graphs|!|
Add or Update Sparklines...|!|
"#,
        6 => r#"
Sort Range|@worksheet-sort-range|
Sort Columns|@worksheet-sort-columns|
Sort Worksheet|@worksheet-sort|
Sort Columns by Label...|!|
-
Clear Worksheet...|!|
-
Worksheet Script...|!|
Worksheet Query...|!|
-
Copy Columns to...|!|
Convert to Mirror Columns...|!|
Create Mirror Columns from Similar Sheets...|!|
-
Reduce to Evenly Spaced X...|!|
Reduce Duplicate X Data...|!|
Reduce by Group...|!|
Remove/Combine Duplicated Rows...|!|
Reduce Columns...|!|
Reduce Rows...|!|
-
Convert to XYZ...|!|
Convert to Matrix|@worksheet-matrix|
Conditional Formatting|@worksheet-conditional|
-
Most Recently Used Items|!|
"#,
        7 => r#"
Pause Auto Recalculate|!|Ctrl+0
-
Mathematics|@analysis-math|
Fitting|@analysis-fit|
Signal Processing|@analysis-signal|
Peaks and Baseline|@analysis-peaks|
-
Predictive Modeling Advisor...|!|
-
1 Smooth: <default>...|!|
2 Trace Interpolation: <Last used>...|!|
3 Trace Interpolation: <default>...|!|
"#,
        8 => r#"
Stats Advisor...|!|
-
Descriptive Statistics|@stats-descriptive|
Hypothesis Testing|@stats-hypothesis|
Regression|@stats-regression|
ANOVA|@stats-anova|
Nonparametric Tests|@stats-nonparametric|
Survival Analysis|@stats-survival|
Multivariate Analysis|@stats-multivariate|
Power and Sample Size|@stats-power|
Quality Improvement|@stats-quality|
Time Series|@stats-time-series|
-
ROC Curve...|!|
-
Most Recently Used Items|!|
"#,
        9 => r#"
Workbook...|!|Alt+Enter
Worksheet...|!|F4
Column...|!|
Cell...|!|
-
Snap to Grid|!|
Merge cells|!|Ctrl+R
Object Properties...|!|
"#,
        10 => r#"
App Center...|!|F10
Template Center...|!|
-
Fitting Function Builder...|!|F8
Fitting Function Organizer...|!|F9
Search Functions...|!|
-
Protection|@tools-protection|
Package Manager...|!|
Virtual Matrix Manager...|!|
-
X-Function Builder...|!|
X-Function Script Samples...|!|
-
Copy Origin Sub-VI to LabVIEW vi.lib\addons...|!|
-
LaTeX Extensions...|!|
-
Digitizer...|!|
Video Builder...|!|
"#,
        11 => r#"
Cascade|cascade|
Tile Horizontally|tile|
Tile Vertically|tile|
Arrange Icons|!|
-
Arrange Windows...|!|
Undo Positioning (minimize, drag out etc)|!|Ctrl+Shift+Z
Snap Windows|!|Ctrl+F12
-
Float Windows|@window-float|
Retract Floating Windows|!|Ctrl+Shift+F9
Float Active Window|!|Ctrl+F9
-
Hide All Windows|!|
Return to Last Window|!|Ctrl+Alt+Z
-
Seesaw|!|Ctrl+Alt+X
Remove Shortcuts|!|Alt+F8
-
Refresh|!|F5
Duplicate|!|Ctrl+\ Ctrl+D
Split|!|
-
Properties...|!|Alt+Enter
-
Command Window|!|Alt+3
Script Window|!|Shift+Alt+3
-
Folders|@window-folders|
-
1 Book1|!|
"#,
        12 => r#"
Use Online Help|!|
Origin|@help-origin|
Programming|@help-programming|
-
Startup Dialog...|!|Ctrl+F8
Learning Center...|!|F11
Training Videos|@help-videos|
Other Resources|@help-resources|
-
Open Folder|@help-open-folder|
-
Get Help Files/Check for Updates...|!|
Register on-line...|!|
-
Send Feedback...|!|
Invite a colleague to try Origin...|!|
-
Activate License...|!|
Deactivate License...|!|
Change Language...|!|
-
Reactivate All Hints|!|
Reactivate Reminder Messages|!|
-
About Origin...|!|
"#,
        13 => r#"
Options...|!|Ctrl+U
Graph Options...|!|
System Variables...|!|
3D OpenGL Settings...|!|
-
Dark Mode|!|
-
Custom Menu Organizer...|!|
Key Chords...|!|Ctrl+Alt+K
GUI Mode|@prefs-gui|
Customize Floating Window Menus...|!|
-
Import Filters Manager...|!|
Theme Organizer...|!|F7
-
Color Manager...|!|Ctrl+Shift+O
Report Style...|!|
Text Styles Manager...|!|
Special Default Fonts...|!|
-
Set Group Folder Location...|!|
Group Folder Manager...|!|
Transfer User Files...|!|
-
Protect Sheet Options...|!|
"#,
        14 => r#"
MATLAB Console...|!|
R Console...|!|
Rserve Console...|!|
Mathematica Link...|!|
-
Python Console...|!|Ctrl+Shift+P
New untitled.py...|!|
Open Default Python Functions...|!|
Open examples.py...|!|
Open...|!|
Python Packages...|!|
"#,
        15 => r#"
Text...|!|
Legend...|!|
Axis...|axis|
-
Function Plot...|!|
"#,
        17 => r#"
Join Worksheets by Label...|!|
Join Two Sheets by Column...|!|
Join Multiple Sheets by Column...|!|
-
Append Worksheet...|!|
Stack Worksheets...|!|
-
Split Columns...|!|
Split Worksheet...|!|
Split Workbooks...|!|
-
Pivot Table...|!|
Stack Columns...|!|
Unstack Columns...|!|
-
Time Series Pivot...|!|
Unstack by Time Interval...|!|
-
Transpose...|!|
-
Most Recently Used Items|!|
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
        "file-export" => "Export Graphs...|~|\nExport ASCII...|~|\nExport Worksheet...|~|",
        "recent-exports" => "No recent exports|!|",
        "recent-books" => "No recent books|!|",
        "recent-graphs" => "No recent graphs|!|",
        "recent-projects" => "No recent projects|!|",
        "edit-copy" => "Copy|~|Ctrl+C\nCopy as HTML...|~|",
        "edit-remove-operations" => "Selected Columns|~|\nEntire Sheet|~|",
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


pub const PLOT_CATEGORY_LABELS: [&str; 13] = [
    "Recently Used", "Basic 2D", "Bar, Pie, Area",
    "Multi-Panel, Multi-Axis", "Multi-Column Browser", "Statistical",
    "Contour, Heatmap", "Map", "Specialized", "Categorical",
    "3D", "Function Plot", "Extended Templates",
];

// Rows separated by newlines; semicolons separate adjacent tiles.
// Labels transcribed from screenshots supplied by the user.
pub fn plot_tiles_for(category: i32) -> Vec<PlotTile> {
    const ROWS: [&str; 13] = [
r#"Line"#,
r#"Scatter;Scatter Central;Column Scatter;Y Error;X Y Error;Error Band;Scatter + Rug;Bubble;Color Mapped;Bubble + Color Mapped
Line;Horizontal Step;Vertical Step;Spline;Line + Symbol;Line Series;Before - After;2 Point Segment;3 Point Segment;Spline Connected
Lollipop Plot;Vertical Drop Line;Density Dots;Color Dots;Colormapped Line Series;Stacked Lines by Y Offsets;Row-wise..."#,
r#"Column;Column + Label;Bar;Stacked Column;Stacked Bar;100% Stacked Column;100% Stacked Bar;Floating Column;Floating Bar;Spiral Bar Chart
3D Pie;2D Pie;Doughnut;Pie of Pie;Bar of Pie;Doughnut of Pie;100 Total Wedges Doughnut;Variable Radius Pie;Variable Radius Doughnut;Kite Diagram
Area;Stacked Area;100% Stacked Area;Fill Area;Fill 2 Colors;Bullet Chart...;Vertical Bullet Chart...;Normalized Bullet Chart...
Frequency Chart..."#,
r#"Double-Y;Double-Y Column;Double-Y Column - Line
2Ys Y-Y;2Ys Column;2Ys Column - Line Symbol;3Ys Y-YY;3Ys Y-Y-Y;4Ys Y-YYY;4Ys YY-YY;Multiple Y Axes...
Double X - Independent XY;Double X - Custom Formula;Double X - Shared Y;Arrhenius
Vertical 2 Panels;Horizontal 2 Panels;4 Panels;9 Panels;Stacked Panels...;Multiple Panels...
Zoom"#,
r#"Black Lines Browser;Color Lines Browser;Histogram Browser;Stacked Lines Browser;Stacked Panels Browser..."#,
r#"Box Chart;Interval Plot;Bar Chart;Box Overlap;Box Normal;Half Box;Bar Overlap;Bar Normal;Scatter Interval;2Ys Box
Histogram;Histogram + Rug;Histogram + Probability...;Multi-Panel Histogram;Distribution;Distribution + Rug;Histogram with Labels;Stacked Histograms;Population Pyramid;Marginal Histograms
Violin Plot;Violin with Box;Violin with Point;Violin with Quartile;Violin with Stick;Split Violin;Half Violin;Ridgeline Chart;Beeswarm Plot;Marginal Box Charts
Scatter Matrix...;Correlation Plot...;Paired Comparison Plot...;Dot Plot;Stacked Dot Plots;Bridge Chart;Stacked Bridge Chart;Stacked Total Bridge Chart;Horizontal Bridge Chart;Grouped Marginal Plot...
Pareto Chart - Binned Data...;Pareto Chart - Raw Data...;Cause and Effect Diagram...;QC (X-bar R) Chart;Control Charts...;Multi-Vari Chart...;Variability Chart...;Symmetry Plot;Run Chart
Probability Plot...;Q-Q Plot...;CDF Plot;Interaction Plot...;Main Effects Plot;Bland - Altman..."#,
r#"Contour - Color Fill;Contour - B/W Lines + Labels;Gray Scale Map;Contour - Categorical Z;Overlaid Contour Plot...;Contour Profiles;Image Profiles
Heatmap...;Heatmap with Labels...;Heatmap with Dendrogram...;Split Heatmap...;Heatmap with Split Tiles...
Polar Contour θ(X) r(Y);Polar Contour r(X) θ(Y);Polar HeatMap θ(X)r(Y);Ternary Contour;Ternary Overlaid Contour;2D Kernel Density..."#,
r#"Bar Map;Pie Map;Tile Grid Map...;Sankey Map;Stiff Map..."#,
r#"Vector XYAM;Vector XYXY;Ternary;Ternary Line + Symbol;Ternary Line;Ternary Vector;Right-Triangle Ternary;Piper...;Durov...;Stiff...
Radar;Radar Line Fill;Radar Line;Radar Symbol;Polar θ(X) r(Y);Polar r(X) θ(Y);Polar Line + Symbol θ,r;Polar Line + Symbol r,θ;Polar Line + Symbol θ,r;Polar Line + Symbol r,θ
Wind Rose - Binned Data;Wind Rose - Raw Data...;Stacked Radial Plot;Radial Bar Plot;Radial Stacked Bar Plot;Polar Bar θ,r;Polar Bar r,θ;Polar Vector θrAM;Polar Vector θrθr;Compass Plot
High - Low - Close;Japanese Candlestick;OHLC Bar Chart;OHLC - Volume;Stock Line;Contour + Streamline;Contour Line + Gradient;Polar Contour + Gradient;Smith Chart"#,
r#"Grouped Scatter...;Color Mapped;Bubble + Color Mapped;Grouped Columns...;Grouped Floating Bar...;Grouped Histogram...;Grouped Dot Plots...;Grouped Stacked Dot Plots...
Grouped Box Charts - Indexed;Grouped Box Charts - Raw;Grouped Column Scatter...;Grouped Interval Plot...;Grouped Mean Bar...;Grouped Violin...;Grouped Half Violin...;Grouped Half Box...
Trellis Plot...;Double Y Trellis Plot...;Cluster Plot...
Parallel Plot;Parallel Index;Parallel Sets;Parallel Set with Weight;Sankey;Alluvial;Chord Diagram;Chord Diagram with Ratio;Ribbon Chart;100% Ribbon Chart
Sunburst;Treemap;Circular Packing...;Hierarchical Edge Bundling;Network..."#,
r#"3D Scatter;3D Scatter + Z Error Bar;3D Line;3D Trajectory;3D Vector XYZ XYZ;3D Vector XYZ dXdYdZ;3D Ribbons;3D Walls;3D Stacked Walls;3D 100% Stacked Walls
3D Waterfall;Y Color Mapped 3D Waterfall;Z Color Mapped 3D Waterfall;3D Wire Frame;3D Wire Surface;3D Colormap Surface;Surface with Projection;3D Color Fill Surface;3D X Constant with Base;3D Y Constant with Base
3D Bars;3D Stacked Bars;3D 100% Stacked Bars;3D Floating Bar;XYY 3D Bars;XYY Side by Side Bars;XYY Stacked Bars;XYY 100% Stacked Bars;3D Ternary Colormap Surface;3D Tetrahedral
3D Ternary Symbol;3D Stacked Surfaces;3D Stacked Heatmaps"#,
r#"2D Plot;2D Parametric Plot;3D Plot;3D Parametric Plot"#,
r#"Triangle Heatmap (Contour,);XPS Area (Specialized);Heatmap with Significant;XRD with PDF (Specialized);Raised Relief Map (3D);Cluster Plot with Confidence;Time Series Explorer (Multi-Pane)"#
    ];
    let Ok(category)=usize::try_from(category) else {return Vec::new()};
    let Some(rows)=ROWS.get(category) else {return Vec::new()};
    rows.trim().lines().enumerate().flat_map(|(row, line)| {
        line.trim().split(';').enumerate().filter(|(_, title)| !title.trim().is_empty())
            .map(move |(col, title)| {
                // Distinct, originally drawn scientific thumbnails; these are
                // visual placeholders, not OriginLab's copyrighted icon files.
                let lower=title.to_ascii_lowercase();
                let kind=if lower.contains("pie") || lower.contains("doughnut") {3}
                    else if lower.contains("histogram") || lower.contains("bar") || lower.contains("column") {2}
                    else if lower.contains("scatter") || lower.contains("dot") || lower.contains("bubble") {1}
                    else if lower.contains("heatmap") || lower.contains("contour") {7}
                    else if lower.contains("map") {8}
                    else if lower.contains("polar") || lower.contains("radar") || lower.contains("radial") {9}
                    else if lower.contains("3d") || lower.contains("surface") {10}
                    else if lower.contains("area") || lower.contains("fill") {4}
                    else if lower.contains("box") || lower.contains("violin") {6}
                    else if lower.contains("ternary") {11}
                    else if lower.contains("sankey") || lower.contains("alluvial") {12}
                    else if lower.contains("distribution") {5}
                    else if lower.contains("vector") {13}
                    else if lower.contains("stack") {14}
                    else if lower.contains("error") || lower.contains("interval") {15}
                    else {0};
                PlotTile {
                    title: title.trim().into(),
                    col: col as i32,
                    row: row as i32,
                    icon_kind: kind,
                }
            })
    }).collect()
}

pub fn plot_content_height(category: i32) -> i32 {
    plot_tiles_for(category).iter().map(|p| p.row).max().unwrap_or(0)*106+110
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

    #[test] fn no_placeholder_command_is_dispatchable() {
        for command in ["!", "~", "preview-only", "axis", "plot-details", "save", "open", "copy", "paste", "fft", "nlsf"] {
            assert!(!working_command(command), "unexpected executable action: {command}");
        }
        assert!(working_command("new-book"));
        assert!(working_command("toggle-explorer"));
    }

    #[test] fn unimplemented_menu_actions_are_disabled_and_inert() {
        // Inspect every top-level menu and every declared submenu, including
        // visual placeholders that used to open a fake dialog.
        for id in 0..=17 {
            for entry in menu_for(id) {
                if entry.enabled {
                    if entry.entry_kind.as_str()=="submenu" {
                        assert!(working_submenu(entry.submenu.as_str()), "{}", entry.title);
                    } else {
                        assert!(working_command(entry.command.as_str()), "{}", entry.title);
                    }
                } else {
                    assert!(entry.command.is_empty(), "disabled {} has a command", entry.title);
                }
            }
        }
        for key in ["file-new","recent","file-export","recent-exports",
                    "recent-books","recent-graphs","recent-projects",
                    "edit-copy","edit-remove-operations","data-import",
                    "plot-2d","analysis-math","analysis-fit","analysis-signal",
                    "stats-descriptive"] {
            for entry in submenu_for(key) {
                if entry.enabled {
                    assert!(working_command(entry.command.as_str()));
                } else {
                    assert!(entry.command.is_empty(), "disabled {} has a command", entry.title);
                }
            }
        }
        let file=menu_for(0);
        assert!(!file.iter().find(|e|e.title.as_str()=="Open...").unwrap().enabled);
        assert!(!file.iter().find(|e|e.title.as_str()=="Recent Books").unwrap().enabled);
        assert!(file.iter().find(|e|e.title.as_str()=="New").unwrap().enabled);
        let edit=menu_for(1);
        assert!(edit.iter().filter(|e|e.entry_kind.as_str()!="separator").all(|e|!e.enabled));
    }

    #[test] fn supplied_dropdowns_are_present_and_disabled_if_unimplemented() {
        let cases = [
          (2, "Mini Toolbars", "View Windows"), (3, "Connect to File", "Name Manager..."),
          (5, "Set Column Values...", "Mask Cells by Condition..."),
          (6, "Sort Worksheet", "Conditional Formatting"),
          (17, "Join Worksheets by Label...", "Transpose..."),
          (7, "Pause Auto Recalculate", "Signal Processing"),
          (8, "Stats Advisor...", "ROC Curve..."),
          (9, "Workbook...", "Merge cells"),
          (10, "App Center...", "LaTeX Extensions..."),
          (13, "Dark Mode", "Protect Sheet Options..."),
          (14, "MATLAB Console...", "Python Packages..."),
          (11, "Cascade", "Snap Windows"),
          (12, "Use Online Help", "Reactivate Reminder Messages")
        ];
        for (id, first, last) in cases {
            let entries=menu_for(id);
            assert!(entries.iter().any(|e|e.title.as_str()==first), "missing {first} in {id}");
            assert!(entries.iter().any(|e|e.title.as_str()==last), "missing {last} in {id}");
            for entry in entries {
                if entry.enabled {
                    assert!(
                      matches!(entry.command.as_str(),"cascade"|"tile"|"toggle-explorer"|"toggle-manager"|"toggle-results")
                      || entry.entry_kind.as_str()=="submenu",
                      "unexpected active action {} in {}",
                      entry.title, id
                    );
                }
            }
        }
        let state=menu_with_view_state(2,false,true,true);
        assert!(!state.iter().find(|e|e.title.as_str()=="Project Explorer").unwrap().checked);
        assert!(state.iter().find(|e|e.title.as_str()=="Object Manager").unwrap().checked);
        assert!(state.iter().find(|e|e.title.as_str()=="Results Log").unwrap().checked);
    }

    #[test] fn plot_gallery_has_all_reference_categories() {
        assert_eq!(PLOT_CATEGORY_LABELS.len(), 13);
        assert_eq!(plot_tiles_for(0)[0].title.as_str(), "Line");
        assert!(plot_tiles_for(1).iter().any(|p|p.title.as_str()=="Scatter"));
        assert!(plot_tiles_for(2).iter().any(|p|p.title.as_str()=="Doughnut"));
        assert!(plot_tiles_for(3).iter().any(|p|p.title.as_str()=="Arrhenius"));
        assert!(plot_tiles_for(5).iter().any(|p|p.title.as_str()=="Violin Plot"));
        assert!(plot_tiles_for(10).iter().any(|p|p.title.as_str()=="3D Waterfall"));
        assert!(plot_tiles_for(11).iter().any(|p|p.title.as_str()=="3D Plot"));
        assert!(plot_tiles_for(12).iter().any(|p|p.title.as_str().contains("XRD with PDF")));
        assert!(plot_tiles_for(-1).is_empty());
        assert!(plot_tiles_for(13).is_empty());
        assert!(plot_content_height(5)>plot_content_height(0));
    }

    #[test] fn file_edit_match_reference() {
        assert_eq!(headers_for("workbook").iter().map(|h| h.title.to_string()).collect::<Vec<_>>(),
        vec!["File","Edit","View","Data","Plot","Column","Worksheet","Restructure",
             "Analysis","Statistics","Format","Tools","Preferences","Connectivity","Window","Help"]);
        let file=menu_for(0);
        let edit=menu_for(1);
        assert_eq!(file.first().unwrap().title.as_str(),"New");
        assert!(file.iter().any(|e|e.title.as_str()=="Save Workbook As Analysis Template..."));
        assert!(file.iter().any(|e|e.title.as_str()=="Recent Exports" && e.entry_kind.as_str()=="submenu"));
        assert!(edit.iter().any(|e|e.title.as_str()=="Paste Link Transpose"));
        assert!(edit.iter().any(|e|e.title.as_str()=="Edit Mode" && e.shortcut.as_str()=="Ctrl+Alt+B"));
        assert!(file.len()>25 && edit.len()>30);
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
    #[test]
    fn arrangements_use_actual_viewport_and_replace_dragged_positions() {
        let mut w = Workspace::demo();
        w.move_document(1, 900, 800);
        let moved = (0..w.documents.row_count())
            .filter_map(|i| w.documents.row_data(i)).find(|d| d.id == 1).unwrap();
        assert_eq!((moved.px, moved.py), (900, 800));
        w.tile(548, 547);
        for i in 0..2 {
            let d = w.documents.row_data(i).unwrap();
            assert_eq!((d.px, d.py, d.w, d.h), (i as i32 * 274, 0, 274, 547));
        }
        w.create("notes");
        w.tile(359, 421);
        for i in 0..w.documents.row_count() {
            let d = w.documents.row_data(i).unwrap();
            assert!(d.px >= 0 && d.py >= 0 && d.w > 0 && d.h > 0);
            assert!(d.px + d.w <= 359 && d.py + d.h <= 421);
        }
        w.move_document(1, -400, 900);
        w.toggle_maximize(1);
        w.cascade(358, 420);
        for i in 0..w.documents.row_count() {
            let d = w.documents.row_data(i).unwrap();
            assert!(d.px >= 0 && d.py >= 0 && d.w > 0 && d.h > 0);
            assert!(d.px + d.w <= 358 && d.py + d.h <= 420);
            assert!(!d.maximized && !d.minimized);
        }
        assert!(w.documents.row_data(1).unwrap().px > w.documents.row_data(0).unwrap().px);
    }

    #[test]
    fn invalid_viewport_is_ignored() {
        let mut w = Workspace::demo();
        let before = w.documents.row_data(0).unwrap();
        w.tile(0, 547);
        w.cascade(548, 0);
        let after = w.documents.row_data(0).unwrap();
        assert_eq!((before.px, before.py, before.w, before.h),
                   (after.px, after.py, after.w, after.h));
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
