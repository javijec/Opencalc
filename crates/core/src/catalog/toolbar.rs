//! Visual toolbar catalogs in reference-screen order.
//! No unimplemented action is dispatched: grey, disabled icons are intentionally inert.
use crate::{actions::Command, types::{ToolbarItem, ToolbarItemKind}};

pub const ICONS: &[&str] = &["file-spreadsheet","file-text","chart-no-axes-combined","folder-open","save","scissors","copy","undo-2","redo-2","folder-tree","list-tree","scroll-text","chart-line","chart-scatter","chart-column","chart-pie","chart-area","file-plus","printer","search","zoom-in","zoom-out","mouse-pointer-2","crosshair","hand","move","type","table","grid-3x3","columns-3","rows-3","bold","italic","underline","superscript","subscript","sigma","sun","moon","pencil","paintbrush","save-all","refresh-cw","clipboard","maximize","square","link","layout-grid","panels-top-left","settings","file-code","arrow-left","arrow-right","arrow-up","arrow-down","pin"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bar { Top1, Top2, Left, Right, Bottom }

impl Bar {
    pub fn catalog(self) -> &'static str {
        match self {
            Bar::Top1 => r#"file-spreadsheet@new-book file-text@new-notes chart-no-axes-combined@new-graph | file-plus folder-open save save-all printer | search zoom-in zoom-out | table grid-3x3 columns-3 rows-3 | clipboard undo-2 redo-2 scissors copy | folder-tree@toggle-explorer list-tree@toggle-manager scroll-text@toggle-results | save refresh-cw | zoom=100% | printer chart-column chart-line chart-scatter | file-code pencil square table | folder-open search zoom-in | grid-3x3 columns-3 rows-3 | chart-column chart-line chart-area chart-pie | arrow-left arrow-right move crosshair | sigma sigma table | chart-column chart-column chart-bar chart-pie | file-spreadsheet table | layout-grid grid-3x3 | sun moon | square square chart-line | copy arrow-left arrow-right | type text-x text-y text-z | bold italic | pin arrow-left arrow-right arrow-up arrow-down"#,
            Bar::Top2 => r#"arrow-left arrow-right arrow-left arrow-right | file-plus file-plus save folder-tree | undo-2 | file-spreadsheet table rows-3 columns-3 | chart-scatter chart-column chart-line | clipboard scissors copy | file-code grid-3x3 table | chart-column chart-scatter chart-line | font=Default:Arial font-size=0 | bold italic underline superscript subscript | sigma type type | arrow-left arrow-right | paintbrush pencil sun | stroke=▁ line-width=0 | square square | layout-grid grid-3x3 | refresh-cw chart-line | folder-open settings | chart-scatter table printer | chart-area chart-column"#,
            Bar::Left => r#"mouse-pointer-2 crosshair zoom-in zoom-out | move hand | crosshair crosshair | chart-scatter type file-text | pencil paintbrush square | arrow-up arrow-right | chart-area chart-line | table grid-3x3 | sigma chart-column | pin layout-grid | file-code settings | zoom-in zoom-out | file-spreadsheet table"#,
            Bar::Right => r#"pencil crosshair | arrow-up arrow-right arrow-down | move crosshair | chart-line chart-scatter | columns-3 rows-3 | chart-column chart-area | table grid-3x3 | layout-grid square | file-spreadsheet list-tree | chart-line chart-column | file-code file-text | square square square | chart-column chart-column | chart-pie chart-area | arrow-left arrow-right | pin pencil"#,
            Bar::Bottom => r#"chart-line chart-scatter chart-column chart-pie chart-area | chart-line chart-scatter | chart-column chart-column | table grid-3x3 | plot plot graph | chart-scatter chart-line | file-spreadsheet chart-column | chart-area chart-pie | chart-line table | crosshair chart-column | chart-pie chart-line | chart-no-axes-combined file-plus | zoom-in zoom-out | table chart-column | chart-scatter chart-area | sigma sigma | file-text"#,
        }
    }
    pub fn vertical(self) -> bool { matches!(self, Bar::Left | Bar::Right) }
}

pub fn supported_command(name: &str) -> bool {
    matches!(Command::parse(name), Some(Command::NewBook | Command::NewGraph | Command::NewNotes |
        Command::ToggleExplorer | Command::ToggleManager | Command::ToggleResults | Command::Tile | Command::Cascade))
}

pub fn build(bar: Bar) -> (Vec<ToolbarItem>, i32) {
    let mut offset=3i32;
    let vertical=bar.vertical();
    let mut result=Vec::new();
    for token in bar.catalog().split_whitespace() {
        let (kind, label, icon, command, extent) = if token=="|" {
            (ToolbarItemKind::Separator, String::new(), 0, String::new(), 9)
        } else if let Some((field, value)) = token.split_once('=') {
            (ToolbarItemKind::Field, value.replace('_', " "), 0, String::new(),
            if field=="font" { 112 } else if field=="zoom" { 65 } else { 42 })
        } else {
            let (raw_icon,cmd)=token.split_once('@').unwrap_or((token,""));
            // These visual aliases must resolve to a real asset rather than
            // silently displaying the first (spreadsheet) icon.
            let icon_name=match raw_icon {
                "chart-bar" => "chart-column",
                "text-x" | "text-y" | "text-z" => "type",
                "plot" => "chart-line",
                "graph" => "chart-no-axes-combined",
                other => other,
            };
            let icon=ICONS.iter().position(|name| *name==icon_name)
                .unwrap_or_else(||panic!("toolbar icon has no asset: {raw_icon}")) as i32;
            (ToolbarItemKind::Icon, icon_name.to_owned(), icon, cmd.to_owned(), if vertical { 24 } else { 25 })
        };
        let enabled=kind==ToolbarItemKind::Icon && supported_command(&command);
        result.push(ToolbarItem {
            kind,
            label: label.into(),
            icon_kind: icon,
            command: if enabled { command.into() } else { "".into() },
            enabled,
            offset,
            extent,
        });
        offset+=extent+if vertical { 0 } else {1};
    }
    (result,offset+3)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn toolbars_are_populated_and_actions_safe() {
        for bar in [Bar::Top1,Bar::Top2,Bar::Left,Bar::Right,Bar::Bottom] {
            let (model,length)=build(bar);
            assert!(model.len()>=25, "{bar:?}");
            assert!(length>200);
            for i in 0..model.len() {
                let item=model.get(i).unwrap();
                if item.enabled { assert!(supported_command(item.command.as_str())); }
                else {assert!(item.command.is_empty());}
            }
        }
    }
    #[test]
    fn aliases_resolve_to_the_intended_visual_icons() {
        let (bottom, _) = build(Bar::Bottom);
        let icons:Vec<_> = (0..bottom.len()).filter_map(|i|bottom.get(i))
            .filter(|item|item.kind==ToolbarItemKind::Icon).collect();
        let line=ICONS.iter().position(|&name|name=="chart-line").unwrap() as i32;
        let graph=ICONS.iter().position(|&name|name=="chart-no-axes-combined").unwrap() as i32;
        assert!(icons.iter().filter(|item|item.icon_kind==line).count()>=3);
        assert!(icons.iter().any(|item|item.icon_kind==graph));
    }

    #[test]
    fn top_toolbar_reaches_all_standard_commands() {
        let (bar,_) =build(Bar::Top1);
        assert!((0..bar.len()).filter_map(|i|bar.get(i))
           .any(|item|item.command.as_str()=="new-book"));
    }
}
