use rust_shell::command_reader::split_into_words;

#[test]
fn splits_on_whitespace() {
    assert_eq!(split_into_words("ls  -l"), ["ls", "-l"]);
}
