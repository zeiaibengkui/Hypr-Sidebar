use gtk4::prelude::*;
use gtk4::{Box, Builder, Button, Label, Scale, ToggleButton};
use gtk4::glib;
use crate::cli::Playerctl;
use crate::SharedState;
use std::process::Command as StdCommand;

fn update_track_info(label: &Label) {
    let info = match (Playerctl::metadata("title"), Playerctl::metadata("artist")) {
        (Ok(title), Ok(artist)) if !title.is_empty() => {
            format!("{} - {}", title, artist)
        }
        (Ok(title), _) if !title.is_empty() => title,
        _ => "No player".to_string(),
    };
    label.set_text(&info);
}

pub fn build(state: SharedState) -> Box {
    let builder = Builder::from_file(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/media_tab.ui"));
    let tab: Box = builder.object("media_tab").expect("Failed to load media tab");
    
    let volume_slider: Scale = builder.object("volume_slider").unwrap();
    let mute_button: ToggleButton = builder.object("mute_button").unwrap();
    let track_info_label: Label = builder.object("track_info_label").unwrap();
    let prev_button: Button = builder.object("prev_button").unwrap();
    let play_pause_button: Button = builder.object("play_pause_button").unwrap();
    let next_button: Button = builder.object("next_button").unwrap();
    
    // Initialize volume
    if let Ok(output) = StdCommand::new("pamixer").args(["--get-volume"]).output() {
        if let Ok(volume) = String::from_utf8_lossy(&output.stdout).trim().parse::<i32>() {
            volume_slider.set_value(volume as f64);
        }
    }
    
    // Initialize mute
    if let Ok(output) = StdCommand::new("pamixer").args(["--get-mute"]).output() {
        let muted = String::from_utf8_lossy(&output.stdout).trim() == "true";
        mute_button.set_active(muted);
    }
    
    // Volume slider
    let state_for_vol = state.clone();
    volume_slider.connect_value_changed(move |s| {
        let vol = s.value() as i32;
        let _ = StdCommand::new("pamixer")
            .args(["--set-volume", &vol.to_string()])
            .spawn();
        state_for_vol.set_command(&format!("pamixer --set-volume {}", vol));
    });
    
    // Mute button
    let state_for_mute = state.clone();
    mute_button.connect_toggled(move |btn| {
        let flag = if btn.is_active() { "--mute" } else { "--unmute" };
        let _ = StdCommand::new("pamixer").arg(flag).spawn();
        state_for_mute.set_command(&format!("pamixer {}", flag));
    });
    
    update_track_info(&track_info_label);
    
    let label_clone = track_info_label.clone();
    prev_button.connect_clicked(move |_| {
        let _ = Playerctl::previous();
        update_track_info(&label_clone);
    });
    
    let label_clone = track_info_label.clone();
    play_pause_button.connect_clicked(move |_| {
        let _ = Playerctl::play_pause();
        let label = label_clone.clone();
        glib::timeout_add_seconds_local(1, move || {
            update_track_info(&label);
            glib::ControlFlow::Break
        });
    });
    
    let label_clone = track_info_label.clone();
    next_button.connect_clicked(move |_| {
        let _ = Playerctl::next();
        update_track_info(&label_clone);
    });
    
    tab
}
