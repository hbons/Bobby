//   Bobby, browse SQLite files
//   Copyright (C) 2025  Hylke Bons (hello@planetpeanut.studio)
//
//   This program is free software: you can redistribute it and/or modify it
//   under the terms of the GNU General Public License v3 or any later version.


use std::error::Error;
use std::ops::ControlFlow::{Break, Continue};

use gio::{ApplicationFlags, Cancellable};
use gio::glib::{ExitCode, OptionArg, OptionFlags};
use gtk4::prelude::*;
use libadwaita::Application;

use crate::app::App;
use crate::gtk::actions::prelude::*;
use crate::gtk::windows::prelude::*;
use crate::gtk::windows::window::window_toggle_row_numbers;
use crate::gtk::windows::window::window_toggle_row_order;
use crate::gtk::windows::window::window_toggle_monospace_font;
use crate::gui::Gui;


impl Gui for App {
    fn gui_run(&self) -> Result<(), Box<dyn Error>> {
        let app = Application::builder()
            .application_id(&self.id)
            .flags(ApplicationFlags::HANDLES_OPEN)
            .build();

        app.add_main_option(
            "new-window",
            0u8.into(),
            OptionFlags::NONE,
            OptionArg::None,
            "Open a new window",
            None,
        );

        app.connect_handle_local_options(|app, options| {
            match options {
                options if options.contains("new-window") => {
                    if let Err(e) = app.register(Cancellable::NONE) {
                        eprintln!("Failed to register application: {e}");
                        return Break(ExitCode::FAILURE);
                    }

                    if app.is_remote() {
                        app.activate_action("new-window", None);
                        Break(ExitCode::SUCCESS)
                    } else {
                        Continue(())
                    }
                }
                _ => Continue(()),
            }
        });

        app.connect_open(move |app, files, _| {
            for file in files {
                if let Some(path) = file.path() &&
                   let Some(window) = app.windows().iter()
                       .find(|w| w.widget_name().to_string() == path.to_string_lossy())
                {
                    window.present();
                } else {
                    _ = window_handle_open(app, file, None);
                }
            }
        });

        app.connect_activate(|app| {
            if let Some(window) = app.active_window() {
                window.present();
            } else if let Ok(window) = window_new(app, None, None) {
                window.present();
            }
        });


        let settings = gio::Settings::new("studio.planetpeanut.Bobby"); // TODO

        let app_handle = app.clone();
        let _ = settings.connect_changed(Some("row-numbers"), move |_settings, _key| {
            if let Some(window) = app_handle.active_window() {
                _ = window_toggle_row_numbers(&window);
            }
        });

        let app_handle = app.clone();
        let _ = settings.connect_changed(Some("row-order"), move |_settings, _key| {
            if let Some(window) = app_handle.active_window() {
                _ = window_toggle_row_order(&window);
            }
        });

        let app_handle = app.clone();
        let _ = settings.connect_changed(Some("monospace-font"), move |_settings, _key| {
            if let Some(window) = app_handle.active_window() {
                _ = window_toggle_monospace_font(&window);
            }
        });


        app.add_action(&about_action(&app));
        app.add_action(&new_window_action(&app));
        app.add_action(&open_action(&app));
        app.add_action(&preferences_action(&app));
        app.add_action(&quit_action(&app));
        app.add_action(&shortcuts_action(&app));

        app.run();

        Ok(())
    }
}
