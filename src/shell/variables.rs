use std::collections::HashMap;
use std::env;

pub struct ShellVariables {
    vars: HashMap<String, String>,
}

impl ShellVariables {
    pub fn new() -> ShellVariables {
        ShellVariables {
            vars: env::vars().collect(),
        }
    }
    pub fn get(&self, name: &str) -> Option<&String> {
        self.vars.get(name)
    }
    pub fn set(&mut self, name: &str, value: &str) {
        self.vars.insert(name.to_string(), value.to_string());
    }
    pub fn all(&self) -> &HashMap<String, String> {
        &self.vars
    }
}

impl Default for ShellVariables {
    fn default() -> Self {
        Self::new()
    }
}

pub fn replace_variable(word: &str, state: &ShellVariables) -> String {
    let Some(rest) = word.strip_prefix('$') else {
        return word.to_string();
    };

    let end = rest
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(rest.len());
    if end == 0 {
        return word.to_string();
    }

    let (name, tail) = rest.split_at(end);
    let value = state.get(name).map_or("", String::as_str);
    format!("{value}{tail}")
}
