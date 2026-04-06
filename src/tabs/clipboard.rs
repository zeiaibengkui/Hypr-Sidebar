use gtk4::prelude::*;
use gtk4::{Box, Builder, Button, Label, ListBox};
use crate::SharedState;
use std::process::Command as StdCommand;

fn get_clipboard_history() -> Result<Vec<String>, String> {
    let output = StdCommand::new("cliphist")
        .args(["list"])
        .output()
        .map_err(|e| format!("Failed to run cliphist: {}", e))?;
    
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout.lines().map(|s| s.to_string()).take(50).collect())
    } else {
        Err("Failed to get clipboard history".to_string())
    }
}

fn clear_clipboard() -> Result<(), String> {
    let output = StdCommand::new("cliphist")
        .args(["clear"])
        .output()
        .map_err(|e| format!("Failed to run cliphist: {}", e))?;
    
    if output.status.success() {
        Ok(())
    } else {
        Err("Failed to clear clipboard".to_string())
    }
}

fn populate_list(list: &ListBox) {
    while let Some(child) = list.last_child() {
        list.remove(&child);
    }
    
    match get_clipboard_history() {
        Ok(items) => {
            for item in items {
                let label = Label::new(Some(&item));
                label.set_wrap(true);
                label.set_xalign(0.0);
                label.set_margin_top(4);
                label.set_margin_bottom(4);
                label.set_margin_start(8);
                label.set_margin_end(8);
                list.append(&label);
            }
        }
        Err(e) => {
            let label = Label::new(Some(&e));
            label.set_xalign(0.0);
            list.append(&label);
        }
    }
}

pub fn build(state: SharedState) -> Box {
    let builder = Builder::from_file(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/clipboard_tab.ui"));
    let tab: Box = builder.object("clipboard_tab").expect("Failed to load clipboard tab");
    
    let list: ListBox = builder.object("clipboard_list").unwrap();
    let preview: Label = builder.object("clipboard_preview").unwrap();
    let refresh_btn: Button = builder.object("clipboard_refresh").unwrap();
    let clear_btn: Button = builder.object("clipboard_clear").unwrap();
    
    populate_list(&list);
    
    let list_for_refresh = list.clone();
    refresh_btn.connect_clicked(move |_| {
        populate_list(&list_for_refresh);
    });
    
    let list_for_clear = list.clone();
    clear_btn.connect_clicked(move |_| {
        state.set_command("cliphist clear");
        let _ = clear_clipboard();
        populate_list(&list_for_clear);
    });
    
    let preview_for_select = preview.clone();
    list.connect_selected_rows_changed(move |list| {
        if let Some(selected) = list.selected_row() {
            if let Some(label) = selected.child().and_then(|c| c.downcast::<Label>().ok()) {
                let text = label.text();
                let preview_text = if text.len() > 100 {
                    format!("{}...", &text[..100])
                } else {
                    text.to_string()
                };
                preview_for_select.set_text(&preview_text);
            }
        }
    });
    
    tab
}
