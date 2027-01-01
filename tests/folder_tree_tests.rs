use ferrisdesk::folder_tree::{
    FolderTree, clean_absolute_path, create_file, create_folder, delete_entry, read_folder_sorted,
    rename_entry, trash_entry,
};
use std::fs;
use std::path::{Path, PathBuf};

fn temp_tree(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("rs_ex_{}_{}", std::process::id(), name));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("b_ordner/unter")).unwrap();
    fs::create_dir_all(root.join("a_ordner")).unwrap();
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::write(root.join("z.txt"), "z").unwrap();
    fs::write(root.join("A.txt"), "a").unwrap();
    fs::write(root.join("b_ordner/datei.txt"), "d").unwrap();
    root
}

#[test]
fn folders_come_first_and_names_are_sorted() {
    let root = temp_tree("sort");
    let names: Vec<String> = read_folder_sorted(&root)
        .unwrap()
        .into_iter()
        .map(|n| n.name)
        .collect();
    assert_eq!(names, ["a_ordner", "b_ordner", "A.txt", "z.txt"]);
    fs::remove_dir_all(&root).ok();
}

#[test]
fn git_folder_is_ignored() {
    let root = temp_tree("ignore");
    let nodes = read_folder_sorted(&root).unwrap();
    assert!(nodes.iter().all(|n| n.name != ".git"));
    fs::remove_dir_all(&root).ok();
}

#[test]
fn toggle_loads_children_lazily() {
    let root = temp_tree("toggle");
    let mut folder_tree = FolderTree::new(root.clone());
    let folder = root.join("b_ordner");

    let before = folder_tree.nodes.iter().find(|n| n.path == folder).unwrap();
    assert!(before.children.is_none());

    folder_tree.open_or_close(&folder);
    let after = folder_tree.nodes.iter().find(|n| n.path == folder).unwrap();
    assert!(after.expanded);
    assert_eq!(after.children.as_ref().unwrap().len(), 2);

    folder_tree.open_or_close(&folder);
    let closed = folder_tree.nodes.iter().find(|n| n.path == folder).unwrap();
    assert!(!closed.expanded);
    fs::remove_dir_all(&root).ok();
}

#[test]
fn refresh_keeps_expanded_folders() {
    let root = temp_tree("refresh");
    let mut folder_tree = FolderTree::new(root.clone());
    let folder = root.join("b_ordner");
    folder_tree.open_or_close(&folder);

    fs::write(folder.join("neu.txt"), "n").unwrap();
    folder_tree.refresh();

    let node = folder_tree.nodes.iter().find(|n| n.path == folder).unwrap();
    assert!(node.expanded);
    assert_eq!(node.children.as_ref().unwrap().len(), 3);
    fs::remove_dir_all(&root).ok();
}

#[test]
fn create_rename_delete_file() {
    let root = temp_tree("ops");
    let file = create_file(&root, "neu.txt").unwrap();
    assert!(file.exists());
    assert!(create_file(&root, "neu.txt").is_err());
    assert!(create_file(&root, "a:b").is_err());

    let renamed = rename_entry(&file, "umbenannt.txt").unwrap();
    assert!(renamed.exists());
    assert!(!file.exists());
    assert!(rename_entry(&renamed, "z.txt").is_err());

    delete_entry(&renamed, &root).unwrap();
    assert!(!renamed.exists());
    fs::remove_dir_all(&root).ok();
}

#[test]
fn create_and_delete_folder_and_protect_root() {
    let root = temp_tree("dirs");
    let folder = create_folder(&root, "neu").unwrap();
    assert!(folder.is_dir());
    assert!(create_folder(&root, "neu").is_err());

    delete_entry(&folder, &root).unwrap();
    assert!(!folder.exists());

    assert!(delete_entry(&root, &root).is_err());
    assert!(root.exists());
    fs::remove_dir_all(&root).ok();
}

#[test]
fn absolute_clean_resolves_dot_and_dotdot() {
    let cwd = std::env::current_dir().unwrap();
    assert_eq!(clean_absolute_path(Path::new(".")).unwrap(), cwd);
    assert_eq!(clean_absolute_path(Path::new("./a/..")).unwrap(), cwd);
}

#[cfg(unix)]
#[test]
fn absolute_clean_handles_unix_paths() {
    assert_eq!(
        clean_absolute_path(Path::new("/a/b/../c/./d")).unwrap(),
        PathBuf::from("/a/c/d")
    );
    assert_eq!(
        clean_absolute_path(Path::new("/..")).unwrap(),
        PathBuf::from("/")
    );
}

#[test]
fn go_up_moves_root_to_parent_and_keeps_old_root_open() {
    let root = temp_tree("up");
    let child = root.join("b_ordner");
    let mut folder_tree = FolderTree::new(child.clone());

    assert!(folder_tree.go_to_parent());

    assert_eq!(folder_tree.root, root);
    let node = folder_tree.nodes.iter().find(|n| n.path == child).unwrap();
    assert!(node.expanded);
    assert!(node.children.as_ref().unwrap().len() >= 2);
    fs::remove_dir_all(&root).ok();
}

#[cfg(unix)]
#[test]
fn go_up_stops_at_filesystem_root() {
    let mut folder_tree = FolderTree::new(PathBuf::from("/"));
    assert!(!folder_tree.go_to_parent());
    assert_eq!(folder_tree.root, PathBuf::from("/"));
}

#[test]
fn root_folder_never_goes_to_the_recycle_bin() {
    let root = temp_tree("trash_root");
    assert!(trash_entry(&root, &root).is_err());
    assert!(root.exists());
    fs::remove_dir_all(&root).ok();
}
