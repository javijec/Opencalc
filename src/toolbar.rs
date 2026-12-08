//! Slint toolbar projection. Catalog and command availability are in opencalc-core.
pub use opencalc_core::catalog::toolbar::Bar;
use crate::ToolbarItem;
use slint::{ModelRc, VecModel};
use std::rc::Rc;

pub fn build(bar: Bar) -> (ModelRc<ToolbarItem>, i32) {
    let (items, length) = opencalc_core::catalog::toolbar::build(bar);
    let items: Vec<_> = items.into_iter().map(|v| ToolbarItem {
        label: v.label.into(), command: v.command.into(), icon_kind: v.icon_kind,
        offset: v.offset, extent: v.extent, kind: v.kind.as_str().into(), enabled: v.enabled,
    }).collect();
    (ModelRc::from(Rc::new(VecModel::from(items))), length)
}
