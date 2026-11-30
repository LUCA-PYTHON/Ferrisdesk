use rust_shell::explorer::{
    Explorer, create_dir, create_file, delete_path, read_dir_sorted, rename_path,
};
use std::fs;
use std::path::PathBuf;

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
    let names: Vec<String> = read_dir_sorted(&root)
        .unwrap()
        .into_iter()
        .map(|n| n.name)
        .collect();
    assert_eq!(names, ["a_ordner", "b_ordner", "A.txt", "z.txt"]);
    fs::remove_dir_all(&root).ok();
}
