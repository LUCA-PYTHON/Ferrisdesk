use crate::names::validate_filename;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

const IGNORED: [&str; 2] = [".git", "target"];

pub struct Node {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub expanded: bool,
    pub children: Option<Vec<Node>>,
}

pub fn read_dir_sorted(dir: &Path) -> io::Result<Vec<Node>> {
    let mut nodes = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if IGNORED.contains(&name.as_str()) {
            continue;
        }
        let is_dir = entry.file_type()?.is_dir();
        nodes.push(Node {
            name,
            path: entry.path(),
            is_dir,
            expanded: false,
            children: None,
        });
    }
    nodes.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(nodes)
}

pub struct Explorer {
    pub root: PathBuf,
    pub nodes: Vec<Node>,
    pub error: Option<String>,
}

impl Explorer {
    pub fn new(root: PathBuf) -> Explorer {
        let mut explorer = Explorer {
            root,
            nodes: Vec::new(),
            error: None,
        };
        explorer.reload();
        explorer
    }

    fn reload(&mut self) {
        match read_dir_sorted(&self.root) {
            Ok(nodes) => {
                self.nodes = nodes;
                self.error = None;
            }
            Err(e) => {
                self.nodes.clear();
                self.error = Some(format!("{}: {}", self.root.display(), e));
            }
        }
    }

    pub fn refresh(&mut self) {
        let mut expanded = HashSet::new();
        collect_expanded(&self.nodes, &mut expanded);
        self.reload();
        restore_expanded(&mut self.nodes, &expanded);
    }

    pub fn toggle(&mut self, path: &Path) {
        toggle_in(&mut self.nodes, path);
    }

    pub fn go_up(&mut self) -> bool {
        let Some(parent) = self.root.parent().map(Path::to_path_buf) else {
            return false;
        };
        let mut expanded = HashSet::new();
        collect_expanded(&self.nodes, &mut expanded);
        expanded.insert(self.root.clone());
        self.root = parent;
        self.reload();
        restore_expanded(&mut self.nodes, &expanded);
        true
    }
}

fn toggle_in(nodes: &mut [Node], path: &Path) -> bool {
    for node in nodes.iter_mut() {
        if node.path == path {
            if node.is_dir {
                node.expanded = !node.expanded;
                if node.expanded && node.children.is_none() {
                    node.children = Some(read_dir_sorted(&node.path).unwrap_or_default());
                }
            }
            return true;
        }
        if let Some(children) = node.children.as_mut()
            && toggle_in(children, path)
        {
            return true;
        }
    }
    false
}

fn collect_expanded(nodes: &[Node], out: &mut HashSet<PathBuf>) {
    for node in nodes {
        if node.expanded {
            out.insert(node.path.clone());
        }
        if let Some(children) = &node.children {
            collect_expanded(children, out);
        }
    }
}

fn restore_expanded(nodes: &mut [Node], expanded: &HashSet<PathBuf>) {
    for node in nodes.iter_mut() {
        if node.is_dir && expanded.contains(&node.path) {
            node.expanded = true;
            let mut children = read_dir_sorted(&node.path).unwrap_or_default();
            restore_expanded(&mut children, expanded);
            node.children = Some(children);
        }
    }
}

pub fn create_file(dir: &Path, name: &str) -> Result<PathBuf, String> {
    validate_filename(name)?;
    let path = dir.join(name);
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| format!("{}: {}", name, e))?;
    Ok(path)
}

pub fn create_dir(dir: &Path, name: &str) -> Result<PathBuf, String> {
    validate_filename(name)?;
    let path = dir.join(name);
    if path.exists() {
        return Err(format!("{}: already exists", name));
    }
    fs::create_dir(&path).map_err(|e| format!("{}: {}", name, e))?;
    Ok(path)
}

pub fn rename_path(path: &Path, new_name: &str) -> Result<PathBuf, String> {
    validate_filename(new_name)?;
    let new_path = path.with_file_name(new_name);
    if new_path == path {
        return Ok(new_path);
    }
    let old_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let case_only =
        cfg!(windows) && old_name.eq_ignore_ascii_case(new_name) && old_name != new_name;
    if new_path.exists() && !case_only {
        return Err(format!("{}: already exists", new_name));
    }
    fs::rename(path, &new_path).map_err(|e| format!("{}: {}", new_name, e))?;
    Ok(new_path)
}

pub fn delete_path(path: &Path, root: &Path) -> Result<(), String> {
    if path == root {
        return Err("The root folder cannot be deleted".into());
    }
    let result = if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    result.map_err(|e| format!("{}: {}", path.display(), e))
}

pub fn absolute_clean(path: &Path) -> io::Result<PathBuf> {
    let absolute = std::path::absolute(path)?;
    let mut clean = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                clean.pop();
            }
            other => clean.push(other.as_os_str()),
        }
    }
    Ok(clean)
}
