#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use crossterm::event::{KeyCode, KeyModifiers};
use eframe::egui::{self, Color32};
use rust_shell::explorer::{self, Explorer, Node, absolute_clean};
use rust_shell::file_managment::{Editor, MessageKind, SHORTCUTS};
use rust_shell::settings::{self, ThemeChoice};
use rust_shell::state::ShellState;
use rust_shell::{Flow, execute};
use std::path::{Path, PathBuf};

enum Mouse {
    Click(usize, usize),
    DragStart(usize, usize),
    Drag(usize, usize),
}

enum Action {
    Toggle(PathBuf),
    Open(PathBuf),
    Ask(ExplorerDialog),
    Refresh,
    Close,
    Up,
}

enum ExplorerDialog {
    NewFile(PathBuf),
    NewFolder(PathBuf),
    Rename(PathBuf),
    Delete(PathBuf),
}

fn draw_nodes(ui: &mut egui::Ui, nodes: &[Node], depth: usize, action: &mut Option<Action>) {
    for node in nodes {
        ui.horizontal(|ui| {
            ui.add_space(depth as f32 * 14.0);
            let marker = if !node.is_dir {
                "  "
            } else if node.expanded {
                "v "
            } else {
                "> "
            };
            let label = egui::RichText::new(format!("{}{}", marker, node.name)).monospace();
            let response = ui.selectable_label(false, label);
            if response.clicked() {
                *action = Some(if node.is_dir {
                    Action::Toggle(node.path.clone())
                } else {
                    Action::Open(node.path.clone())
                });
            }
            response.context_menu(|ui| {
                let dir = if node.is_dir {
                    node.path.clone()
                } else {
                    node.path
                        .parent()
                        .map(Path::to_path_buf)
                        .unwrap_or_default()
                };
                if ui.button("New file").clicked() {
                    *action = Some(Action::Ask(ExplorerDialog::NewFile(dir.clone())));
                    ui.close();
                }
                if ui.button("New folder").clicked() {
                    *action = Some(Action::Ask(ExplorerDialog::NewFolder(dir.clone())));
                    ui.close();
                }
                ui.separator();
                if ui.button("Rename").clicked() {
                    *action = Some(Action::Ask(ExplorerDialog::Rename(node.path.clone())));
                    ui.close();
                }
                if ui.button("Delete").clicked() {
                    *action = Some(Action::Ask(ExplorerDialog::Delete(node.path.clone())));
                    ui.close();
                }
            });
        });
        if node.expanded
            && let Some(children) = &node.children
        {
            draw_nodes(ui, children, depth + 1, action);
        }
    }
}

struct ShellApp {
    state: ShellState,
    input: String,
    output: String,
    fm: Option<Editor>,
    fm_rows: usize,
    fm_cols: usize,
    theme: ThemeChoice,
    explorer: Option<Explorer>,
    explorer_dialog: Option<ExplorerDialog>,
    dialog_input: String,
    dialog_error: Option<String>,
    notice: Option<String>,
}

struct Palette {
    prompt: Color32,
    notice: Color32,
    line_number: Color32,
    selection: Color32,
}

fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            prompt: Color32::from_rgb(120, 200, 120),
            notice: Color32::LIGHT_RED,
            line_number: Color32::from_gray(120),
            selection: Color32::from_rgb(60, 90, 140),
        }
    } else {
        Palette {
            prompt: Color32::from_rgb(0, 110, 0),
            notice: Color32::from_rgb(180, 0, 0),
            line_number: Color32::from_gray(130),
            selection: Color32::from_rgb(173, 214, 255),
        }
    }
}

fn preference(choice: ThemeChoice) -> egui::ThemePreference {
    match choice {
        ThemeChoice::Dark => egui::ThemePreference::Dark,
        ThemeChoice::Light => egui::ThemePreference::Light,
        ThemeChoice::System => egui::ThemePreference::System,
    }
}

fn build_prompt() -> String {
    match std::env::current_dir() {
        Ok(path) => format!("rust-shell: {}>", path.display()),
        Err(..) => String::from("rust-shell>"),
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

        let mut buf: Vec<u8> = Vec::new();
        let flow = execute(&line, &mut self.state, &mut buf);
        self.output.push_str(&String::from_utf8_lossy(&buf));

        match flow {
            Flow::Exit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Flow::FileManager(path) => self.open_file_manager(path),
            Flow::Theme(name) => self.theme_command(name, ctx),
            Flow::Continue => {}
        }
    }

    fn set_theme(&mut self, ctx: &egui::Context, choice: ThemeChoice) {
        self.theme = choice;
        ctx.set_theme(preference(choice));
        settings::save_theme(choice);
    }

    fn theme_command(&mut self, name: Option<String>, ctx: &egui::Context) {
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

    fn hide_explorer(&mut self) {
        self.explorer = None;
        self.explorer_dialog = None;
        self.notice = None;
    }

    fn open_file_manager(&mut self, arg: Option<String>) {
        let given = arg.unwrap_or_else(|| ".".to_string());
        let abs = absolute_clean(Path::new(&given)).unwrap_or_else(|_| PathBuf::from(&given));
        if abs.is_dir() {
            self.explorer = Some(Explorer::new(abs));
            self.notice = None;
            return;
        }
        match Editor::open(&given) {
            Ok(editor) => {
                self.fm = Some(editor);
                self.notice = None;
                if let Some(dir) = abs.parent().filter(|dir| dir.is_dir()) {
                    self.explorer = Some(Explorer::new(dir.to_path_buf()));
                }
            }
            Err(e) => self.output.push_str(&format!("{}\n", e)),
        }
    }

    fn close_file_manager(&mut self) {
        if self.fm.as_ref().is_some_and(|editor| editor.modified) {
            self.notice = Some("Unsaved changes: press CTRL+S or CTRL+X first".to_string());
            return;
        }
        self.fm = None;
        self.hide_explorer();
    }

    fn open_path(&mut self, path: &Path) {
        if self.fm.as_ref().is_some_and(|editor| editor.modified) {
            self.notice = Some("Unsaved changes: press CTRL+S or CTRL+X first".to_string());
            return;
        }
        match Editor::open(&path.to_string_lossy()) {
            Ok(editor) => {
                self.fm = Some(editor);
                self.notice = None;
            }
            Err(e) => self.notice = Some(e),
        }
    }

    fn explorer_ui(&mut self, ui: &mut egui::Ui) {
        let Some(explorer) = self.explorer.as_ref() else {
            return;
        };

        let mut action: Option<Action> = None;
        egui::Panel::left("explorer")
            .resizable(true)
            .default_size(240.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.strong("Files");
                    if ui.button("Refresh").clicked() {
                        action = Some(Action::Refresh);
                    }
                    if ui.button("Close").clicked() {
                        action = Some(Action::Close);
                    }
                });
                ui.monospace(explorer.root.display().to_string());
                ui.separator();
                if let Some(notice) = &self.notice {
                    ui.colored_label(palette(ui.visuals().dark_mode).notice, notice);
                }
                if let Some(error) = &explorer.error {
                    ui.colored_label(palette(ui.visuals().dark_mode).notice, error);
                }
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        if explorer.root.parent().is_some()
                            && ui
                                .selectable_label(false, egui::RichText::new("..").monospace())
                                .clicked()
                        {
                            action = Some(Action::Up);
                        }
                        draw_nodes(ui, &explorer.nodes, 0, &mut action);
                    });
            });

        match action {
            Some(Action::Toggle(path)) => {
                if let Some(explorer) = self.explorer.as_mut() {
                    explorer.toggle(&path);
                }
            }
            Some(Action::Refresh) => {
                if let Some(explorer) = self.explorer.as_mut() {
                    explorer.refresh();
                }
            }
            Some(Action::Up) => {
                if let Some(explorer) = self.explorer.as_mut() {
                    explorer.go_up();
                }
            }
            Some(Action::Close) => self.close_file_manager(),
            Some(Action::Open(path)) => self.open_path(&path),
            Some(Action::Ask(dialog)) => {
                self.dialog_input = match &dialog {
                    ExplorerDialog::Rename(path) => path
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    _ => String::new(),
                };
                self.dialog_error = None;
                self.explorer_dialog = Some(dialog);
            }
            None => {}
        }
    }

    fn dialog_ui(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.explorer_dialog.take() else {
            return;
        };
        let title = match &dialog {
            ExplorerDialog::NewFile(_) => "New file",
            ExplorerDialog::NewFolder(_) => "New folder",
            ExplorerDialog::Rename(_) => "Rename",
            ExplorerDialog::Delete(_) => "Delete",
        };
        let mut submit = false;
        let mut cancel = false;
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                match &dialog {
                    ExplorerDialog::Delete(path) => {
                        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
                        ui.label(format!("Really delete '{}'?", name));
                    }
                    _ => {
                        let response = ui.text_edit_singleline(&mut self.dialog_input);
                        response.request_focus();
                        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            submit = true;
                        }
                    }
                }
                if let Some(error) = &self.dialog_error {
                    ui.colored_label(palette(ui.visuals().dark_mode).notice, error);
                }
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() {
                        submit = true;
                    }
                    if ui.button("Cancel").clicked() {
                        cancel = true;
                    }
                });
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    cancel = true;
                }
            });

        if cancel {
            self.dialog_error = None;
            return;
        }
        if submit {
            match self.run_dialog(&dialog) {
                Ok(()) => {
                    self.dialog_error = None;
                    if let Some(explorer) = self.explorer.as_mut() {
                        explorer.refresh();
                    }
                    return;
                }
                Err(e) => self.dialog_error = Some(e),
            }
        }
        self.explorer_dialog = Some(dialog);
    }

    fn run_dialog(&mut self, dialog: &ExplorerDialog) -> Result<(), String> {
        match dialog {
            ExplorerDialog::NewFile(dir) => {
                let path = explorer::create_file(dir, self.dialog_input.trim())?;
                self.open_path(&path);
                Ok(())
            }
            ExplorerDialog::NewFolder(dir) => {
                explorer::create_dir(dir, self.dialog_input.trim()).map(|_| ())
            }
            ExplorerDialog::Rename(path) => {
                let new_path = explorer::rename_path(path, self.dialog_input.trim())?;
                if let Some(editor) = self.fm.as_mut()
                    && std::path::absolute(&editor.file_path).is_ok_and(|p| p == *path)
                {
                    editor.file_path = new_path.to_string_lossy().into_owned();
                }
                Ok(())
            }
            ExplorerDialog::Delete(path) => {
                let root = self
                    .explorer
                    .as_ref()
                    .map(|explorer| explorer.root.clone())
                    .ok_or("No file tree open")?;
                explorer::delete_path(path, &root)?;
                if self.fm.as_ref().is_some_and(|editor| {
                    std::path::absolute(&editor.file_path).is_ok_and(|p| p.starts_with(path))
                }) {
                    self.fm = None;
                }
                Ok(())
            }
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
                                .color(palette(ui.visuals().dark_mode).prompt),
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

                        if self.explorer_dialog.is_none() {
                            response.request_focus();
                        }
                    });
                });
        });
    }

    fn fm_ui(&mut self, ui: &mut egui::Ui) {
        let events = if self.explorer_dialog.is_some() {
            Vec::new()
        } else {
            ui.input(|i| i.events.clone())
        };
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
            let mut deleted = false;
            if let Some(editor) = self.fm.take()
                && editor.file_deleted
            {
                deleted = true;
                self.output
                    .push_str(&format!("fm: {} deleted\n", editor.file_path));
            }
            if deleted {
                if let Some(explorer) = self.explorer.as_mut() {
                    explorer.refresh();
                }
            } else {
                self.hide_explorer();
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

            let colors = palette(ui.visuals().dark_mode);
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
                    background: colors.selection,
                    ..Default::default()
                };

                let mut job = egui::text::LayoutJob::default();
                job.append(
                    &format!("{:>width$} | ", index + 1, width = number_width),
                    0.0,
                    egui::TextFormat {
                        font_id: font.clone(),
                        color: colors.line_number,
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
        if ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::T)) {
            let next = self.theme.next();
            self.set_theme(ui.ctx(), next);
        }
        self.explorer_ui(ui);
        self.dialog_ui(ui.ctx());
        if self.fm.is_some() {
            self.fm_ui(ui);
        } else {
            self.shell_ui(ui);
        }
    }
}

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("icon.png is not a valid PNG");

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
        Box::new(|cc| {
            let theme = settings::load_theme();
            cc.egui_ctx.set_theme(preference(theme));
            Ok(Box::new(ShellApp {
                state: ShellState::new(),
                input: String::new(),
                output: String::new(),
                fm: None,
                fm_rows: 20,
                fm_cols: 80,
                theme,
                explorer: None,
                explorer_dialog: None,
                dialog_input: String::new(),
                dialog_error: None,
                notice: None,
            }))
        }),
    )
}