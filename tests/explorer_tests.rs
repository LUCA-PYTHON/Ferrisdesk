use std::fs;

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