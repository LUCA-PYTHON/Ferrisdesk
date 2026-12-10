use crate::editor::SHORTCUTS;
use std::io::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Categories {
    Shell,
    Files,
    Editor,
    App,
}

impl Categories {
    pub const ALL: [Categories; 4] = [
        Categories::Shell,
        Categories::Files,
        Categories::Editor,
        Categories::App,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Categories::Shell => "shell",
            Categories::Files => "files",
            Categories::Editor => "editor",
            Categories::App => "app",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Categories::Shell => "Shell commands",
            Categories::Files => "Files and folders",
            Categories::Editor => "File manager and editor",
            Categories::App => "Theme and Firebu",
        }
    }

    pub fn parse(text: &str) -> Option<Categories> {
        let text = text.to_lowercase();
        Categories::ALL
            .into_iter()
            .find(|categorie| categorie.name() == text)
    }
}

pub struct HelpInput {
    pub usage: &'static str,
    pub text: &'static str,
    pub categorie: Categories,
    pub important: bool,
}

impl HelpInput {
    pub fn name(&self) -> &'static str {
        self.usage.split(' ').next().unwrap_or(self.usage)
    }
}

const fn entry(
    usage: &'static str,
    text: &'static str,
    categorie: Categories,
    important: bool,
) -> HelpInput {
    HelpInput {
        usage,
        text,
        categorie,
        important,
    }
}

#[rustfmt::skip]
pub const COMMANDS: [HelpInput; 16] = [
    entry("help [categories|command]", "Show this help",                       Categories::Shell,    true),
    entry("echo <text>",               "Print text out",                       Categories::Shell,    false),
    entry("pwd",                       "Show the current directory",           Categories::Shell,    false),
    entry("cd [path]",                 "Change working directory",             Categories::Shell,    true),
    entry("export <NAME>=<value>",     "Set a variable, use it with $NAME",    Categories::Shell,    false),
    entry("env [NAME]",                "Show all variables or one",            Categories::Shell,    false),
    entry("clear",                     "Clear the screen",                     Categories::Shell,    true),
    entry("exit",                      "Close Ferrisdesk",                     Categories::Shell,    true),
    entry("ls [path]",                 "List files and directory",             Categories::Files,    true),
    entry("cat <file>...",             "Show the content of files",            Categories::Files,    true),
    entry("mkdir <folder>...",         "Create directory",                     Categories::Files,    false),
    entry("touch <file>...",           "Create files or update their time",    Categories::Files,    false),
    entry("rm [-r] <path>...",         "Delete files, directory only with -r", Categories::Files,    false),
    entry("fm [path]",                 "Open the file manager or a file",      Categories::Editor,   true),
    entry("theme [dark|light|system]", "Change the colors",                    Categories::App,      false),
    entry("firebu [on|off]",           "Show or hide Firebu",                  Categories::App,      false),
];

type Res = Result<(), String>;

fn io_err(e: std::io::Error) -> String {
    e.to_string()
}

fn write_entries<'a>(
    entries: impl Iterator<Item = &'a HelpInput> + Clone,
    out: &mut impl Write,
) -> Res {
    let width = entries.clone().map(|e| e.usage.len()).max().unwrap_or(0);
    for entry in entries {
        writeln!(out, "  {:<width$}  {}", entry.usage, entry.text).map_err(io_err)?;
    }
    Ok(())
}

fn overview(out: &mut impl Write) -> Res {
    writeln!(out, "Ferrisdesk help\n\nMost important commands:").map_err(io_err)?;
    write_entries(COMMANDS.iter().filter(|e| e.important), out)?;
    writeln!(out, "\nMore with 'help <categorie>':").map_err(io_err)?;
    for categorie in Categories::ALL {
        writeln!(out, "  {:<8}{}", categorie.name(), categorie.title()).map_err(io_err)?;
    }
    writeln!(out, "\nOr 'help <command>', e.g. help ls").map_err(io_err)
}

fn categorie_help(categorie: Categories, out: &mut impl Write) -> Res {
    writeln!(out, "{}:", categorie.title()).map_err(io_err)?;
    write_entries(COMMANDS.iter().filter(|e| e.categorie == categorie), out)?;
    if categorie == Categories::Editor {
        writeln!(out, "\nKeys in the editor:").map_err(io_err)?;
        let width = SHORTCUTS
            .iter()
            .map(|(key, _)| key.len())
            .max()
            .unwrap_or(0);
        for (key, text) in SHORTCUTS {
            writeln!(out, "  {:<width$}  {}", key, text).map_err(io_err)?;
        }
    }
    Ok(())
}

pub fn help(args: &[&str], out: &mut impl Write) -> Res {
    let Some(word) = args.first() else {
        return overview(out);
    };
    if let Some(categorie) = Categories::parse(word) {
        return categorie_help(categorie, out);
    }
    if let Some(entry) = COMMANDS.iter().find(|e| e.name() == *word) {
        writeln!(out, "{}\n  {}", entry.usage, entry.text).map_err(io_err)?;
        return writeln!(out, "  (categorie: {})", entry.categorie.name()).map_err(io_err);
    }

    let categorie: Vec<&str> = Categories::ALL.iter().map(|t| t.name()).collect();
    Err(format!(
        "help: no help for '{}'. categories: {}",
        word,
        categorie.join(", ")
    ))
}
