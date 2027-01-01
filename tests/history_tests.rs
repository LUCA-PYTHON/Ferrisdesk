use ferrisdesk::command_history::{History, MAX_LINES, should_remember};

fn history(lines: &[&str]) -> History {
    History::from_text(&lines.join("\n"))
}

#[test]
fn loading_skips_empty_lines() {
    let history = History::from_text("ls \n\n   \ncd src\r\n");
    assert_eq!(history.lines(), ["ls", "cd src"]);
}

#[test]
fn loading_keeps_only_the_neweset_lines() {
    let text: Vec<String> = (0..MAX_LINES + 5).map(|i| format!("echo {}", i)).collect();
    let history = History::from_text(&text.join("\n"));
    assert_eq!(history.lines().len(), MAX_LINES);
    assert_eq!(history.lines()[0], "echo 5");
}

#[test]
fn up_goes_back_and_stops_at_the_oldest() {
    let mut history = history(&["a", "b", "c"]);
    assert_eq!(history.older(""), Some("c"));
    assert_eq!(history.older(""), Some("b"));
    assert_eq!(history.older(""), Some("a"));
    assert_eq!(history.older(""), None);
}

#[test]
fn down_comes_back_to_what_was_typed() {
    let mut history = history(&["a", "b"]);
    history.older("half tipped");
    history.older("");
    assert_eq!(history.newer(), Some("b"));
    assert_eq!(history.newer(), Some("half tipped"));
    assert_eq!(history.newer(), None);
}

#[test]
fn down_without_up_does_nothing() {
    let mut history = history(&["a"]);
    assert_eq!(history.newer(), None);
}

#[test]
fn empty_history_gives_nothing() {
    let mut history = history(&[]);
    assert_eq!(history.older("x"), None);
    assert_eq!(history.newer(), None);
}

#[test]
fn add_skips_empty_and_repeated_lines() {
    let mut history = history(&["ls"]);
    history.add("ls");
    history.add("   ");
    history.add("pwd");
    assert_eq!(history.lines(), ["ls", "pwd"]);
}

#[test]
fn add_starts_from_the_newest_again() {
    let mut history = history(&["a", "b"]);
    history.older("");
    history.older("");
    history.add("c");
    assert_eq!(history.older(""), Some("c"));
}

#[test]
fn lines_with_leading_space_are_not_remembered() {
    let mut history = history(&["ls"]);
    history.add(" export TOKEN=secret");
    assert_eq!(history.lines(), ["ls"]);
    assert!(!should_remember(" export TOKEN=secret"));
    assert!(should_remember("export NAME=Welt"));
}
