use crate::ProcessMemory;
use crate::gui::{AppState, ConnectionMode};
use crate::logic::watchlist::{self, WatchEntry, display_address, mode_label};
use adw::prelude::*;
use gtk::glib;
use gtk4 as gtk;
use libadwaita as adw;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

const REFRESH_INTERVAL: Duration = Duration::from_millis(500);

struct WatchItem {
    entry: WatchEntry,
    row: adw::ActionRow,
}

type Items = Rc<RefCell<Vec<WatchItem>>>;

fn current_pmem(state: &Rc<RefCell<AppState>>) -> Option<ProcessMemory> {
    let state_ref = state.borrow();
    let es = state_ref.engine_state.lock().unwrap();
    es.pmem.clone()
}

fn value_text(entry: &WatchEntry, pm: Option<&ProcessMemory>) -> String {
    let Some(pm) = pm else {
        return "Not connected".to_string();
    };
    match entry.resolve(pm) {
        Ok((_, value)) => format!("0x{value:08X} ({value})"),
        Err(e) => e.to_string(),
    }
}

fn save_items(items: &Items) {
    let entries: Vec<WatchEntry> = items.borrow().iter().map(|i| i.entry.clone()).collect();
    watchlist::save_watchlist(&entries);
}

pub fn create_watch_list_group(state: &Rc<RefCell<AppState>>) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
    .title("Watch List")
    .description("Click an entry to see its pointer chain")
    .build();

    let add_btn = gtk::Button::builder()
    .icon_name("list-add-symbolic")
    .tooltip_text("Add Entry")
    .valign(gtk::Align::Center)
    .css_classes(vec!["flat".to_string()])
    .build();
    group.set_header_suffix(Some(&add_btn));

    let list = gtk::ListBox::builder()
    .selection_mode(gtk::SelectionMode::None)
    .css_classes(vec!["boxed-list".to_string()])
    .build();
    let placeholder = gtk::Label::builder()
    .label("No entries yet")
    .margin_top(18)
    .margin_bottom(18)
    .css_classes(vec!["dim-label".to_string()])
    .build();
    list.set_placeholder(Some(&placeholder));
    group.add(&list);

    let items: Items = Rc::new(RefCell::new(Vec::new()));
    for entry in watchlist::load_watchlist() {
        append_item(&list, &items, entry);
    }

    let items_activate = items.clone();
    let state_activate = state.clone();
    list.connect_row_activated(move |list, row| {
        let entry = items_activate
        .borrow()
        .iter()
        .find(|i| i.row.upcast_ref::<gtk::ListBoxRow>() == row)
        .map(|i| i.entry.clone());
        if let Some(entry) = entry {
            let root = list.root().and_downcast::<gtk::Window>();
            show_watch_properties(root.as_ref(), &entry, &state_activate);
        }
    });

    let state_add = state.clone();
    let items_add = items.clone();
    let list_add = list.clone();
    add_btn.connect_clicked(move |btn| {
        show_add_dialog(btn, &state_add, &list_add, &items_add);
    });

    let state_timer = state.clone();
    let list_weak = list.downgrade();
    glib::timeout_add_local(REFRESH_INTERVAL, move || {
        let Some(list) = list_weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        if list.is_mapped() && !items.borrow().is_empty() {
            let pm = current_pmem(&state_timer);
            for item in items.borrow().iter() {
                item.row.set_subtitle(&value_text(&item.entry, pm.as_ref()));
            }
        }
        glib::ControlFlow::Continue
    });

    group
}

fn append_item(list: &gtk::ListBox, items: &Items, entry: WatchEntry) {
    let row = adw::ActionRow::builder()
    .title(&entry.name)
    .subtitle("-")
    .use_markup(false)
    .activatable(true)
    .build();

    let delete_btn = gtk::Button::builder()
    .icon_name("user-trash-symbolic")
    .tooltip_text("Delete Entry")
    .valign(gtk::Align::Center)
    .css_classes(vec!["flat".to_string()])
    .build();
    row.add_suffix(&delete_btn);

    let items_delete = items.clone();
    let list_weak = list.downgrade();
    let row_weak = row.downgrade();
    delete_btn.connect_clicked(move |_| {
        let Some(row) = row_weak.upgrade() else {
            return;
        };
        items_delete.borrow_mut().retain(|i| i.row != row);
        if let Some(list) = list_weak.upgrade() {
            list.remove(&row);
        }
        save_items(&items_delete);
    });

    list.append(&row);
    items.borrow_mut().push(WatchItem { entry, row });
}

fn show_add_dialog(
    parent: &impl IsA<gtk::Widget>,
    state: &Rc<RefCell<AppState>>,
    list: &gtk::ListBox,
    items: &Items,
) {
    let mode = state.borrow().connection_mode;

    let dialog = adw::AlertDialog::new(Some("Add Watch Entry"), None);
    dialog.add_responses(&[("cancel", "Cancel"), ("add", "Add")]);
    dialog.set_response_appearance("add", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("add"));
    dialog.set_close_response("cancel");
    dialog.set_response_enabled("add", false);

    let fields = gtk::ListBox::builder()
    .selection_mode(gtk::SelectionMode::None)
    .css_classes(vec!["boxed-list".to_string()])
    .build();
    let name_row = adw::EntryRow::builder().title("Name").build();
    let chain_row = adw::EntryRow::builder()
    .title("Pointer Chain, e.g. [0x101E6770] + 0x15C")
    .activates_default(true)
    .build();
    let type_row = adw::ComboRow::builder()
    .title("Address Type")
    .model(&gtk::StringList::new(&["Wii U", "Cemu"]))
    .selected(if mode == ConnectionMode::WiiU { 0 } else { 1 })
    .build();
    fields.append(&name_row);
    fields.append(&chain_row);
    fields.append(&type_row);
    dialog.set_extra_child(Some(&fields));

    let dialog_weak = dialog.downgrade();
    chain_row.connect_changed(move |row| {
        let text = row.text();
        let valid = watchlist::parse_chain(&text).is_ok();
        if valid || text.trim().is_empty() {
            row.remove_css_class("error");
        } else {
            row.add_css_class("error");
        }
        if let Some(dialog) = dialog_weak.upgrade() {
            dialog.set_response_enabled("add", valid);
        }
    });

    let list = list.clone();
    let items = items.clone();
    dialog.connect_response(None, move |_, response| {
        if response != "add" {
            return;
        }
        let mode = if type_row.selected() == 0 {
            ConnectionMode::WiiU
        } else {
            ConnectionMode::Cemu
        };
        let chain_text = chain_row.text();
        let name_text = name_row.text();
        let name = if name_text.trim().is_empty() {
            chain_text.trim()
        } else {
            name_text.trim()
        };
        if let Ok(entry) = WatchEntry::new(name, &chain_text, mode) {
            append_item(&list, &items, entry);
            save_items(&items);
        }
    });

    dialog.present(Some(parent));
}

pub fn show_watch_properties(
    parent: Option<&gtk::Window>,
    entry: &WatchEntry,
    state: &Rc<RefCell<AppState>>,
) {
    let window = adw::Window::builder()
    .modal(true)
    .title(&entry.name)
    .default_width(450)
    .default_height(520)
    .build();

    if let Some(parent_win) = parent {
        window.set_transient_for(Some(parent_win));
    }

    let header = adw::HeaderBar::new();
    let page = adw::PreferencesPage::new();

    let make_row = |group: &adw::PreferencesGroup, title: &str| {
        let row = adw::ActionRow::builder()
        .title(title)
        .subtitle("-")
        .use_markup(false)
        .subtitle_selectable(true)
        .build();
        group.add(&row);
        row
    };

    let general_group = adw::PreferencesGroup::builder().title("General").build();
    let name_row = make_row(&general_group, "Name");
    name_row.set_subtitle(&entry.name);
    page.add(&general_group);

    let chain_group = adw::PreferencesGroup::builder().title("Pointer Chain").build();
    let chain_row = make_row(&chain_group, "Pointer Chain");
    let type_row = make_row(&chain_group, "Address Type");
    page.add(&chain_group);

    let value_group = adw::PreferencesGroup::builder().title("Value").build();
    let addr_row = make_row(&value_group, "Resolved Address");
    let hex_row = make_row(&value_group, "Value (Hex)");
    let dec_row = make_row(&value_group, "Value (Dec)");
    let float_row = make_row(&value_group, "Value (Float)");
    page.add(&value_group);

    let entry = entry.clone();
    let state = state.clone();
    let refresh = move || {
        let mode = state.borrow().connection_mode;
        chain_row.set_subtitle(&entry.chain_text(mode));
        type_row.set_subtitle(mode_label(mode));

        let result = match current_pmem(&state) {
            Some(pm) => entry.resolve(&pm).map_err(|e| e.to_string()),
            None => Err("Not connected".to_string()),
        };
        match result {
            Ok((addr, value)) => {
                addr_row.set_subtitle(&format!("0x{:08X}", display_address(addr, mode)));
                hex_row.set_subtitle(&format!("0x{value:08X}"));
                dec_row.set_subtitle(&format!("{value} (signed: {})", value as i32));
                float_row.set_subtitle(&format!("{}", f32::from_bits(value)));
            }
            Err(e) => {
                addr_row.set_subtitle(&e);
                hex_row.set_subtitle("-");
                dec_row.set_subtitle("-");
                float_row.set_subtitle("-");
            }
        }
    };
    refresh();

    let window_weak = window.downgrade();
    glib::timeout_add_local(REFRESH_INTERVAL, move || {
        if window_weak.upgrade().is_none() {
            return glib::ControlFlow::Break;
        }
        refresh();
        glib::ControlFlow::Continue
    });

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&header);
    toolbar_view.set_content(Some(&page));

    window.set_content(Some(&toolbar_view));
    window.present();
}
