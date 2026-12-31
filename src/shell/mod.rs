pub mod command_history;
pub mod command_reader;
pub mod commands;
pub mod help;
pub mod program;
pub mod variables;

use command_reader::{Command, recognize_command, split_into_words};
use program::RunningProgram;
use std::io::Write;
use variables::{ShellVariables, replace_variable};

pub enum NextStep {
    Continue,
    Exit,
    FileManager(Option<String>),
    Theme(Option<String>),
    Clear,
    Failed,
    Firebu(Option<String>),
    Started(RunningProgram),
}

/// Only the program name for the log, without folders and arguments.
fn program_name(name: &str) -> String {
    crate::logging::short_name(std::path::Path::new(name))
}

pub fn run_line(line: &str, state: &mut ShellVariables, out: &mut impl Write) -> NextStep {
    if !line.matches('"').count().is_multiple_of(2) {
        let _ = writeln!(out, "Syntax Error: missing closing quote");
        return NextStep::Failed;
    }
    let parts = split_into_words(line.trim());
    let expanded: Vec<String> = parts.iter().map(|w| replace_variable(w, state)).collect();
    let refs: Vec<&str> = expanded.iter().map(|s| s.as_str()).collect();

    let result = match recognize_command(&refs) {
        Command::Exit => return NextStep::Exit,
        Command::Empty => Ok(()),
        Command::Echo(args) => commands::echo(args, out),
        Command::Pwd => commands::pwd(out),
        Command::Cd(args) => commands::cd(args),
        Command::Export(args) => commands::export(args, state),
        Command::Env(args) => commands::show_variables(args, state, out),
        Command::Fm(args) => {
            return NextStep::FileManager(args.first().map(|path| path.to_string()));
        }
        Command::Theme(args) => return NextStep::Theme(args.first().map(|name| name.to_string())),
        Command::Ls(args) => commands::ls(args, out),
        Command::Cat(args) => commands::cat(args, out),
        Command::Mkdir(args) => commands::mkdir(args),
        Command::Touch(args) => commands::touch(args),
        Command::Rm(args) => commands::rm(args),
        Command::Clear => return NextStep::Clear,
        Command::Firebu(args) => return NextStep::Firebu(args.first().map(|arg| arg.to_string())),
        Command::Help(args) => help::help(args, out),
        Command::Other(name, args) => match RunningProgram::start(name, args, state) {
            Ok(program) => return NextStep::Started(program),
            Err(e) => {
                log::warn!("Could not start program: {}", program_name(name));
                Err(e)
            }
        },
    };
    if let Err(e) = result {
        let _ = writeln!(out, "{}", e);
        return NextStep::Failed;
    }
    NextStep::Continue
}
