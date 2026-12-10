use crate::variables::ShellVariables;
use std::env;
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::Path;
use std::process::{self, ExitStatus, Stdio};
use std::time::SystemTime;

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

pub fn ls(args: &[&str], out: &mut impl Write) -> Res {
    let dir = args.first().copied().unwrap_or(".");
    let path = Path::new(dir);
    if path.is_file() {
        return writeln!(out, "{}", dir).map_err(io_err);
    }
    let entries = fs::read_dir(path).map_err(|e| format!("ls: {}: {}", dir, e))?;
    let mut names: Vec<String> = Vec::new();
    for entry in entries.flatten() {
        let mut name = entry.file_name().to_string_lossy().into_owned();
        if entry.path().is_dir() {
            name.push('/');
        }
        names.push(name);
    }
    names.sort_by_key(|name| name.to_lowercase());
    for name in names {
        writeln!(out, "{}", name).map_err(io_err)?;
    }
    Ok(())
}

const MAX_CAT_SIZE: u64 = 10 * 1024 * 1024;

pub fn cat(args: &[&str], out: &mut impl Write) -> Res {
    if args.is_empty() {
        return Err("cat: missing file".to_string());
    }

    for file in args {
        let size = fs::metadata(file)
            .map_err(|e| format!("cat: {}: {}", file, e))?
            .len();
        if size > MAX_CAT_SIZE {
            return Err(format!("cat: {}: file too large", file));
        }

        let bytes = fs::read(file).map_err(|e| format!("cat: {}: {}", file, e))?;
        let text = String::from_utf8_lossy(&bytes);
        write!(out, "{}", text).map_err(io_err)?;
        if !text.is_empty() && !text.ends_with('\n') {
            writeln!(out).map_err(io_err)?;
        }
    }
    Ok(())
}

pub fn mkdir(args: &[&str]) -> Res {
    if args.is_empty() {
        return Err("mkdir: missing folder name".to_string());
    }
    for dir in args {
        fs::create_dir(dir).map_err(|e| format!("mkdir: {}: {}", dir, e))?;
    }
    Ok(())
}

pub fn touch(args: &[&str]) -> Res {
    if args.is_empty() {
        return Err("touch: missing file name".to_string());
    }
    for file in args {
        let opened = fs::OpenOptions::new().create(true).append(true).open(file);
        let result = opened.and_then(|f| f.set_modified(SystemTime::now()));
        result.map_err(|e| format!("touch: {}: {}", file, e))?;
    }
    Ok(())
}

pub fn rm(args: &[&str]) -> Res {
    let recursive = args.first() == Some(&"-r");
    let paths = if recursive { &args[1..] } else { args };
    if paths.is_empty() {
        return Err("rm: missing path".to_string());
    }
    for path in paths {
        let target = Path::new(path);
        let result = if target.is_dir() {
            if !recursive {
                return Err(format!("rm: {}: is a folder (use 'rm -r')", path));
            }
            fs::remove_dir_all(target)
        } else {
            fs::remove_file(target)
        };
        result.map_err(|e| format!("rm: {}: {}", path, e))?;
    }
    Ok(())
}

pub fn build_command(name: &str, args: &[&str], state: &ShellVariables) -> process::Command {
    let mut command = process::Command::new(name);
    command.args(args);
    command.env_clear().envs(state.all());
    command.stdin(Stdio::null());

    #[cfg(windows)]
    {
        use ::std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOWS: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOWS);
    }

    command
}

pub fn start_error(name: &str, error: io::Error) -> String {
    match error.kind() {
        ErrorKind::NotFound => format!("{}: command not found", name),
        _ => format!("{}: {}", name, error),
    }
}

pub fn exit_result(status: ExitStatus) -> Res {
    if status.success() {
        return Ok(());
    }
    match status.code() {
        Some(code) => Err(format!("[exit code {}]", code)),
        None => Err("[program was stopped]".to_string()),
    }
}

pub fn run_extern(name: &str, args: &[&str], state: &ShellVariables, out: &mut impl Write) -> Res {
    let output = build_command(name, args, state)
        .output()
        .map_err(|e| start_error(name, e))?;
    write!(out, "{}", String::from_utf8_lossy(&output.stdout)).map_err(io_err)?;
    write!(out, "{}", String::from_utf8_lossy(&output.stderr)).map_err(io_err)?;
    exit_result(output.status)
}
