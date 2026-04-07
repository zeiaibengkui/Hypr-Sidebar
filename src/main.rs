mod cli;
mod tabs;

use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Box, Builder, Button, Label, Notebook};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
// use libappindicator::{AppIndicator, AppIndicatorStatus};
use std::rc::Rc;
use std::cell::{Cell, RefCell};



pub struct AppState {
    last_command: RefCell<String>,
}

impl AppState {
    fn new() -> Self {
        Self {
            last_command: RefCell::new("Ready".to_string()),
        }
    }

    fn set_command(&self, cmd: &str) {
        *self.last_command.borrow_mut() = cmd.to_string();
    }

}

pub type SharedState = Rc<AppState>;

fn main() {
    let application = Application::builder()
        .application_id("com.example.ToolsPanel")
        .build();

    application.connect_activate(|app| {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("Tools")
            .default_width(350)
            .default_height(500)
            .build();

        window.init_layer_shell();
        window.set_layer(Layer::Top);
        window.set_anchor(Edge::Left, true);
        window.set_anchor(Edge::Top, true);
        window.set_anchor(Edge::Bottom, true);
        window.set_exclusive_zone(0);
        window.set_keyboard_mode(KeyboardMode::OnDemand);

        let ui_file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/panel.ui");
        let builder = Builder::from_file(&ui_file);
        
        let main_box: Box = builder.object("main_box").unwrap();
        let notebook: Notebook = builder.object("notebook").unwrap();
        let exit_button: Button = builder.object("exit_button").unwrap();
        
        // Shared state for tracking last command
        let state = Rc::new(AppState::new());
        
        // Build tabs with state
        notebook.append_page(
            &tabs::media::build(state.clone()),
            Some(&Label::new(Some("Media"))),
        );
        notebook.append_page(
            &tabs::dict::build(state.clone()),
            Some(&Label::new(Some("Dict"))),
        );
        notebook.append_page(
            &tabs::find::build(state.clone()),
            Some(&Label::new(Some("Find"))),
        );
        notebook.append_page(
            &tabs::clipboard::build(state.clone()),
            Some(&Label::new(Some("Clip"))),
        );
        notebook.append_page(
            &tabs::kitty::build(state.clone()),
            Some(&Label::new(Some("Kitty"))),
        );
        
        // Create system tray indicator (disabled due to initialization issues)
        
        // Track if window is hidden
        let is_hidden = Rc::new(Cell::new(false));
        
        // Hide on close instead of quitting
        let window_for_hide = window.clone();
        let is_hidden_clone = is_hidden.clone();
        window.connect_close_request(move |_| {
            window_for_hide.hide();
            is_hidden_clone.set(true);
            gtk4::glib::Propagation::Stop
        });
        
        // Exit button - hide to tray
        let window_clone = window.clone();
        let is_hidden_btn = is_hidden.clone();
        exit_button.connect_clicked(move |_| {
            window_clone.hide();
            is_hidden_btn.set(true);
        });

        window.set_child(Some(&main_box));
        window.present();
    });

    application.run();
}
