//! Click-Click - A Simple but Advanced Code Editor
//! Built with Rust and Iced for elegance, efficiency, and power

mod editor;
mod file_tree;
mod syntax_highlight;
mod app;

use iced::application;
use iced::Settings;

fn main() -> iced::Result {
    application("Click-Click", app::ClickClick::update, app::ClickClick::view)
        .settings(Settings {
            antialiasing: true,
            ..Default::default()
        })
        .theme(app::ClickClick::theme)
        .scale_factor(app::ClickClick::scale_factor)
        .run_with(|| (app::ClickClick::new(), iced::Task::none()))
}
