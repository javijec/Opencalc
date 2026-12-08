//! Domain identity is independent of the presentation geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DocumentId(pub i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentKind { Workbook, Graph, Notes }
impl DocumentKind {
    pub fn as_str(self) -> &'static str {
        match self { Self::Workbook => "workbook", Self::Graph => "graph", Self::Notes => "notes" }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document { pub id: DocumentId, pub name: String, pub kind: DocumentKind }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Geometry { pub px: i32, pub py: i32, pub w: i32, pub h: i32 }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentWindow {
    pub document: Document,
    pub geometry: Geometry,
    pub z: i32,
    pub active: bool,
    pub minimized: bool,
    pub maximized: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetRow { pub index: i32, pub x: String, pub y: String, pub z: String }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuHeader { pub id: i32, pub title: String, pub offset: i32, pub width: i32 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuEntryKind { Item, Submenu, Separator }
impl MenuEntryKind {
    pub fn as_str(self) -> &'static str {
        match self { Self::Item => "item", Self::Submenu => "submenu", Self::Separator => "separator" }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuAction {
    pub title: String, pub command: String, pub enabled: bool, pub checked: bool,
    pub entry_kind: MenuEntryKind, pub shortcut: String, pub submenu: String, pub top: i32, pub height: i32,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlotTile { pub title: String, pub col: i32, pub row: i32, pub icon_kind: i32 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarItemKind { Icon, Field, Separator }
impl ToolbarItemKind {
    pub fn as_str(self) -> &'static str {
        match self { Self::Icon => "icon", Self::Field => "field", Self::Separator => "separator" }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolbarItem {
    pub label: String, pub command: String, pub icon_kind: i32,
    pub offset: i32, pub extent: i32, pub kind: ToolbarItemKind, pub enabled: bool,
}
