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

// $variable zerlegen und info aus env ziehen
pub fn replace_variable(word: &str, state: &ShellVariables) -> String {
    match word.strip_prefix("$") {
        Some(name) => state.get(name).cloned().unwrap_or_default(),
        None => word.to_string(),
    }
}
