use super::*;
use eframe::egui::{self};
use ferrisdesk::editor::Editor;
use ferrisdesk::folder_tree::{FolderTree, TreeEntry, clean_absolute_path};
use std::path::{Path, PathBuf};

pub(super) enum SidebarAction {
    Toggle(PathBuf),
    Open(PathBuf),
    Ask(SidebarPopup),
    Refresh,
    Close,
    Up,
}

pub(super) fn draw_tree_entries(
    ui: &mut egui::Ui,
    nodes: &[TreeEntry],
    depth: usize,
    action: &mut Option<SidebarAction>,
) {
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
                    SidebarAction::Toggle(node.path.clone())
                } else {
                    SidebarAction::Open(node.path.clone())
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
                    *action = Some(SidebarAction::Ask(SidebarPopup::NewFile(dir.clone())));
                    ui.close();
                }
                if ui.button("New folder").clicked() {
                    *action = Some(SidebarAction::Ask(SidebarPopup::NewFolder(dir.clone())));
                    ui.close();
                }
                ui.separator();
                if ui.button("Rename").clicked() {
                    *action = Some(SidebarAction::Ask(SidebarPopup::Rename(node.path.clone())));
                    ui.close();
                }
                if ui.button("Delete").clicked() {
                    *action = Some(SidebarAction::Ask(SidebarPopup::Delete(node.path.clone())));
                    ui.close();
                }
            });
        });
        if node.expanded
            && let Some(children) = &node.children
        {
            draw_tree_entries(ui, children, depth + 1, action);
        }
    }
}

impl MainWindow {
    pub(super) fn hide_sidebar(&mut self) {
        self.folder_tree = None;
        self.explorer_dialog = None;
        self.notice = None;
    }

    pub(super) fn show_file_manager(&mut self, arg: Option<String>) {
        let given = arg.unwrap_or_else(|| ".".to_string());
        let abs = clean_absolute_path(Path::new(&given)).unwrap_or_else(|_| PathBuf::from(&given));
        if abs.is_dir() {
            self.folder_tree = Some(FolderTree::new(abs));
            self.notice = None;
            return;
        }

        if abs.is_dir() {
            self.folder_tree = Some(FolderTree::new(abs));
            self.notice = None;
            return;
        }
        if let Some(parent) = abs.parent()
            && !parent.is_dir()
        {
            self.output.push_str(&format!(
                "fm: {}: directory does not exist\n",
                parent.display()
            ));
            return;
        }

        match Editor::open(&abs.to_string_lossy()) {
            Ok(editor) => {
                self.fm = Some(editor);
                self.notice = None;
                if let Some(dir) = abs.parent().filter(|dir| dir.is_dir()) {
                    self.folder_tree = Some(FolderTree::new(dir.to_path_buf()));
                }
            }
            Err(e) => self.output.push_str(&format!("{}\n", e)),
        }
    }

    pub(super) fn close_file_manager(&mut self) {
        if self.fm.as_ref().is_some_and(|editor| editor.modified) {
            self.notice = Some("Unsaved changes: press CTRL+S or CTRL+X first".to_string());
            return;
        }
        self.fm = None;
        self.hide_sidebar();
    }

    pub(super) fn open_file(&mut self, path: &Path) {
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

    pub(super) fn draw_sidebar(&mut self, ui: &mut egui::Ui) {
        let Some(folder_tree) = self.folder_tree.as_ref() else {
            return;
        };

        let mut action: Option<SidebarAction> = None;
        egui::Panel::left("folder_tree")
            .resizable(true)
            .default_size(240.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.strong("Files");
                    if ui.button("Refresh").clicked() {
                        action = Some(SidebarAction::Refresh);
                    }
                    if ui.button("Close").clicked() {
                        action = Some(SidebarAction::Close);
                    }
                });
                ui.monospace(folder_tree.root.display().to_string());
                ui.separator();
                if let Some(notice) = &self.notice {
                    ui.colored_label(colors_for(ui.visuals().dark_mode).notice, notice);
                }
                if let Some(error) = &folder_tree.error {
                    ui.colored_label(colors_for(ui.visuals().dark_mode).notice, error);
                }
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        if folder_tree.root.parent().is_some()
                            && ui
                                .selectable_label(false, egui::RichText::new("..").monospace())
                                .clicked()
                        {
                            action = Some(SidebarAction::Up);
                        }
                        draw_tree_entries(ui, &folder_tree.nodes, 0, &mut action);
                    });
            });

        match action {
            Some(SidebarAction::Toggle(path)) => {
                if let Some(folder_tree) = self.folder_tree.as_mut() {
                    folder_tree.open_or_close(&path);
                }
            }
            Some(SidebarAction::Refresh) => {
                if let Some(folder_tree) = self.folder_tree.as_mut() {
                    folder_tree.refresh();
                }
            }
            Some(SidebarAction::Up) => {
                if let Some(folder_tree) = self.folder_tree.as_mut() {
                    folder_tree.go_to_parent();
                }
            }
            Some(SidebarAction::Close) => self.close_file_manager(),
            Some(SidebarAction::Open(path)) => self.open_file(&path),
            Some(SidebarAction::Ask(dialog)) => {
                self.dialog_input = match &dialog {
                    SidebarPopup::Rename(path) => path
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
}
