use ::ferrisdesk::variables::ShellVariables;
use ::ferrisdesk::{NextStep, run_line};

fn run(line: &str) -> NextStep {
    let mut state = ShellVariables::new();
    let mut out: Vec<u8> = Vec::new();
    run_line(line, &mut state, &mut out)
}

#[test]
fn fm_without_argument_open_fm_in_current_dir() {
    assert!(matches!(run("fm"), NextStep::FileManager(None)));
}

#[test]
fn fm_with_dir_as_argument() {
    assert!(matches!(run("fm src"), NextStep::FileManager(Some(arg)) if arg == "src"));
}

#[test]
fn theme_without_argument_asks_for_the_current_theme() {
    assert!(matches!(run("theme"), NextStep::Theme(None)));
}

#[test]
fn theme_with_argument_passes_the_name() {
    assert!(matches!(run("theme light"), NextStep::Theme(Some(n)) if n == "light"));
}

#[test]
fn firebu_passes_on_or_off() {
    assert!(matches!(run("firebu"), NextStep::Firebu(None)));
    assert!(matches!(run("firebu off"), NextStep::Firebu(Some(arg)) if arg == "off"));
}
