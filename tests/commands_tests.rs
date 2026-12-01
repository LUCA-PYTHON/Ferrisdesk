use rust_shell::command_reader::{Command, recognize_command};
use rust_shell::commands;
use rust_shell::variables::ShellVariables;

#[test]
fn identifies_exit() {
    let result = recognize_command(&["exit"]);
    assert!(matches!(result, Command::Exit));
}

#[test]
fn identifies_pwd() {
    let result = recognize_command(&["pwd"]);
    assert!(matches!(result, Command::Pwd));
}

#[test]
fn identifies_empty() {
    let input: [&str; 0] = [];
    let result = recognize_command(&input);
    assert!(matches!(result, Command::Empty));
}

#[test]
fn identifies_echo_empty() {
    let result = recognize_command(&["echo"]);
    assert!(matches!(result, Command::Echo(args) if args.is_empty()));
}

#[test]
fn identifies_echo_with_args() {
    let result = recognize_command(&["echo", "a", "b"]);
    assert!(matches!(result, Command::Echo(args) if args == ["a", "b"]));
}

#[test]
fn identifies_cd_empty() {
    let result = recognize_command(&["cd"]);
    assert!(matches!(result, Command::Cd(args) if args.is_empty()));
}

#[test]
fn identifies_cd_with_arg() {
    let result = recognize_command(&["cd", "/tmp"]);
    assert!(matches!(result, Command::Cd(args) if args == ["/tmp"]));
}

#[test]
fn identifies_cd_failed() {
    let result = commands::cd(&["/notexisting"]);
    assert!(result.is_err());
}

#[test]
fn identifies_export() {
    let result = recognize_command(&["export", "TEST=test"]);
    assert!(matches!(result, Command::Export(args) if args == ["TEST=test"]));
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
fn env_cmd_without_equals_sign_fails() {
    let state = ShellVariables::new();
    let input = ["test"];
    assert!(commands::show_variables(&input, &state, &mut Vec::new()).is_err());
}
