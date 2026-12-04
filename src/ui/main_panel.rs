use egui::{self, Align, Color32, Layout, RichText, ScrollArea, Stroke, Ui, Vec2};

use crate::session::{Session, SessionId, SessionManager};

const BACKGROUND: Color32 = Color32::from_rgb(15, 18, 24);
const SURFACE: Color32 = Color32::from_rgb(23, 28, 36);
const SURFACE_HOVER: Color32 = Color32::from_rgb(31, 38, 48);
const BORDER: Color32 = Color32::from_rgb(45, 54, 66);
const MUTED: Color32 = Color32::from_rgb(144, 157, 174);
const ACCENT: Color32 = Color32::from_rgb(113, 226, 190);

pub struct MainPanel {
    search_query: String,
}

impl MainPanel {
    pub fn new() -> Self {
        Self {
            search_query: String::new(),
        }
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        session_manager: &SessionManager,
        selected_session: Option<SessionId>,
    ) {
        let previous_fill = ui.visuals().panel_fill;
        ui.visuals_mut().panel_fill = BACKGROUND;

        let mut sessions = session_manager.get_all_sessions();
        sessions.sort_by(|left, right| {
            right
                .last_active
                .cmp(&left.last_active)
                .then_with(|| right.updated_at.cmp(&left.updated_at))
        });
        let total_sessions = sessions.len();
        let active_count = sessions.iter().filter(|session| session.last_active.is_some()).count();
        let commands = sessions.iter().map(|session| session.metadata.total_commands).sum::<u64>();
        let filtered: Vec<Session> = if self.search_query.trim().is_empty() {
            sessions
        } else {
            let query = self.search_query.trim().to_lowercase();
            sessions
                .into_iter()
                .filter(|session| {
                    session.name.to_lowercase().contains(&query)
                        || session.description.to_lowercase().contains(&query)
                        || session.working_directory.display().to_string().to_lowercase().contains(&query)
                        || session.tags.iter().any(|tag| tag.to_lowercase().contains(&query))
                })
                .collect()
        };

        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(28.0);
            ui.horizontal(|ui| {
                ui.add_space(32.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("WORKSPACE / OVERVIEW").size(11.0).strong().color(ACCENT));
                    ui.add_space(7.0);
                    ui.label(RichText::new("Deine Sessions.").size(32.0).strong().color(Color32::from_rgb(235, 241, 247)));
                    ui.label(RichText::new("Alle Coding-Projekte an einem Ort.").size(14.0).color(MUTED));
                });
            });

            ui.add_space(24.0);
            ui.horizontal(|ui| {
                ui.add_space(32.0);
                stat_card(ui, "SESSIONS", &total_sessions.to_string(), "gespeichert");
                ui.add_space(12.0);
                stat_card(ui, "AKTIV VERFOLGT", &active_count.to_string(), "mit Aktivität");
                ui.add_space(12.0);
                stat_card(ui, "BEFEHLE", &format_number(commands), "über alle Sessions");
            });

            ui.add_space(30.0);
            ui.horizontal(|ui| {
                ui.add_space(32.0);
                ui.label(RichText::new("Zuletzt verwendet").size(18.0).strong().color(Color32::from_rgb(230, 237, 244)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let search = egui::TextEdit::singleline(&mut self.search_query)
                        .hint_text("Session suchen …")
                        .desired_width(220.0)
                        .margin(Vec2::new(10.0, 7.0));
                    ui.add(search);
                    ui.add_space(32.0);
                });
            });
            ui.add_space(16.0);

            if filtered.is_empty() {
                empty_state(ui, self.search_query.trim().is_empty());
            } else {
                for session in &filtered {
                    ui.horizontal(|ui| {
                        ui.add_space(32.0);
                        session_card(ui, session, selected_session == Some(session.id));
                    });
                    ui.add_space(10.0);
                }
            }
            ui.add_space(28.0);
        });

        ui.visuals_mut().panel_fill = previous_fill;
    }
}

fn stat_card(ui: &mut Ui, title: &str, value: &str, caption: &str) {
    egui::Frame::none()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, BORDER))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::same(15.0))
        .show(ui, |ui| {
            ui.set_min_width(150.0);
            ui.set_max_width(230.0);
            ui.label(RichText::new(title).size(10.0).strong().color(MUTED));
            ui.add_space(4.0);
            ui.label(RichText::new(value).size(25.0).strong().color(Color32::from_rgb(239, 244, 249)));
            ui.label(RichText::new(caption).size(11.0).color(MUTED));
        });
}

fn session_card(ui: &mut Ui, session: &Session, selected: bool) {
    let width = (ui.available_width() - 32.0).max(280.0);
    egui::Frame::none()
        .fill(if selected { SURFACE_HOVER } else { SURFACE })
        .stroke(Stroke::new(1.0, if selected { ACCENT } else { BORDER }))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::same(16.0))
        .show(ui, |ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(Vec2::new(42.0, 42.0), Layout::top_down(Align::Center), |ui| {
                    egui::Frame::none()
                        .fill(Color32::from_rgb(32, 54, 54))
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::same(9.0))
                        .show(ui, |ui| {
                            ui.label(RichText::new("⌘").size(17.0).strong().color(ACCENT));
                        });
                });
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&session.name).size(15.0).strong().color(Color32::from_rgb(235, 241, 247)));
                        if selected {
                            ui.label(RichText::new("AUSGEWÄHLT").size(9.0).strong().color(ACCENT));
                        }
                    });
                    ui.add_space(4.0);
                    ui.label(RichText::new(session.working_directory.display().to_string()).size(11.0).color(MUTED));
                    if !session.description.is_empty() {
                        ui.add_space(5.0);
                        ui.label(RichText::new(&session.description).size(12.0).color(Color32::from_rgb(185, 196, 209)));
                    }
                    if !session.tags.is_empty() {
                        ui.add_space(7.0);
                        ui.horizontal_wrapped(|ui| {
                            for tag in &session.tags {
                                ui.label(RichText::new(format!("  {tag}  ")).size(10.0).color(ACCENT).background_color(Color32::from_rgb(30, 48, 48)));
                            }
                        });
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(format!("{} Befehle", session.metadata.total_commands)).size(11.0).color(MUTED));
                        ui.label(RichText::new(format!("{} Dateien", session.metadata.files_changed)).size(11.0).color(MUTED));
                        ui.label(RichText::new(time_label(session)).size(10.0).color(Color32::from_rgb(116, 131, 149)));
                    });
                });
            });
        });
}

fn empty_state(ui: &mut Ui, no_sessions: bool) {
    ui.horizontal(|ui| {
        ui.add_space(32.0);
        egui::Frame::none()
            .fill(SURFACE)
            .stroke(Stroke::new(1.0, BORDER))
            .rounding(egui::Rounding::same(10.0))
            .inner_margin(egui::Margin::same(26.0))
            .show(ui, |ui| {
                ui.set_min_width(430.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(if no_sessions { "Noch keine Sessions" } else { "Nichts gefunden" }).size(17.0).strong().color(Color32::from_rgb(230, 237, 244)));
                    ui.add_space(5.0);
                    ui.label(RichText::new(if no_sessions { "Erstelle eine Session, um dein Projekt hier zu sehen." } else { "Passe den Suchbegriff an und versuch es erneut." }).size(12.0).color(MUTED));
                });
            });
    });
}

fn time_label(session: &Session) -> String {
    match session.last_active {
        Some(active) => format!("Aktiv {}", active.format("%d.%m.%Y %H:%M")),
        None => format!("Erstellt {}", session.created_at.format("%d.%m.%Y")),
    }
}

fn format_number(value: u64) -> String {
    let digits = value.to_string();
    let mut formatted = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            formatted.push('.');
        }
        formatted.push(digit);
    }
    formatted
}

// change 001 - Create dark session overview with search, metrics, and selectable session cards
