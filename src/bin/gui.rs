#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use crossterm::event::{KeyCode, KeyModifiers};
use eframe::egui::{self, Color32};
use rust_shell::file_managment::{Editor, MessageKind, SHORTCUTS};
use rust_shell::parser::{Command, identify, parse_line};
use rust_shell::state::{ShellState, expand};
use rust_shell::{Flow, execute};

enum Mouse {
    Click(usize, usize),
    DragStart(usize, usize),
    Drag(usize, usize),
}

struct ShellApp {
    state: ShellState,
    input: String,
    output: String,
    fm: Option<Editor>,
    fm_rows: usize,
    fm_cols: usize,
}

fn build_prompt() -> String {
    match std::env::current_dir() {
        Ok(path) => format!("rust-shell: {}>", path.display()),
        Err(..) => String::from("rust-shell>"),
    }
}

fn fm_args(line: &str, state: &ShellState) -> Option<Vec<String>> {
    let parts = parse_line(line.trim());
    let expanded: Vec<String> = parts.iter().map(|w| expand(w, state)).collect();
    let refs: Vec<&str> = expanded.iter().map(|s| s.as_str()).collect();
    match identify(&refs) {
        Command::Fm(args) => Some(args.iter().map(|s| s.to_string()).collect()),
        _ => None,
    }
}

fn keys_from_event(event: &egui::Event) -> Vec<(KeyCode, KeyModifiers)> {
    use egui::Key;

    match event {
        egui::Event::Text(text) => text
            .chars()
            .map(|c| (KeyCode::Char(c), KeyModifiers::NONE))
            .collect(),
        egui::Event::Cut => vec![(KeyCode::Char('x'), KeyModifiers::CONTROL)],
        egui::Event::Copy => vec![(KeyCode::Char('c'), KeyModifiers::CONTROL)],
        egui::Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } => {
            let special = match key {
                Key::Enter => Some(KeyCode::Enter),
                Key::Tab => Some(KeyCode::Tab),
                Key::Backspace => Some(KeyCode::Backspace),
                Key::Delete => Some(KeyCode::Delete),
                Key::Escape => Some(KeyCode::Esc),
                Key::ArrowLeft => Some(KeyCode::Left),
                Key::ArrowRight => Some(KeyCode::Right),
                Key::ArrowUp => Some(KeyCode::Up),
                Key::ArrowDown => Some(KeyCode::Down),
                Key::Home => Some(KeyCode::Home),
                Key::End => Some(KeyCode::End),
                Key::PageUp => Some(KeyCode::PageUp),
                Key::PageDown => Some(KeyCode::PageDown),
                _ => None,
            };
            if let Some(code) = special {
                return vec![(code, KeyModifiers::NONE)];
            }

            if modifiers.ctrl && !modifiers.alt {
                let letter = match key {
                    Key::S => Some(if modifiers.shift { 'S' } else { 's' }),
                    Key::D => Some('d'),
                    Key::L => Some('l'),
                    Key::K => Some('k'),
                    Key::U => Some('u'),
                    Key::R => Some('r'),
                    Key::F => Some('f'),
                    Key::Z => Some('z'),
                    Key::A => Some('a'),
                    Key::I => Some('i'),
                    _ => None,
                };
                if let Some(c) = letter {
                    let mods = if c == 'S' {
                        KeyModifiers::CONTROL | KeyModifiers::SHIFT
                    } else {
                        KeyModifiers::CONTROL
                    };
                    return vec![(KeyCode::Char(c), mods)];
                }
            }
            vec![]
        }
        _ => vec![],
    }
}

impl ShellApp {
    fn run_input(&mut self, prompt: &str, ctx: &egui::Context) {
        let line = std::mem::take(&mut self.input);
        rust_shell::history::append(&line);
        self.output.push_str(&format!("{} {}\n", prompt, line));

        if let Some(args) = fm_args(&line, &self.state) {
            match args.first() {
                None => self.output.push_str("fm: missing argument\n"),
                Some(path) => match Editor::open(path) {
                    Ok(editor) => self.fm = Some(editor),
                    Err(e) => self.output.push_str(&format!("{}\n", e)),
                },
            }
            return;
        }

        let mut buf: Vec<u8> = Vec::new();
        let flow = execute(&line, &mut self.state, &mut buf);
        self.output.push_str(&String::from_utf8_lossy(&buf));

        if let Flow::Exit = flow {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn shell_ui(&mut self, ui: &mut egui::Ui) {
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
                                .color(Color32::from_rgb(120, 200, 120)),
                        );

                        let response = ui.add(
                            egui::TextEdit::singleline(&mut self.input)
                                .font(egui::TextStyle::Monospace)
                                .frame(egui::Frame::NONE)
                                .desired_width(f32::INFINITY),
                        );

                        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            self.run_input(&prompt, &ctx);
                        }

                        if ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy))) {
                            self.input.clear();
                        }

                        response.request_focus();
                    });
                });
        });
    }

    fn fm_ui(&mut self, ui: &mut egui::Ui) {
        let events = ui.input(|i| i.events.clone());
        let ctrl_held = ui.input(|i| i.modifiers.ctrl);
        let mut close = false;
        if let Some(editor) = self.fm.as_mut() {
            'events: for event in &events {
                if matches!(event, egui::Event::Cut) && !ctrl_held {
                    continue;
                }
                if let egui::Event::Paste(text) = event {
                    editor.paste_text(text);
                    continue;
                }
                for (code, modifiers) in keys_from_event(event) {
                    if editor.handle_key(code, modifiers, self.fm_rows) {
                        close = true;
                        break 'events;
                    }
                }
            }
            if let Some(text) = editor.pending_clipboard.take() {
                ui.ctx().copy_text(text);
            }
            editor.scroll_to_cursor(self.fm_rows, self.fm_cols);
        }

        if close {
            if let Some(editor) = self.fm.take()
                && editor.file_deleted
            {
                self.output
                    .push_str(&format!("fm: {} deleted\n", editor.file_path));
            }
            ui.ctx().request_repaint();
            return;
        }

        let Some(editor) = self.fm.as_ref() else {
            return;
        };

        egui::Panel::top("fm_top").show(ui, |ui| {
            ui.horizontal(|ui| {
                let title = format!(
                    " fm {}{}",
                    editor.file_path,
                    if editor.modified { " [modified]" } else { "" }
                );
                ui.label(egui::RichText::new(title).monospace().strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.monospace(format!(
                        "Line {}, Col {}",
                        editor.cursor_row + 1,
                        editor.cursor_col + 1
                    ));
                });
            });
        });

        egui::Panel::bottom("fm_bottom").show(ui, |ui| {
            if editor.status_message.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    for (key, text) in SHORTCUTS {
                        ui.label(
                            egui::RichText::new(format!(" {} ", key))
                                .monospace()
                                .color(Color32::BLACK)
                                .background_color(Color32::from_gray(210)),
                        );
                        ui.monospace(format!(" {} ", text));
                    }
                });
            } else {
                let color = match editor.status_kind {
                    MessageKind::Info => Color32::from_rgb(0, 100, 0),
                    MessageKind::Error | MessageKind::Prompt => Color32::from_rgb(139, 0, 0),
                };
                egui::Frame::new().fill(color).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new(format!(" {}", editor.status_message))
                            .monospace()
                            .color(Color32::WHITE),
                    );
                });
            }
        });

        let mut rows = self.fm_rows;
        let mut cols = self.fm_cols;
        let mut mouse: Option<Mouse> = None;
        egui::CentralPanel::default().show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let font = egui::TextStyle::Monospace.resolve(ui.style());
            let row_height = ui.text_style_height(&egui::TextStyle::Monospace);
            rows = ((ui.available_height() / row_height).floor() as usize).max(1);

            let number_width = editor.lines.len().to_string().len();

            let char_width = ui.ctx().fonts_mut(|f| f.glyph_width(&font, 'M'));
            let gutter = number_width + 3;
            cols = (((ui.available_width() / char_width).floor() as usize).saturating_sub(gutter))
                .max(1);

            let area = ui.max_rect();
            let response = ui.interact(
                area,
                ui.make_persistent_id("fm_mouse"),
                egui::Sense::click_and_drag(),
            );
            let to_cell = |pos: egui::Pos2| -> (usize, usize) {
                let row = (((pos.y - area.top()) / row_height).floor().max(0.0) as usize)
                    .min(rows - 1)
                    + editor.scroll_row;
                let col = ((pos.x - area.left()) / char_width).floor().max(0.0) as usize;
                (row, col.saturating_sub(gutter) + editor.scroll_col)
            };
            if response.drag_started() {
                if let Some(origin) = ui.input(|i| i.pointer.press_origin()) {
                    let (r, c) = to_cell(origin);
                    mouse = Some(Mouse::DragStart(r, c));
                }
            } else if response.dragged() {
                if let Some(pos) = response.interact_pointer_pos() {
                    let (r, c) = to_cell(pos);
                    mouse = Some(Mouse::Drag(r, c));
                }
            } else if response.clicked()
                && let Some(pos) = response.interact_pointer_pos()
            {
                let (r, c) = to_cell(pos);
                mouse = Some(Mouse::Click(r, c));
            }

            let text_color = ui.visuals().text_color();
            let background = ui.visuals().panel_fill;

            for (index, line) in editor
                .lines
                .iter()
                .enumerate()
                .skip(editor.scroll_row)
                .take(rows)
            {
                let plain = egui::TextFormat {
                    font_id: font.clone(),
                    color: text_color,
                    ..Default::default()
                };
                let cursor_format = egui::TextFormat {
                    font_id: font.clone(),
                    color: background,
                    background: text_color,
                    ..Default::default()
                };
                let selected_format = egui::TextFormat {
                    font_id: font.clone(),
                    color: text_color,
                    background: Color32::from_rgb(60, 90, 140),
                    ..Default::default()
                };

                let mut job = egui::text::LayoutJob::default();
                job.append(
                    &format!("{:>width$} | ", index + 1, width = number_width),
                    0.0,
                    egui::TextFormat {
                        font_id: font.clone(),
                        color: Color32::DARK_GRAY,
                        ..Default::default()
                    },
                );

                let view: Vec<char> = line
                    .iter()
                    .skip(editor.scroll_col)
                    .take(cols)
                    .copied()
                    .collect();
                let is_cursor_row = index == editor.cursor_row;
                let selection = editor.selected_cols(index);

                for (k, ch) in view.iter().enumerate() {
                    let column = editor.scroll_col + k;
                    let format = if is_cursor_row && column == editor.cursor_col {
                        cursor_format.clone()
                    } else if selection.is_some_and(|(from, to)| column >= from && column < to) {
                        selected_format.clone()
                    } else {
                        plain.clone()
                    };
                    job.append(&ch.to_string(), 0.0, format);
                }
                if is_cursor_row && editor.cursor_col >= editor.scroll_col + view.len() {
                    job.append(" ", 0.0, cursor_format.clone());
                }

                ui.add(
                    egui::Label::new(job)
                        .wrap_mode(egui::TextWrapMode::Extend)
                        .selectable(false),
                );
            }
        });
        if let (Some(action), Some(editor)) = (mouse, self.fm.as_mut()) {
            match action {
                Mouse::Click(r, c) => editor.mouse_click(r, c),
                Mouse::DragStart(r, c) => editor.mouse_drag_start(r, c),
                Mouse::Drag(r, c) => editor.mouse_drag(r, c),
            }
            ui.ctx().request_repaint();
        }
        if rows != self.fm_rows || cols != self.fm_cols {
            self.fm_rows = rows;
            self.fm_cols = cols;
            ui.ctx().request_repaint();
        }
    }
}

impl eframe::App for ShellApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.fm.is_some() {
            self.fm_ui(ui);
        } else {
            self.shell_ui(ui);
        }
    }
}

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../assets/icon.png"))
        .expect("icon.png ist keine gueltige PNG");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 550.0])
            .with_title("Rust Shell")
            .with_app_id("rust-shell")
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "Rust Shell",
        options,
        Box::new(|_cc| {
            Ok(Box::new(ShellApp {
                state: ShellState::new(),
                input: String::new(),
                output: String::new(),
                fm: None,
                fm_rows: 20,
                fm_cols: 80,
            }))
        }),
    )
}
