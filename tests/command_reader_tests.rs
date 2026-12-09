use ferrisdesk::command_reader::{Command, recognize_command, split_into_words};

#[test]
fn splits_on_whitespace() {
    assert_eq!(split_into_words("ls  -l"), ["ls", "-l"]);
}

#[test]
fn empty_line_gives_no_words() {
    assert!(split_into_words("").is_empty());
    assert!(split_into_words("    ").is_empty());
}

#[test]
fn quotes_keep_spaces_in_one_word() {
    assert_eq!(
        split_into_words("cd \"Eigene Dateien\""),
        ["cd", "Eigene Dateien"]
    );
}

#[test]
fn empty_quotes_are_an_empty_word() {
    assert_eq!(split_into_words("echo \"\""), ["echo", ""]);
}

#[test]
fn quotes_in_the_middle_of_a_word() {
    assert_eq!(split_into_words("echo a\"b c\"d"), ["echo", "ab cd"]);
}

#[test]
fn every_builtin_is_recognized() {
    let builtins = [
        "exit", "echo", "pwd", "cd", "export", "env", "fm", "theme", "ls", "cat", "mkdir", "touch",
        "rm", "clear", "cls", "firebu", "help", "h",
    ];
    for name in builtins {
        let parts = [name];
        assert!(
            !matches!(recognize_command(&parts), Command::Other(..)),
            "'{}' wird nicht erkannt",
            name
        );
    }
}
