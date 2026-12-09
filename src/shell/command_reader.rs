pub enum Command<'a> {
    Exit,
    Empty,
    Echo(&'a [&'a str]),
    Pwd,
    Cd(&'a [&'a str]),
    Export(&'a [&'a str]),
    Env(&'a [&'a str]),
    Fm(&'a [&'a str]),
    Theme(&'a [&'a str]),
    Ls(&'a [&'a str]),
    Cat(&'a [&'a str]),
    Mkdir(&'a [&'a str]),
    Touch(&'a [&'a str]),
    Rm(&'a [&'a str]),
    Clear,
    Firebu(&'a [&'a str]),
    Help(&'a [&'a str]),
    Other(&'a str, &'a [&'a str]),
}

pub fn recognize_command<'a>(parts: &'a [&'a str]) -> Command<'a> {
    if parts.is_empty() {
        return Command::Empty;
    }

    if parts[0] == "exit" {
        return Command::Exit;
    }

    if parts[0] == "echo" {
        return Command::Echo(&parts[1..]);
    }

    if parts[0] == "pwd" {
        return Command::Pwd;
    }

    if parts[0] == "cd" {
        return Command::Cd(&parts[1..]);
    }

    if parts[0] == "export" {
        return Command::Export(&parts[1..]);
    }

    if parts[0] == "env" {
        return Command::Env(&parts[1..]);
    }

    if parts[0] == "fm" {
        return Command::Fm(&parts[1..]);
    }

    if parts[0] == "theme" {
        return Command::Theme(&parts[1..]);
    }

    if parts[0] == "ls" {
        return Command::Ls(&parts[1..]);
    }

    if parts[0] == "cat" {
        return Command::Cat(&parts[1..]);
    }

    if parts[0] == "mkdir" {
        return Command::Mkdir(&parts[1..]);
    }

    if parts[0] == "touch" {
        return Command::Touch(&parts[1..]);
    }

    if parts[0] == "rm" {
        return Command::Rm(&parts[1..]);
    }

    if parts[0] == "clear" || parts[0] == "cls" {
        return Command::Clear;
    }

    if parts[0] == "firebu" {
        return Command::Firebu(&parts[1..]);
    }

    if parts[0] == "help" || parts[0] == "h" {
        return Command::Help(&parts[1..]);
    }

    Command::Other(parts[0], &parts[1..])
}

pub fn split_into_words(line: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut in_word = false;

    for c in line.chars() {
        if c == '"' {
            in_quotes = !in_quotes;
            in_word = true;
        } else if c.is_whitespace() && !in_quotes {
            if in_word {
                words.push(std::mem::take(&mut current));
                in_word = false;
            }
        } else {
            current.push(c);
            in_word = true;
        }
    }
    if in_word {
        words.push(current);
    }

    words
}
