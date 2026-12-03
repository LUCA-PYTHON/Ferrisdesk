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

        match flow {
            NextStep::Exit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            NextStep::FileManager(path) => self.show_file_manager(path),
            NextStep::Theme(name) => self.theme_command(name, ctx),
            NextStep::Continue => {}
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

                        let response = ui.add(
                            egui::TextEdit::singleline(&mut self.input)
                                .font(egui::TextStyle::Monospace)
                                .frame(egui::Frame::NONE)
                                .desired_width(f32::INFINITY),
                        );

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
