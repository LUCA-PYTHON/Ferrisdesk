use super::*;
use eframe::egui::{self, Color32};
use ferrisdesk::settings::{self, ThemeChoice};

pub(super) struct ColorSet {
    pub(super) prompt: Color32,
    pub(super) notice: Color32,
    pub(super) line_number: Color32,
    pub(super) selection: Color32,
}

pub(super) fn colors_for(dark: bool) -> ColorSet {
    if dark {
        ColorSet {
            prompt: Color32::from_rgb(120, 200, 120),
            notice: Color32::LIGHT_RED,
            line_number: Color32::from_gray(120),
            selection: Color32::from_rgb(60, 90, 140),
        }
    } else {
        ColorSet {
            prompt: Color32::from_rgb(0, 110, 0),
            notice: Color32::from_rgb(180, 0, 0),
            line_number: Color32::from_gray(130),
            selection: Color32::from_rgb(173, 214, 255),
        }
    }
}

pub(super) fn egui_theme_for(choice: ThemeChoice) -> egui::ThemePreference {
    match choice {
        ThemeChoice::Dark => egui::ThemePreference::Dark,
        ThemeChoice::Light => egui::ThemePreference::Light,
        ThemeChoice::System => egui::ThemePreference::System,
    }
}

impl MainWindow {
    pub(super) fn set_theme(&mut self, ctx: &egui::Context, choice: ThemeChoice) {
        self.theme = choice;
        ctx.set_theme(egui_theme_for(choice));
        settings::save_theme(choice);
        let now = ctx.input(|i| i.time);
        self.firebu.logic.react(Event::ThemeChanged, now);
    }

    pub(super) fn theme_command(&mut self, name: Option<String>, ctx: &egui::Context) {
        let Some(name) = name else {
            self.output.push_str(&format!(
                "theme: {} (use: theme dark|light|system)\n",
                self.theme.name()
            ));
            return;
        };
        match ThemeChoice::parse(&name) {
            Some(choice) => {
                self.set_theme(ctx, choice);
                self.output.push_str(&format!("theme: {}\n", choice.name()));
            }
            None => self.output.push_str("theme: use dark, light or system\n"),
        }
    }
}
