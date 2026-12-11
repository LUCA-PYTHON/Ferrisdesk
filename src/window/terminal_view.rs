use super::*;
use eframe::egui::{self};
use ferrisdesk::{NextStep, run_line};

impl MainWindow {
    pub(super) fn run_typed_line(&mut self, prompt: &str, ctx: &egui::Context) {
        let line = std::mem::take(&mut self.input);
        ferrisdesk::command_history::save_line(&line);
        self.history.add(&line);
        self.output.push_str(&format!("{} {}\n", prompt, line));

        let mut buf: Vec<u8> = Vec::new();
        let flow = run_line(&line, &mut self.state, &mut buf);
        self.output.push_str(&String::from_utf8_lossy(&buf));

        let now = ctx.input(|ip| ip.time);
        match flow {
            NextStep::Failed => self.firebu.logic.react(Event::CommandFailed, now),
            NextStep::Continue if !line.trim().is_empty() => {
                self.firebu.logic.react(Event::CommandOk, now)
            }
            _ => {}
        }

        match flow {
            NextStep::Failed => {}
            NextStep::Exit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            NextStep::FileManager(path) => self.show_file_manager(path),
            NextStep::Theme(name) => self.theme_command(name, ctx),
            NextStep::Clear => self.output.clear(),
            NextStep::Firebu(arg) => self.firebu_command(arg, now),
            NextStep::Started(program) => {
                self.running = Some(program);
                self.firebu.logic.set(Pose::Think, now);
            }
            NextStep::Continue => {}
        }
    }

    pub(super) fn poll_program(&mut self, ctx: &egui::Context) {
        let Some(program) = self.running.as_mut() else {
            return;
        };
        let mut lines = Vec::new();
        let finished = program.poll(&mut lines);
        for line in lines {
            self.output.push_str(&line);
            self.output.push('\n');
        }

        let now = ctx.input(|ip| ip.time);
        match finished {
            None => ctx.request_repaint_after(std::time::Duration::from_millis(50)),
            Some(Ok(())) => {
                self.running = None;
                self.firebu.logic.react(Event::CommandOk, now);
            }
            Some(Err(e)) => {
                self.running = None;
                self.output.push_str(&format!("{}\n", e));
                self.firebu.logic.react(Event::CommandFailed, now);
            }
        }
    }

    fn firebu_command(&mut self, arg: Option<String>, now: f64) {
        let leaving = self.firebu.logic.pose() == Pose::Bye;
        match arg.as_deref() {
            Some("on") if self.firebu.visible && !leaving => {
                self.output.push_str("firebu: I'm already here :)\n");
            }
            Some("on") => {
                self.firebu.visible = true;
                settings::save_firebu(true);
                self.firebu.logic.react(Event::TurnedOn, now);
                self.output.push_str("firebu: I'm back!\n");
            }
            Some("off") if !self.firebu.visible => {
                self.output.push_str("firebu: I'm already hiding\n");
            }
            Some("off") if leaving => {
                self.output.push_str("firebu: I'm going, I'm going...\n");
            }
            Some("off") => {
                if self.firebu_on_screen() {
                    self.firebu.logic.react(Event::TurnedOff, now);
                } else {
                    self.firebu.visible = false;
                }
                settings::save_firebu(false);
                self.output.push_str("firebu: Byeee!\n");
            }
            None => {
                let state = if self.firebu.visible {
                    "visible"
                } else {
                    "hiding"
                };
                self.output.push_str(&format!(
                    "firebu: I'm {} right now (use: firebu on|off)\n",
                    state
                ));
            }
            Some(_) => self
                .output
                .push_str("firebu: Hmm, I don't get that. Try 'on' or 'off'.\n"),
        }
    }

    pub(super) fn draw_terminal(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();

        if std::mem::take(&mut self.clear_selection)
            && let Some(plugin) = ctx.plugin_opt::<egui::text_selection::LabelSelectionState>()
        {
            plugin.lock().clear_selection();
        }

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .auto_shrink([false; 2])
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(&self.output).monospace());

                    let output_selected = ui
                        .ctx()
                        .plugin_opt::<egui::text_selection::LabelSelectionState>()
                        .is_some_and(|plugin| plugin.lock().has_selection());
                    let copy_pressed =
                        ui.input(|ip| ip.events.iter().any(|e| matches!(e, egui::Event::Copy)));
                    let ctrl_c = copy_pressed && !output_selected;

                    if let Some(program) = self.running.as_mut() {
                        if ctrl_c {
                            program.stop();
                            self.output.push_str("^C\n");
                        }
                        ui.label(
                            egui::RichText::new(format!("{} is running ...", program.name))
                                .monospace()
                                .italics(),
                        );
                        return;
                    }

                    ui.horizontal(|ui| {
                        let prompt = build_prompt();
                        ui.label(
                            egui::RichText::new(&prompt)
                                .monospace()
                                .color(colors_for(ui.visuals().dark_mode).prompt),
                        );

                        let mut from_history = false;
                        if self.explorer_dialog.is_none() {
                            let up = ui.input_mut(|ip| {
                                ip.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)
                            });
                            let down = ui.input_mut(|ip| {
                                ip.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)
                            });
                            let line = if up {
                                self.history.older(&self.input)
                            } else if down {
                                self.history.newer()
                            } else {
                                None
                            };
                            if let Some(line) = line {
                                self.input = line.to_string();
                                from_history = true;
                            }
                        }

                        let mut output = egui::TextEdit::singleline(&mut self.input)
                            .font(egui::TextStyle::Monospace)
                            .frame(egui::Frame::NONE)
                            .desired_width(f32::INFINITY)
                            .show(ui);
                        let text =
                            egui::Rect::from_min_size(output.galley_pos, output.galley.size());
                        self.firebu.dodge = self.firebu.dodged(text);
                        let response = output.response.response;

                        if from_history {
                            let end = egui::text::CCursor::new(self.input.chars().count());
                            output
                                .state
                                .cursor
                                .set_char_range(Some(egui::text::CCursorRange::one(end)));
                            output.state.store(ui.ctx(), response.id);
                        }

                        if response.lost_focus() && ui.input(|ip| ip.key_pressed(egui::Key::Enter))
                        {
                            self.run_typed_line(&prompt, &ctx);
                        }

                        if ctrl_c {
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
