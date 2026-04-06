use crate::SharedState;
use gtk4::prelude::*;
use gtk4::{Box, Builder, Button, Frame, Label, gio};
use vte4::Terminal;
use vte4::prelude::*;

pub fn build(state: SharedState) -> Box {
    let builder = Builder::from_file(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/kitty_tab.ui"),
    );

    let tab: Box = builder
        .object("kitty_tab")
        .expect("Failed to load kitty tab");
    let container: Frame = builder.object("kitty_container").unwrap();

    // Create the VTE terminal
    let terminal = Terminal::builder().vexpand(true).hexpand(true).build();

    // Set font
    terminal.set_font(Some(&gtk4::pango::FontDescription::from_string(
        "Monospace 10",
    )));
    terminal.set_scrollback_lines(10000);

    // Add terminal to container
    container.set_child(Some(&terminal));

    // Get user's shell and spawn it
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
    let argv = [shell.as_str()];
    let _ = terminal.spawn_async(
        vte4::PtyFlags::empty(),
        None,                                // working_dir
        &argv[..],                           // argv as &[&str]
        &[],                                 // envv
        gtk4::glib::SpawnFlags::SEARCH_PATH,
        || {},                               // child_setup
        i32::MAX,                            // timeout
        Option::<&gio::Cancellable>::None,
        |result| {
            if let Err(e) = result {
                eprintln!("Failed to spawn shell: {}", e);
            }
        },
    );

    state.set_command(&format!("{} (embedded via VTE)", shell));
    tab
}
