use eframe::egui;
use ferrisdesk::editor::Editor;
use ferrisdesk::folder_tree::FolderTree;
use ferrisdesk::settings::{self, ThemeChoice};
use ferrisdesk::variables::ShellVariables;

mod colors;
mod editor_view;
mod funki;
mod key_translation;
mod popups;
mod sidebar;
mod terminal_view;

use colors::{colors_for, egui_theme_for};
use funki::{Funki, Pose};
use key_translation::translate_egui_event;
use popups::SidebarPopup;

pub struct MainWindow {
    state: ShellVariables,
    input: String,
    output: String,
    fm: Option<Editor>,
    fm_rows: usize,
    fm_cols: usize,
    theme: ThemeChoice,
    folder_tree: Option<FolderTree>,
    explorer_dialog: Option<SidebarPopup>,
    dialog_input: String,
    dialog_error: Option<String>,
    notice: Option<String>,
    quit_after_close: bool,
    funki: Funki,
}

fn build_prompt() -> String {
    match std::env::current_dir() {
        Ok(path) => format!("ferrisdesk: {}>", path.display()),
        Err(..) => String::from("ferrisdesk>"),
    }
}

impl MainWindow {
    pub fn new(cc: &eframe::CreationContext<'_>) -> MainWindow {
        let theme = settings::load_theme();
        cc.egui_ctx.set_theme(egui_theme_for(theme));
        let mut funki = Funki::new(&cc.egui_ctx);
        funki.visible = settings::load_funki();
        MainWindow {
            state: ShellVariables::new(),
            input: String::new(),
            output: String::new(),
            fm: None,
            fm_rows: 20,
            fm_cols: 80,
            theme,
            folder_tree: None,
            explorer_dialog: None,
            dialog_input: String::new(),
            dialog_error: None,
            notice: None,
            quit_after_close: false,
            funki,
        }
    }
}

impl eframe::App for MainWindow {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if ui.input(|i| i.viewport().close_requested())
            && let Some(editor) = self.fm.as_mut()
            && editor.modified
        {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.explorer_dialog = None;
            editor.close();
            self.quit_after_close = true;
        }

        if ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::T)) {
            let next = self.theme.next();
            self.set_theme(ui.ctx(), next);
        }

        self.draw_sidebar(ui);
        self.draw_popup(ui.ctx());
        if self.fm.is_some() {
            self.draw_editor(ui);
        } else {
            self.draw_terminal(ui);
            self.funki.show_in_corner(ui.ctx());
        }
    }
}
