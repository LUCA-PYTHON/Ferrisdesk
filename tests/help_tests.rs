use ::ferrisdesk::command_reader::{Command, recognize_command};
use ::ferrisdesk::help::{COMMANDS, Categories};
use ::ferrisdesk::variables::ShellVariables;
use ::ferrisdesk::{NextStep, run_line};

fn run(line: &str) -> (NextStep, String) {
    let mut state = ShellVariables::new();
    let mut out: Vec<u8> = Vec::new();
    let step = run_line(line, &mut state, &mut out);
    (step, String::from_utf8(out).unwrap())
}

#[test]
fn help_shows_important_commands_and_topics() {
    let (step, text) = run("help");
    assert!(matches!(step, NextStep::Continue));
    assert!(text.contains("ls [path]"));
    assert!(text.contains("cd [path]"));
    assert!(!text.contains("mkdir"));
    for topic in Categories::ALL {
        assert!(text.contains(topic.name()), "Thema {} fehlt", topic.name());
    }
}

#[test]
fn help_files_shows_only_file_commands() {
    let (_, text) = run("help files");
    for name in ["ls", "cat", "mkdir", "touch", "rm"] {
        assert!(text.contains(name), "{} fehlt", name);
    }
    assert!(!text.contains("echo"));
}

#[test]
fn help_editor_shows_editor_keys() {
    let (_, text) = run("help editor");
    assert!(text.contains("fm [path]"));
    assert!(text.contains("Keys in the editor"));
}

#[test]
fn help_for_one_command() {
    let (step, text) = run("help rm");
    assert!(matches!(step, NextStep::Continue));
    assert!(text.contains("rm [-r] <path>..."));
    assert!(text.contains("categorie: files"));
}

#[test]
fn help_for_unknown_word_fails() {
    let (step, text) = run("help banana");
    assert!(matches!(step, NextStep::Failed));
    assert!(text.contains("no help for 'banana'"));
}

#[test]
fn every_help_entry_is_a_real_command() {
    for entry in &COMMANDS {
        let parts = [entry.name()];
        assert!(
            !matches!(recognize_command(&parts), Command::Other(..)),
            "'{}' steht in der Hilfe, ist aber kein Befehl",
            entry.name()
        );
    }
}
