//! OpenCalc: a self-contained visual workspace built with Rust and Slint.
mod workspace;
mod toolbar;
use slint::{ComponentHandle, ModelRc, SharedString};
use std::{cell::RefCell,rc::Rc};
use workspace::{menu_with_view_state, menu_height, submenu_for, plot_tiles_for, plot_content_height, Workspace};
slint::include_modules!();
use toolbar::{build as build_toolbar, Bar};
use opencalc_core::{actions::Command, types::DocumentKind};

fn update_active(ui:&OpenCalcWindow, state:&Workspace) {
    if let Some(doc)=state.active() {
        ui.set_active_name(doc.name);
        ui.set_active_kind(doc.kind);
    } else {
        ui.set_active_name(SharedString::from("No document"));
        ui.set_active_kind(SharedString::from("none"));
    }
}

fn main() -> Result<(),slint::PlatformError> {
    let ui=OpenCalcWindow::new()?;
    let state=Rc::new(RefCell::new(Workspace::demo()));
    {
        let s=state.borrow();
        ui.set_documents(ModelRc::from(s.documents.clone()));
        ui.set_rows(ModelRc::from(s.rows.clone()));
        ui.set_menu_items(ModelRc::from(s.menu_items.clone()));
        ui.set_submenu_items(ModelRc::from(s.submenu_items.clone()));
        ui.set_menu_headers(ModelRc::from(s.menu_headers.clone()));
        ui.set_plot_tiles(ModelRc::from(std::rc::Rc::new(slint::VecModel::from(plot_tiles_for(0)))));
        ui.set_plot_content_height(plot_content_height(0));
        let (t1,l1)=build_toolbar(Bar::Top1);
        let (t2,l2)=build_toolbar(Bar::Top2);
        let (tl,ll)=build_toolbar(Bar::Left);
        let (tr,lr)=build_toolbar(Bar::Right);
        let (tb,lb)=build_toolbar(Bar::Bottom);
        ui.set_top_row1(t1); ui.set_top_row1_length(l1);
        ui.set_top_row2(t2); ui.set_top_row2_length(l2);
        ui.set_left_tools(tl); ui.set_left_tools_length(ll);
        ui.set_right_tools(tr); ui.set_right_tools_length(lr);
        ui.set_bottom_tools(tb); ui.set_bottom_tools_length(lb);
        update_active(&ui,&s);
    }
    {
        let state=state.clone(); let weak=ui.as_weak();
        ui.on_menu_selected(move |index| {
            let Some(ui)=weak.upgrade() else {return};
            if index==4 {
                ui.set_selected_plot_category(0);
                ui.set_plot_tiles(ModelRc::from(std::rc::Rc::new(slint::VecModel::from(plot_tiles_for(0)))));
                ui.set_plot_content_height(plot_content_height(0));
            }
            let items=menu_with_view_state(index, ui.get_show_explorer(), ui.get_show_manager(), ui.get_show_results());
            {
                ui.set_menu_height(menu_height(&items));
                ui.set_submenu_height(0);
            }
            let s=state.borrow();
            s.menu_items.set_vec(items);
            s.submenu_items.set_vec(Vec::new());
        });
    }
    {
        let weak=ui.as_weak();
        ui.on_plot_category_selected(move |index| {
            if let Some(ui)=weak.upgrade() {
                ui.set_plot_tiles(ModelRc::from(std::rc::Rc::new(slint::VecModel::from(plot_tiles_for(index)))));
                ui.set_plot_content_height(plot_content_height(index));
            }
        });
    }
    {
        let state=state.clone(); let weak=ui.as_weak();
        ui.on_submenu_selected(move |key| {
            let items=submenu_for(key.as_str());
            if let Some(ui)=weak.upgrade() {
                ui.set_submenu_height(menu_height(&items));
            }
            state.borrow().submenu_items.set_vec(items);
        });
    }
    {
        let state=state.clone();
        let weak=ui.as_weak();
        ui.on_command(move |command| {
            let Some(ui)=weak.upgrade() else {return};
            let cmd=command.as_str();
            // Inert commands must not open placeholder dialogs, modify state,
            // or even update the status bar. Greyed-out entries never execute.
            let Some(action) = Command::parse(cmd) else { return; };
            match action {
                Command::NewBook => state.borrow_mut().create(DocumentKind::Workbook),
                Command::NewGraph => state.borrow_mut().create(DocumentKind::Graph),
                Command::NewNotes => state.borrow_mut().create(DocumentKind::Notes),
                Command::CloseActive => {let id=state.borrow().active().map(|d|d.id);if let Some(id)=id {state.borrow_mut().close(id);}},
                Command::MaximizeApp => ui.window().set_maximized(!ui.window().is_maximized()),
                Command::MaximizeDoc => {let id=state.borrow().active().map(|d|d.id);if let Some(id)=id {state.borrow_mut().toggle_maximize(id);}},
                Command::Tile => state.borrow_mut().tile(ui.get_mdi_width(), ui.get_mdi_height()),
                Command::Cascade => state.borrow_mut().cascade(ui.get_mdi_width(), ui.get_mdi_height()),
                Command::ToggleExplorer => ui.set_show_explorer(!ui.get_show_explorer()),
                Command::ToggleManager => ui.set_show_manager(!ui.get_show_manager()),
                Command::ToggleResults => ui.set_show_results(!ui.get_show_results()),
                Command::Exit => {let _=ui.hide();},
            }
            update_active(&ui,&state.borrow());
            ui.set_status(format!("OpenCalc — {cmd}").into());
        });
    }
    {
        let state=state.clone();let weak=ui.as_weak();
        ui.on_activate_document(move |id| {
            state.borrow_mut().activate(id);
            if let Some(ui)=weak.upgrade(){update_active(&ui,&state.borrow());}
        });
    }
    {
        let state=state.clone();let weak=ui.as_weak();
        ui.on_close_document(move |id| {
            state.borrow_mut().close(id);
            if let Some(ui)=weak.upgrade(){update_active(&ui,&state.borrow());}
        });
    }
    {
        let state=state.clone();
        ui.on_minimize_document(move |id| {state.borrow_mut().minimize(id);});
    }
    {
        let state=state.clone();
        ui.on_cell_edited(move |r,c,value| {state.borrow_mut().edit_cell(r,c,value);});
    }
    {
        let state=state.clone(); let weak=ui.as_weak();
        ui.on_maximize_document(move |id| {
            state.borrow_mut().toggle_maximize(id);
            if let Some(ui)=weak.upgrade() {update_active(&ui,&state.borrow());}
        });
    }
    {
        let state = state.clone();
        ui.on_resize_document(move |id,w,h| { state.borrow_mut().resize_document(id,w,h); });
    }
    {
        let state = state.clone();
        ui.on_move_document(move |id,x,y| { state.borrow_mut().move_document(id,x,y); });
    }
    ui.run()
}
