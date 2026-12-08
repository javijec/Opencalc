//! Reference menu definitions, independent of frontend widgets.
use crate::{actions::working_command, types::{MenuHeader, MenuAction, MenuEntryKind}};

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
        let kind=if separator {MenuEntryKind::Separator} else if !submenu.is_empty() {MenuEntryKind::Submenu} else {MenuEntryKind::Item};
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
            entry_kind: kind,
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


#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::plots::*;
    #[test] fn menu_header_changes_with_active_document() {
        let mut w = crate::workspace::Workspace::demo();
        let headers = headers_for(w.active().unwrap().document.kind.as_str());
        assert!(headers.iter().any(|h| h.title == "Worksheet"));
        assert!(headers.iter().any(|h| h.title == "Preferences"));
        w.activate(crate::types::DocumentId(2));
        let headers = headers_for(w.active().unwrap().document.kind.as_str());
        assert!(headers.iter().any(|h| h.title == "Gadgets"));
        assert!(!headers.iter().any(|h| h.title == "Column"));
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
                    if entry.entry_kind==MenuEntryKind::Submenu {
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
        assert!(edit.iter().filter(|e|e.entry_kind!=MenuEntryKind::Separator).all(|e|!e.enabled));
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
                      || entry.entry_kind==MenuEntryKind::Submenu,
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
        assert!(file.iter().any(|e|e.title.as_str()=="Recent Exports" && e.entry_kind==MenuEntryKind::Submenu));
        assert!(edit.iter().any(|e|e.title.as_str()=="Paste Link Transpose"));
        assert!(edit.iter().any(|e|e.title.as_str()=="Edit Mode" && e.shortcut.as_str()=="Ctrl+Alt+B"));
        assert!(file.len()>25 && edit.len()>30);
    }

    #[test] fn menu_rows_and_submenus() {
        let file=menu_for(0);
        assert!(file.iter().any(|entry| entry.submenu.as_str()=="file-new"));
        assert!(file.iter().any(|entry| entry.entry_kind==MenuEntryKind::Separator));
        assert!(menu_height(&file)>0);
        assert!(submenu_for("file-new").iter().any(|e| e.command.as_str()=="new-book"));
    }


}
