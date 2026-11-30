pub mod builtins;
pub mod explorer;
pub mod file_managment;
pub mod history;
pub mod names;
pub mod parser;
pub mod settings;
pub mod state;

use parser::{Command, identify, parse_line};
use state::{ShellState, expand};
use std::io::Write;

pub enum Flow {
    Continue,
    Exit,
    FileManager(Option<String>),
    Theme(Option<String>),
}

pub fn execute(line: &str, state: &mut ShellState, out: &mut impl Write) -> Flow {
    let parts = parse_line(line.trim());
    let expanded: Vec<String> = parts.iter().map(|w| expand(w, state)).collect();
    let refs: Vec<&str> = expanded.iter().map(|s| s.as_str()).collect();

    let result = match identify(&refs) {
        Command::Exit => return Flow::Exit,
        Command::Empty => Ok(()),
        Command::Echo(args) => builtins::echo(args, out),
        Command::Pwd => builtins::pwd(out),
        Command::Cd(args) => builtins::cd(args),
        Command::Export(args) => builtins::export(args, state),
        Command::Env(args) => builtins::env_cmd(args, state, out),
        Command::Fm(args) => return Flow::FileManager(args.first().map(|path| path.to_string())),
        Command::Theme(args) => return Flow::Theme(args.first().map(|name| name.to_string())),
        Command::Help => builtins::help(out),
        Command::Other(name, args) => {
            writeln!(out, "Command: {:?}\nArgs: {:?}", name, args).map_err(|e| e.to_string())
        }
    };
    if let Err(e) = result {
        let _ = writeln!(out, "{}", e);
    }
    Flow::Continue
}
