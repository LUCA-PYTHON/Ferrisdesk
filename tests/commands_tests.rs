use ferrisdesk::command_reader::{Command, recognize_command};
use ferrisdesk::commands;
use ferrisdesk::variables::ShellVariables;

#[test]
fn identifies_empty() {
    let input: [&str; 0] = [];
    let result = recognize_command(&input);
    assert!(matches!(result, Command::Empty));
}

#[test]
fn identifies_echo_with_args() {
    let result = recognize_command(&["echo", "a", "b"]);
    assert!(matches!(result, Command::Echo(args) if args == ["a", "b"]));
}

#[test]
fn cd_to_missing_folder_fails() {
    let result = commands::cd(&["/notexisting"]);
    assert!(result.is_err());
}

#[test]
fn export_with_name_and_value_succeeds() {
    let mut state = ShellVariables::new();
    let result = commands::export(&["NAME=testuser"], &mut state);
    assert!(result.is_ok());
    assert_eq!(state.get("NAME"), Some(&String::from("testuser")));
}

#[test]
fn env_cmd_without_argument() {
    let state = ShellVariables::new();
    let input: [&str; 0] = [];
    assert!(commands::show_variables(&input, &state, &mut Vec::new()).is_ok());
}

#[test]
fn env_with_unknown_name_fails() {
    let state = ShellVariables::new();
    let input = ["test"];
    assert!(commands::show_variables(&input, &state, &mut Vec::new()).is_err());
}
