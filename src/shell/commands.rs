use crate::variables::ShellVariables;
use std::env;
use std::io::Write;

type Res = Result<(), String>;

fn io_err(e: std::io::Error) -> String {
    e.to_string()
}

pub fn echo(args: &[&str], out: &mut impl Write) -> Res {
    writeln!(out, "{}", args.join(" ")).map_err(io_err)
}

pub fn pwd(out: &mut impl Write) -> Res {
    let path = env::current_dir().map_err(|e| format!("pwd: {}", e))?;
    writeln!(out, "{}", path.display()).map_err(io_err)
}

pub fn cd(args: &[&str]) -> Result<(), String> {
    match args.first() {
        Some(path) => match env::set_current_dir(path) {
            Ok(()) => Ok(()),
            Err(e) => Err(format!("cd: {}: {}", path, e)),
        },
        None => {
            let home = env::var("HOME")
                .or_else(|_| env::var("USERPROFILE"))
                .map_err(|_| "cd: HOME Path not set".to_string())?;
            env::set_current_dir(home).map_err(|e| format!("cd: {}", e))
        }
    }
}

pub fn export(args: &[&str], state: &mut ShellVariables) -> Result<(), String> {
    match args.first() {
        Some(arg) => match arg.split_once('=') {
            Some((name, value)) => {
                state.set(name, value);
                Ok(())
            }
            None => Err(String::from("Syntax: export <NAME>=<value>")),
        },
        None => Err(String::from("export: missing argument")),
    }
}

pub fn show_variables(args: &[&str], state: &ShellVariables, out: &mut impl Write) -> Res {
    match args.first() {
        Some(name) => match state.get(name) {
            Some(value) => writeln!(out, "{}={}", name, value).map_err(io_err),
            None => Err(format!("{}: not set", name)),
        },
        None => {
            for (name, value) in state.all() {
                writeln!(out, "{}={}", name, value).map_err(io_err)?;
            }
            Ok(())
        }
    }
}

pub fn help(out: &mut impl Write) -> Res {
    let text = "\
Info Menu for Ferrisdesk.
Befehle:
  -> echo <text>
  -> pwd
  -> cd <path>
  -> export <name>=<value>
  -> env <NAME>
  -> fm [path]
  -> theme [dark|light|system]
  -> firebu [on|off]
  -> help
";
    write!(out, "{}", text).map_err(io_err)
}
