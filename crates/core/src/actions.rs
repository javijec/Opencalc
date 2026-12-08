//! Implemented commands shared by every frontend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    NewBook, NewGraph, NewNotes, CloseActive, Exit, ToggleExplorer,
    ToggleManager, ToggleResults, Cascade, Tile, MaximizeDoc, MaximizeApp,
}
impl Command {
    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "new-book" => Self::NewBook, "new-graph" => Self::NewGraph,
            "new-notes" => Self::NewNotes, "close-active" => Self::CloseActive,
            "exit" => Self::Exit, "toggle-explorer" => Self::ToggleExplorer,
            "toggle-manager" => Self::ToggleManager, "toggle-results" => Self::ToggleResults,
            "cascade" => Self::Cascade, "tile" => Self::Tile,
            "maximize-doc" => Self::MaximizeDoc, "maximize-app" => Self::MaximizeApp,
            _ => return None,
        })
    }
}
pub fn working_command(command: &str) -> bool { Command::parse(command).is_some() }
