#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod app;
mod archive;
mod board;
mod board_chrome;
mod card;
mod desktop;
mod dialog_form;
mod dialogs;
mod input;
mod list;
mod markdown;
mod model;
mod runtime;
mod storage;
mod theme;
mod widgets;

#[cfg(test)]
mod tests;

use eframe::NativeOptions;
use eframe::egui;

use app::KardApp;
use theme::app_icon;

fn main() -> eframe::Result {
    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Kard — Lists & Cards")
            .with_app_id("kard")
            .with_inner_size([1320.0, 840.0])
            .with_min_inner_size([920.0, 640.0])
            .with_icon(app_icon()),
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "Kard",
        options,
        Box::new(|cc| Ok(Box::new(KardApp::new(cc)))),
    )
}
