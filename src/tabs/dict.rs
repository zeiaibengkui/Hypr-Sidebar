use gtk4::prelude::*;
use gtk4::{Box, Builder, Button, Entry, Label};
use crate::SharedState;
use std::process::Command as StdCommand;

fn dict_lookup(word: &str) -> Result<String, String> {
    let output = StdCommand::new("sdcv")
        .args(["-n", word])
        .output()
        .map_err(|e| format!("Failed to run sdcv: {}", e))?;
    
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Ok(format!("No results for '{}'", word))
    }
}

pub fn build(state: SharedState) -> Box {
    let builder = Builder::from_file(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/dict_tab.ui"));
    let tab: Box = builder.object("dict_tab").expect("Failed to load dict tab");
    
    let entry: Entry = builder.object("dict_entry").unwrap();
    let result_label: Label = builder.object("dict_result").unwrap();
    let lookup_btn: Button = builder.object("dict_lookup_button").unwrap();
    
    let state_for_btn = state.clone();
    let result_for_btn = result_label.clone();
    let entry_for_btn = entry.clone();
    lookup_btn.connect_clicked(move |_| {
        let word = entry_for_btn.text().to_string();
        if !word.is_empty() {
            state_for_btn.set_command(&format!("sdcv -n {}", word));
            match dict_lookup(&word) {
                Ok(result) => result_for_btn.set_text(&result),
                Err(e) => result_for_btn.set_text(&e),
            }
        }
    });
    
    let state_for_entry = state.clone();
    let result_for_entry = result_label.clone();
    entry.connect_activate(move |e| {
        let word = e.text().to_string();
        if !word.is_empty() {
            state_for_entry.set_command(&format!("sdcv -n {}", word));
            match dict_lookup(&word) {
                Ok(result) => result_for_entry.set_text(&result),
                Err(e) => result_for_entry.set_text(&e),
            }
        }
    });
    
    tab
}
