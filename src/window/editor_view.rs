use super::*;
use eframe::egui::{self, Color32};
use ferrisdesk::editor::{EditorDialog, MessageKind, SHORTCUTS, TAB_WIDTH, char_index};

pub(super) enum MouseAction {
    Click(usize, usize),
    DragStart(usize, usize),
    Drag(usize, usize),
}

impl MainWindow {
    pub(super) fn draw_editor(&mut self, ui: &mut egui::Ui) {
        let events = if self.explorer_dialog.is_some() {
            Vec::new()
        } else {
            ui.input(|i| i.events.clone())
        };
        let ctrl_held = ui.input(|i| i.modifiers.ctrl);
        let mut close = false;
        let mut cursor_moved = false;
        if let Some(editor) = self.fm.as_mut() {
            'events: for event in &events {
                if matches!(event, egui::Event::Cut) && !ctrl_held {
                    continue;
                }
                if let egui::Event::Paste(text) = event {
                    editor.paste_text(text);
                    cursor_moved = true;
                    continue;
                }
                for (code, modifiers) in translate_egui_event(event) {
                    cursor_moved = true;
                    if editor.press_key(code, modifiers, self.fm_rows) {
                        close = true;
                        break 'events;
                    }
                }
                if editor.dialog == EditorDialog::Nothing {
                    self.quit_after_close = false;
                }
            }
            if let Some(text) = editor.pending_clipboard.take() {
                ui.ctx().copy_text(text);
            }
            if cursor_moved {
                editor.scroll_to_cursor(self.fm_rows, self.fm_cols);
            }
        }

        if close {
            if self.quit_after_close {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            let mut deleted = false;
            if let Some(editor) = self.fm.take()
                && editor.file_deleted
            {
                deleted = true;
                self.output
                    .push_str(&format!("fm: {} moved to recycle bin\n", editor.file_path));
                let now = ui.input(|i| i.time);
                self.firebu.logic.react(Event::Deleted, now);
            }
            if deleted {
                if let Some(folder_tree) = self.folder_tree.as_mut() {
                    folder_tree.refresh();
                }
            } else {
                self.hide_sidebar();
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
        let mut mouse: Option<MouseAction> = None;
        let mut wheel_rows: isize = 0;
        let mut wheel_cols: iszie = 0;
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

                let screen_col = col.saturating_sub(gutter);
                let line = editor.lines.get(row).map_or(&[][..], Vec::as_slice);
                let visible = line.get(editor.scroll_col..).unwrap_or_default();
                (row, editor.scroll_col + char_index(visible, screen_col))
            };
            if response.hovered() {
                self.wheel_rest += ui.input(|i| i.smooth_scroll_delta());
                let whole_cols = (self.wheel_rest.x / char_width).trunc();
                let whole_rows = (self.wheel_rest.y / row_height).trunc();
                self.wheel_rest -= egui::vec2(whole_cols * char_width, whole_rows * row_height);
                wheel_cols = -(whole_cols as isize);
                wheel_rows = -(whole_rows as isize);
            }
            if response.drag_started() {
                if let Some(origin) = ui.input(|i| i.pointer.press_origin()) {
                    let (r, c) = to_cell(origin);
                    mouse = Some(MouseAction::DragStart(r, c));
                }
            } else if response.dragged() {
                if let Some(pos) = response.interact_pointer_pos() {
                    let (r, c) = to_cell(pos);
                    mouse = Some(MouseAction::Drag(r, c));
                }
            } else if response.clicked()
                && let Some(pos) = response.interact_pointer_pos()
            {
                let (r, c) = to_cell(pos);
                mouse = Some(MouseAction::Click(r, c));
            }

            let colors = colors_for(ui.visuals().dark_mode);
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

                    let shown = if *ch == '\t' {
                        " ".repeat(TAB_WIDTH)
                    } else {
                        ch.to_string()
                    };
                    job.append(&shown, 0.0, format);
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
                MouseAction::Click(r, c) => editor.mouse_click(r, c),
                MouseAction::DragStart(r, c) => editor.mouse_drag_start(r, c),
                MouseAction::Drag(r, c) => editor.mouse_drag(r, c),
            }
            ui.ctx().request_repaint();
        }
        if rows != self.fm_rows || cols != self.fm_cols {
            self.fm_rows = rows;
            self.fm_cols = cols;
            ui.ctx().request_repaint();
        }
        if (wheel_rows != 0 || wheel_cols != 0)
            && let Some(editor) = self.fm.as_mut()
        {
            editor.scroll_by(wheel_rows, rows);
            editor.scroll_sideways_by(wheel_cols, cols);
            ui.ctx().request_repaint();
        }
    }
}
