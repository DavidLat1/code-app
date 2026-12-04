use egui::{Color32, Ui};

use crate::session::SessionManager;

pub struct StatusBar;

impl StatusBar {
    pub fn new() -> Self {
        Self
    }

    pub fn show(&self, ui: &mut Ui, sessions: &SessionManager) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("●").color(Color32::from_rgb(112, 190, 145)));
            ui.label(format!("{} Sessions", sessions.get_all_sessions().len()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.weak("Code App  ·  lokale Session-Verwaltung");
            });
        });
    }
}

// change 001 - Add session count and local status footer
