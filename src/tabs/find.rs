use crate::SharedState;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Box, Builder, Button, CheckButton, Entry, Label};
use std::process::Command as StdCommand;
use std::rc::Rc;

fn find_with_rg(pattern: &str, use_regex: bool, case_sensitive: bool) -> Result<String, String> {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());

    let mut cmd = StdCommand::new("rg");
    cmd.arg("--max-count").arg("5").arg("--heading");

    if !use_regex {
        cmd.arg("--fixed-strings");
    }
    if !case_sensitive {
        cmd.arg("--ignore-case");
    }

    cmd.arg(pattern).arg(&home);

    let output = cmd
        .output()
        .map_err(|e| format!("Failed to run rg: {}", e))?;

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if stdout.is_empty() {
            Ok(format!("No results for '{}'", pattern))
        } else {
            Ok(stdout.to_string())
        }
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("rg error: {}", stderr))
    }
}

fn find_with_fd(pattern: &str, _use_regex: bool, case_sensitive: bool) -> Result<String, String> {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());

    let mut cmd = StdCommand::new("fd");

    if !case_sensitive {
        cmd.arg("--ignore-case");
    }
    // fd always uses regex patterns, no --fixed-strings equivalent

    cmd.arg(pattern).arg(&home);

    let output = cmd
        .output()
        .map_err(|e| format!("Failed to run fd: {}", e))?;

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if stdout.is_empty() {
            Ok(format!("No results for '{}'", pattern))
        } else {
            Ok(stdout.to_string())
        }
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("fd error: {}", stderr))
    }
}

pub fn build(state: SharedState) -> Box {
    let builder =
        Builder::from_file(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/find_tab.ui"));
    let tab: Box = builder.object("find_tab").expect("Failed to load find tab");

    let entry: Entry = builder.object("find_entry").unwrap();
    let result_label: Label = builder.object("find_result").unwrap();
    let find_btn: Button = builder.object("find_button").unwrap();
    let regex_check: CheckButton = builder.object("regex_check").unwrap();
    let case_check: CheckButton = builder.object("case_check").unwrap();
    let rg_radio: CheckButton = builder.object("rg_radio").unwrap();
    let fd_radio: CheckButton = builder.object("fd_radio").unwrap();

    let result_for_btn = result_label.clone();
    let entry_for_btn = entry.clone();
    let regex_for_btn = regex_check.clone();
    let case_for_btn = case_check.clone();
    let rg_for_btn = rg_radio.clone();

    // Sync command when tool changes
    let update_cmd_preview = {
        let state = state.clone();
        let entry = entry.clone();
        let regex = regex_check.clone();
        let case = case_check.clone();
        let rg = rg_radio.clone();
        move || {
            let pattern = entry.text().to_string();
            if pattern.is_empty() {
                state.set_command("Enter a pattern to search...");
                return;
            }
            let use_rg = rg.is_active();
            let use_regex = regex.is_active();
            let case_sensitive = case.is_active();

            if use_rg {
                let mut parts = vec!["rg", "--max-count", "5", "--heading"];
                if !use_regex {
                    parts.push("--fixed-strings");
                }
                if !case_sensitive {
                    parts.push("--ignore-case");
                }
                parts.push(&pattern);
                parts.push("~");
                state.set_command(&parts.join(" "));
            } else {
                let mut parts = vec!["fd"];
                if !case_sensitive {
                    parts.push("--ignore-case");
                }
                parts.push(&pattern);
                parts.push("~");
                state.set_command(&parts.join(" "));
            }
        }
    };

    let update_cmd_preview = Rc::new(update_cmd_preview);

    // Connect to all option changes for live preview
    let update = update_cmd_preview.clone();
    rg_radio.connect_toggled(move |_| update());

    let update = update_cmd_preview.clone();
    fd_radio.connect_toggled(move |_| update());

    let update = update_cmd_preview.clone();
    regex_check.connect_toggled(move |_| update());

    let update = update_cmd_preview.clone();
    case_check.connect_toggled(move |_| update());

    let update = update_cmd_preview.clone();
    entry.connect_changed(move |_| update());

    find_btn.connect_clicked(move |_| {
        let pattern = entry_for_btn.text().to_string();
        if pattern.is_empty() {
            return;
        }
        let use_rg = rg_for_btn.is_active();
        let use_regex = regex_for_btn.is_active();
        let case_sensitive = case_for_btn.is_active();

        let result = if use_rg {
            find_with_rg(&pattern, use_regex, case_sensitive)
        } else {
            find_with_fd(&pattern, use_regex, case_sensitive)
        };

        match result {
            Ok(output) => result_for_btn.set_text(&output),
            Err(e) => result_for_btn.set_text(&e),
        }
    });

    // Initial command preview
    update_cmd_preview();

    tab
}
