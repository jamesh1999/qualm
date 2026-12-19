mod common;

use common::TempRulesDir;
use qualm::rules::collect_files;

#[tokio::test]
async fn collects_all_files_recursively() {
    let dir = TempRulesDir::new("collect-recursive");
    dir.write("a.rs", "fn a() {}");
    dir.write("nested/b.rs", "fn b() {}");
    dir.write("nested/deep/c.toml", "");

    let files = collect_files(&[dir.path().to_path_buf()]).await;
    let relative: Vec<String> = files
        .iter()
        .map(|path| {
            path.strip_prefix(dir.path())
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();

    assert_eq!(relative, ["a.rs", "nested/b.rs", "nested/deep/c.toml"]);
}

#[tokio::test]
async fn accepts_plain_files_as_well_as_directories() {
    let dir = TempRulesDir::new("collect-mixed");
    dir.write("nested/b.rs", "fn b() {}");
    dir.write("other.toml", "");

    let files = collect_files(&[
        dir.path().join("nested").to_path_buf(),
        dir.path().join("other.toml"),
    ])
    .await;

    assert_eq!(files.len(), 2);
    let basenames: Vec<String> = files
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(basenames, ["b.rs", "other.toml"]);
}

#[tokio::test]
async fn ignores_unreadable_paths() {
    let dir = TempRulesDir::new("collect-missing");
    let files = collect_files(&[dir.path().join("does-not-exist")]).await;
    assert!(files.is_empty());
}
