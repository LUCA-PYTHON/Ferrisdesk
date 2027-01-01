use super::*;
use eframe::egui::{self};
use ferrisdesk::folder_tree::{self};
use std::path::PathBuf;

pub(super) enum SidebarPopup {
    NewFile(PathBuf),
    NewFolder(PathBuf),
    Rename(PathBuf),
    Delete(PathBuf),
}

impl MainWindow {
    pub(super) fn draw_popup(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.explorer_dialog.take() else {
            return;
        };
        let title = match &dialog {
            SidebarPopup::NewFile(_) => "New file",
            SidebarPopup::NewFolder(_) => "New folder",
            SidebarPopup::Rename(_) => "Rename",
            SidebarPopup::Delete(_) => "Delete",
        };
        let mut submit = false;
        let mut cancel = false;
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                match &dialog {
                    SidebarPopup::Delete(path) => {
                        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
                        if path.is_dir() {
                            ui.label(format!("Move folder '{}' to the recycle bin?", name));
                            ui.label("Everything inside goes with it");
                        } else {
                            ui.label(format!("Move '{}' to the recycle bin?", name));
                        }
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
                    ui.colored_label(colors_for(ui.visuals().dark_mode).notice, error);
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
            match self.apply_popup(&dialog) {
                Ok(()) => {
                    self.dialog_error = None;
                    if matches!(dialog, SidebarPopup::Delete(_)) {
                        let now = ctx.input(|i| i.time);
                        self.firebu.logic.react(Event::Deleted, now);
                    }
                    if let Some(folder_tree) = self.folder_tree.as_mut() {
                        folder_tree.refresh();
                    }
                    return;
                }
                Err(e) => self.dialog_error = Some(e),
            }
        }
        self.explorer_dialog = Some(dialog);
    }

    pub(super) fn apply_popup(&mut self, dialog: &SidebarPopup) -> Result<(), String> {
        match dialog {
            SidebarPopup::NewFile(dir) => {
                let path = folder_tree::create_file(dir, self.dialog_input.trim())?;
                self.open_file(&path);
                Ok(())
            }
            SidebarPopup::NewFolder(dir) => {
                folder_tree::create_folder(dir, self.dialog_input.trim()).map(|_| ())
            }
            SidebarPopup::Rename(path) => {
                let new_path = folder_tree::rename_entry(path, self.dialog_input.trim())?;
                if let Some(editor) = self.fm.as_mut()
                    && let Ok(open) = std::path::absolute(&editor.file_path)
                    && let Some(moved) = folder_tree::path_after_rename(&open, path, &new_path)
                {
                    editor.file_path = moved.to_string_lossy().into_owned();
                }
                Ok(())
            }
            SidebarPopup::Delete(path) => {
                let root = self
                    .folder_tree
                    .as_ref()
                    .map(|folder_tree| folder_tree.root.clone())
                    .ok_or("No file tree open")?;
                let open_inside = self.fm.as_ref().filter(|editor| {
                    std::path::absolute(&editor.file_path).is_ok_and(|p| p.starts_with(path))
                });
                if open_inside.is_some_and(|editor| editor.modified) {
                    return Err(
                        "Unsaved changes: save or close the open file befor deleting".to_string(),
                    );
                }
                folder_tree::trash_entry(path, &root)?;
                if open_inside.is_some() {
                    self.fm = None;
                }
                Ok(())
            }
        }
    }
}
