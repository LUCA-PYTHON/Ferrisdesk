use ferrisdesk::variables::{ShellVariables, replace_variable};
use ferrisdesk::{NextStep, run_line};

fn state_with(name: &str, value: &str) -> ShellVariables {
    let mut state = ShellVariables::new();
    state.set(name, value);
    state
}

#[test]
fn variable_is_replaced() {
    let state = state_with("FD_NAME", "Luca");
    assert_eq!(replace_variable("$FD_NAME", &state), "Luca");
}

#[test]
fn unknown_variable_becomes_empty() {
    let state = ShellVariables::new();
    assert_eq!(replace_variable("$FD_GIBTS_NICHT_123", &state), "");
}

#[test]
fn text_after_the_name_is_kept() {
    let state = state_with("FD_DIR", "/home");
    assert_eq!(replace_variable("$FD_DIR/bilder", &state), "/home/bilder");
    assert_eq!(replace_variable("$FD_DIR.", &state), "/home.");
}

#[test]
fn lonely_dollar_stays() {
    let state = ShellVariables::new();
    assert_eq!(replace_variable("$", &state), "$");
    assert_eq!(replace_variable("$/", &state), "$/");
}

fn run_all(lines: &[&str]) -> (NextStep, String) {
    let mut state = ShellVariables::new();
    let mut out: Vec<u8> = Vec::new();
    let mut step = NextStep::Continue;
    for line in lines {
        step = run_line(line, &mut state, &mut out);
    }
    (step, String::from_utf8_lossy(&out).into_owned())
}

#[test]
fn export_then_echo() {
    let (_, text) = run_all(&["export FD_A=hallo", "echo $FD_A welt"]);
    assert_eq!(text, "hallo welt\n");
}

#[test]
fn missing_closing_quote_fails() {
    let (step, text) = run_all(&["echo \"abc"]);
    assert!(matches!(step, NextStep::Failed));
    assert!(text.contains("missing closing quote"));
}

#[test]
fn unknown_command_fails() {
    let (step, text) = run_all(&["fd_gibts_nicht_123"]);
    assert!(matches!(step, NextStep::Failed));
    assert!(text.contains("command not found"));
}
