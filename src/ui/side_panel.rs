use egui::{self, Ui, RichText, Color32, ScrollArea};
use crate::session::{SessionManager, SessionId};

pub struct SidePanel {
    pub show_sessions: bool,
    pub show_tools: bool,
    pub show_logs: bool,
    search_query: String,
    new_session_name: String,
    new_session_dir: String,
    new_session_desc: String,
    pub create_requested: bool,
}

impl SidePanel {
    pub fn new() -> Self {
        Self {
            show_sessions: true,
            show_tools: true,
            show_logs: false,
            search_query: String::new(),
            new_session_name: String::new(),
            new_session_dir: String::from("."),
            new_session_desc: String::new(),
            create_requested: false,
        }
    }

    pub fn show(&mut self, ui: &mut Ui, session_manager: &SessionManager, selected_session: &mut Option<SessionId>) {
        egui::CollapsingHeader::new("🔍 Suche")
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Suchen:");
                    ui.text_edit_singleline(&mut self.search_query);
                });
            });

        ui.separator();

        if self.show_sessions {
            self.show_sessions_list(ui, session_manager, selected_session);
        }

        ui.separator();

        if self.show_tools {
            self.show_tools_section(ui);
        }

        ui.separator();

        if self.show_logs {
            self.show_logs_section(ui);
        }
    }

    fn show_sessions_list(&mut self, ui: &mut Ui, session_manager: &SessionManager, selected_session: &mut Option<SessionId>) {
        egui::CollapsingHeader::new("📁 Sessions")
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("➕ Neu").clicked() {
                        self.create_requested = true;
                    }
                });

                ui.separator();

                let sessions = if self.search_query.is_empty() {
                    session_manager.get_all_sessions()
                } else {
                    session_manager.search_sessions(&self.search_query)
                };

                ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
                    for session in &sessions {
                        let is_selected = *selected_session == Some(session.id);
                        let response = ui.selectable_label(is_selected, format!("📝 {}", session.name));
                        if response.clicked() {
                            *selected_session = Some(session.id);
                        }
                        if response.hovered() {
                            response.on_hover_text(format!(
                                "ID: {}\nDir: {}\nErstellt: {}",
                                session.id,
                                session.working_directory.display(),
                                session.created_at.format("%Y-%m-%d %H:%M")
                            ));
                        }
                    }

                    if sessions.is_empty() {
                        ui.centered_and_justified(|ui| {
                            ui.label(RichText::new("Keine Sessions gefunden").color(Color32::GRAY));
                        });
                    }
                });
            });
    }

    fn show_tools_section(&mut self, ui: &mut Ui) {
        egui::CollapsingHeader::new("🔧 Tools")
            .default_open(true)
            .show(ui, |ui| {
                ui.label("Tool-Integrationen:");
                ui.separator();

                let tools = [
                    ("Claude Code", "claude"),
                    ("Git", "git"),
                    ("GitHub CLI", "gh"),
                    ("Docker", "docker"),
                    ("VS Code", "code"),
                    ("Terminal", "terminal"),
                ];

                for (name, _cmd) in tools {
                    ui.horizontal(|ui| {
                        ui.label(name);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Verbinden").clicked() {
                                // TODO: Connect to tool
                            }
                        });
                    });
                }
            });
    }

    fn show_logs_section(&mut self, ui: &mut Ui) {
        egui::CollapsingHeader::new("📋 Logs")
            .default_open(false)
            .show(ui, |ui| {
                ui.label("System-Logs kommen hier hin...");
            });
    }

    pub fn show_new_session_form(&mut self, ui: &mut Ui, show_dialog: &mut bool, session_manager: &SessionManager, selected_session: &mut Option<SessionId>, error_message: &mut Option<String>) {
        ui.heading("Neue Coding Session");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Name:");
            ui.text_edit_singleline(&mut self.new_session_name);
        });

        ui.horizontal(|ui| {
            ui.label("Verzeichnis:");
            ui.text_edit_singleline(&mut self.new_session_dir);
            if ui.button("📁").clicked() {
                // TODO: File picker
            }
        });

        ui.horizontal(|ui| {
            ui.label("Beschreibung:");
            ui.text_edit_multiline(&mut self.new_session_desc);
        });

        ui.separator();

        ui.horizontal(|ui| {
            if ui.button("Erstellen").clicked() {
                if !self.new_session_name.is_empty() {
                    let dir = std::path::PathBuf::from(&self.new_session_dir);
                    match session_manager.create_session(self.new_session_name.clone(), dir) {
                        Ok(mut session) => {
                            session.description = self.new_session_desc.clone();
                            if let Err(error) = session_manager.update_session(session.clone()) {
                                *error_message = Some(format!("Session konnte nicht gespeichert werden: {error}"));
                                return;
                            }
                            println!("Created session: {} ({})", session.name, session.id);
                            *selected_session = Some(session.id);
                            self.new_session_name.clear();
                            self.new_session_desc.clear();
                            *show_dialog = false;
                        }
                        Err(e) => {
                            *error_message = Some(format!("Session konnte nicht erstellt werden: {e}"));
                        }
                    }
                }
            }

            if ui.button("Abbrechen").clicked() {
                *show_dialog = false;
            }
        });
    }
}

impl Default for SidePanel {
    fn default() -> Self {
        Self::new()
    }
}

// change 007 - Side panel with session list, tools, and new session form
// change 008 - Wire new-session action and persist descriptions with visible errors
