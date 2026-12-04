use super::*;
use eframe::egui::{self};
use ferrisdesk::{NextStep, run_line};

impl MainWindow {
    pub(super) fn run_typed_line(&mut self, prompt: &str, ctx: &egui::Context) {
        let line = std::mem::take(&mut self.input);
        ferrisdesk::command_history::save_line(&line);
        self.output.push_str(&format!("{} {}\n", prompt, line));

        let mut buf: Vec<u8> = Vec::new();
        let flow = run_line(&line, &mut self.state, &mut buf);
        self.output.push_str(&String::from_utf8_lossy(&buf));

        let now = ctx.input(|i| i.time);
        match flow {
            NextStep::Failed => self.funki.set(Pose::Error, now),
            NextStep::Continue if !line.trim().is_empty() => self.funki.set(Pose::Happy, now),
            _ => {}
        }

        match flow {
            NextStep::Failed => {}
            NextStep::Exit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            NextStep::FileManager(path) => self.show_file_manager(path),
            NextStep::Theme(name) => self.theme_command(name, ctx),
            NextStep::Funki(arg) => self.funki_command(arg),
            NextStep::Continue => {}
        }
    }

    fn funki_command(&mut self, arg: Option<String>) {
        match arg.as_deref() {
            Some("on") => {
                self.funki.visible = true;
                settings::save_funki(true);
                self.output.push_str("funki: on\n");
            }
            Some("off") => {
                self.funki.visible = false;
                settings::save_funki(false);
                self.output.push_str("funki: off\n");
            }
            None => {
                let state = if self.funki.visible { "on" } else { "off" };
                self.output
                    .push_str(&format!("funki: {} (use: funki on|off)\n", state));
            }
            Some(_) => self.output.push_str("funki: use on or off\n"),
        }
    }

    pub(super) fn draw_terminal(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .auto_shrink([false; 2])
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(&self.output).monospace());

                    ui.horizontal(|ui| {
                        let prompt = build_prompt();
                        ui.label(
                            egui::RichText::new(&prompt)
                                .monospace()
                                .color(colors_for(ui.visuals().dark_mode).prompt),
                        );

                        let output = egui::TextEdit::singleline(&mut self.input)
                            .font(egui::TextStyle::Monospace)
                            .frame(egui::Frame::NONE)
                            .desired_width(f32::INFINITY)
                            .show(ui);
                        let text =
                            egui::Rect::from_min_size(output.galley_pos, output.galley.size());
                        self.funki.dodge = self.funki.dodged(text);
                        let response = output.response.response;

                        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            self.run_typed_line(&prompt, &ctx);
                        }

                        if ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy))) {
                            self.input.clear();
                        }

                        if self.explorer_dialog.is_none() {
                            response.request_focus();
                        }
                    });
                });
        });
    }
}
