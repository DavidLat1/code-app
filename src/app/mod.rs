use eframe::egui;
use std::process::Command;
use std::sync::Arc;

use crate::session::{SessionManager, SessionId};
use crate::storage::Storage;
use crate::ui::{SidePanel, MainPanel, StatusBar};

pub struct CodeApp {
    session_manager: Arc<SessionManager>,
    side_panel: SidePanel,
    main_panel: MainPanel,
    status_bar: StatusBar,
    selected_session: Option<SessionId>,
    show_settings: bool,
    show_new_session: bool,
    error_message: Option<String>,
}

impl CodeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Load previous app state (if any)
        let storage = Arc::new(Storage::new().expect("Failed to initialize storage"));
        let session_manager = Arc::new(SessionManager::new(storage.clone()));

        // Load sessions from storage
        if let Err(e) = session_manager.load_sessions() {
            eprintln!("Failed to load sessions: {}", e);
        }

        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(20, 23, 24);
        visuals.window_fill = egui::Color32::from_rgb(27, 31, 32);
        cc.egui_ctx.set_visuals(visuals);

        Self {
            session_manager,
            side_panel: SidePanel::new(),
            main_panel: MainPanel::new(),
            status_bar: StatusBar::new(),
            selected_session: None,
            show_settings: false,
            show_new_session: false,
            error_message: None,
        }
    }
}

impl eframe::App for CodeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Top menu bar
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("Datei", |ui| {
                    if ui.button("Neue Session").clicked() {
                        self.show_new_session = true;
                        ui.close_menu();
                    }
                    if ui.button("Einstellungen").clicked() {
                        self.show_settings = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Beenden").clicked() {
                        std::process::exit(0);
                    }
                });

                ui.menu_button("Ansicht", |ui| {
                    ui.checkbox(&mut self.side_panel.show_sessions, "Sessions");
                    ui.checkbox(&mut self.side_panel.show_tools, "Tools");
                    ui.checkbox(&mut self.side_panel.show_logs, "Logs");
                });

                ui.menu_button("Agent starten", |ui| {
                    ui.add_enabled_ui(self.selected_session.is_some(), |ui| {
                        if ui.button("Claude Code").clicked() {
                            self.launch_selected_agent("claude");
                            ui.close_menu();
                        }
                        if ui.button("Codex").clicked() {
                            self.launch_selected_agent("codex");
                            ui.close_menu();
                        }
                    });
                    if self.selected_session.is_none() {
                        ui.weak("Wähle zuerst eine Session aus.");
                    }
                });

                ui.menu_button("Hilfe", |ui| {
                    if ui.button("Über").clicked() {
                        // TODO: Show about dialog
                        ui.close_menu();
                    }
                });
            });

        if self.side_panel.create_requested {
            self.show_new_session = true;
            self.side_panel.create_requested = false;
        }
        });

        // Status bar at bottom
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            self.status_bar.show(ui, &self.session_manager);
        });

        // Side panel
        egui::SidePanel::left("side_panel")
            .default_width(280.0)
            .width_range(200.0..=400.0)
            .show(ctx, |ui| {
                self.side_panel.show(ui, &self.session_manager, &mut self.selected_session);
            });

        // Main panel
        egui::CentralPanel::default().show(ctx, |ui| {
            self.main_panel.show(ui, &self.session_manager, self.selected_session);
        });

        // Modal dialogs
        if self.show_new_session {
            self.show_new_session_dialog(ctx);
        }

        if self.show_settings {
            self.show_settings_dialog(ctx);
        }

        if let Some(message) = self.error_message.clone() {
            egui::Window::new("Aktion fehlgeschlagen")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(message);
                    if ui.button("Schließen").clicked() {
                        self.error_message = None;
                    }
                });
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // Save sessions on exit
        if let Err(e) = self.session_manager.save_sessions() {
            eprintln!("Failed to save sessions: {}", e);
        }
    }
}

impl CodeApp {
    fn show_new_session_dialog(&mut self, ctx: &egui::Context) {
        let mut open = self.show_new_session;
        egui::Window::new("Neue Session erstellen")
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                self.side_panel.show_new_session_form(ui, &mut self.show_new_session, &self.session_manager, &mut self.selected_session, &mut self.error_message);
            });
        self.show_new_session = open;
    }

    fn show_settings_dialog(&mut self, ctx: &egui::Context) {
        let mut open = self.show_settings;
        egui::Window::new("Einstellungen")
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label("Session-Daten werden lokal auf diesem Gerät gespeichert.");
                ui.separator();
                if ui.button("Schließen").clicked() {
                    self.show_settings = false;
                }
            });
        self.show_settings = open;
    }

    fn launch_selected_agent(&mut self, agent: &str) {
        let Some(id) = self.selected_session else {
            return;
        };
        let Some(mut session) = self.session_manager.get_session(id) else {
            self.error_message = Some("Die ausgewählte Session wurde nicht gefunden.".to_string());
            return;
        };
        if !session.working_directory.is_dir() {
            self.error_message = Some(format!("Projektordner nicht gefunden: {}", session.working_directory.display()));
            return;
        }
        session.update_activity();
        if let Err(error) = self.session_manager.update_session(session.clone()) {
            self.error_message = Some(format!("Aktivität konnte nicht gespeichert werden: {error}"));
            return;
        }
        if let Err(error) = Command::new(agent).current_dir(&session.working_directory).spawn() {
            self.error_message = Some(format!("{agent} konnte nicht gestartet werden. Ist die CLI installiert und im PATH? {error}"));
        }
    }
}

// change 002 - Main app structure with eframe/egui, session management, and UI panels
// change 003 - Apply app theme and connect session creation and error feedback
// change 004 - Launch Claude Code or Codex from the selected project session
