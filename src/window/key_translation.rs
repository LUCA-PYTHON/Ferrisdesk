use crossterm::event::{KeyCode, KeyModifiers};
use eframe::egui::{self};

pub(super) fn translate_egui_event(event: &egui::Event) -> Vec<(KeyCode, KeyModifiers)> {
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
                let mods = if modifiers.shift {
                    KeyModifiers::SHIFT
                } else {
                    KeyModifiers::NONE
                };

                return vec![(code, mods)];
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
                    Key::Z if !modifiers.shift => Some('z'),
                    Key::Y => Some('y'),
                    Key::A => Some('a'),
                    Key::I => Some('i'),
                    _ => None,
                };
                if let Some(c) = letter {
                    let mods = if c.is_ascii_uppercase() {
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
