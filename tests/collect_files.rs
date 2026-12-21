mod common;

use std::path::{Path, PathBuf};

use common::TempRulesDir;
use qualm::files::{collect_all_files, collect_tracked_files};

fn relative(dir: &Path, files: &[PathBuf]) -> Vec<String> {
    files
        .iter()
        .map(|path| {
            path.strip_prefix(dir)
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

#[tokio::test]
async fn all_files_collects_recursively() {
    let dir = TempRulesDir::new("all-recursive");
    dir.write("a.rs", "");
    dir.write("nested/b.rs", "");
    dir.write("nested/deep/c.toml", "");

    let files = collect_all_files(&[dir.path().to_path_buf()]).await;
    let relative = relative(dir.path(), &files);

    assert_eq!(relative, ["a.rs", "nested/b.rs", "nested/deep/c.toml"]);
}

#[tokio::test]
async fn all_files_accepts_plain_files_as_well_as_directories() {
    let dir = TempRulesDir::new("all-plain");
    dir.write("other.toml", "");

    let files = collect_all_files(&[
        dir.path().join("other.toml").to_path_buf(),
        dir.path().join("missing.rs"),
    ])
    .await;

    assert_eq!(files, vec![dir.path().join("other.toml")]);
}

#[tokio::test]
async fn all_files_ignores_unreadable_paths() {
    let dir = TempRulesDir::new("all-unreadable");
    let files = collect_all_files(&[dir.path().join("does-not-exist")]).await;
    assert!(files.is_empty());
}

#[cfg(unix)]
#[tokio::test]
async fn all_files_resolves_and_dedups_symlinks_to_files() {
    let dir = TempRulesDir::new("all-symlink-file");
    dir.write("real.rs", "");
    std::os::unix::fs::symlink(dir.path().join("real.rs"), dir.path().join("alias.rs")).unwrap();

    let files = collect_all_files(&[dir.path().to_path_buf()]).await;

    assert_eq!(relative(dir.path(), &files), ["real.rs"]);
}

#[tokio::test]
async fn tracked_respects_gitignore() {
    let dir = TempRulesDir::new("tracked-gitignore");
    dir.write(".git/config", "");
    dir.write(".gitignore", "ignored.rs\n");
    dir.write("kept.rs", "");
    dir.write("ignored.rs", "");
    dir.write("nested/ignored.rs", "");
    dir.write("nested/kept.rs", "");

    let files = collect_tracked_files(&[dir.path().to_path_buf()]).await;
    let relative = relative(dir.path(), &files);

    assert_eq!(relative, ["kept.rs", "nested/kept.rs"]);
}

#[tokio::test]
async fn tracked_respects_gitignore_in_parent_directories() {
    let dir = TempRulesDir::new("tracked-gitignore-parent");
    dir.write(".git/config", "");
    dir.write(".gitignore", "dropped.rs\n");
    dir.write("nested/dropped.rs", "");
    dir.write("nested/kept.rs", "");
    dir.write("nested/deeper/dropped.rs", "");
    dir.write("nested/deeper/kept.rs", "");

    let files = collect_tracked_files(&[dir.path().join("nested")]).await;
    let relative = relative(&dir.path().join("nested"), &files);

    assert_eq!(relative, ["deeper/kept.rs", "kept.rs"]);
}

#[tokio::test]
async fn tracked_ignores_gitignore_without_a_repository() {
    let dir = TempRulesDir::new("tracked-no-repo");
    dir.write(".gitignore", "ignored.rs\n");
    dir.write("kept.rs", "");
    dir.write("ignored.rs", "");

    let files = collect_tracked_files(&[dir.path().to_path_buf()]).await;
    let relative = relative(dir.path(), &files);

    assert_eq!(relative, ["ignored.rs", "kept.rs"]);
}

#[tokio::test]
async fn tracked_respects_qualmignore() {
    let dir = TempRulesDir::new("tracked-qualmignore");
    dir.write(".qualmignore", "ignored.rs\n");
    dir.write("kept.rs", "");
    dir.write("ignored.rs", "");

    let files = collect_tracked_files(&[dir.path().to_path_buf()]).await;
    let relative = relative(dir.path(), &files);

    assert_eq!(relative, ["kept.rs"]);
}

#[tokio::test]
async fn tracked_skips_hidden_files() {
    let dir = TempRulesDir::new("tracked-hidden");
    dir.write(".hidden.rs", "");
    dir.write(".dir/inner.rs", "");
    dir.write("shown.rs", "");

    let files = collect_tracked_files(&[dir.path().to_path_buf()]).await;
    let relative = relative(dir.path(), &files);

    assert_eq!(relative, ["shown.rs"]);
}

#[tokio::test]
async fn tracked_skips_the_git_directory() {
    let dir = TempRulesDir::new("tracked-git-dir");
    dir.write(".git/config", "");
    dir.write(".git/objects/aa/bb", "");
    dir.write("kept.rs", "");

    let files = collect_tracked_files(&[dir.path().to_path_buf()]).await;
    let relative = relative(dir.path(), &files);

    assert_eq!(relative, ["kept.rs"]);
}

#[cfg(unix)]
#[tokio::test]
async fn tracked_does_not_descend_symlinked_directories() {
    let dir = TempRulesDir::new("tracked-symlink-dir");
    dir.write("real/inner.rs", "");
    dir.write("top.rs", "");
    std::os::unix::fs::symlink(dir.path().join("real"), dir.path().join("link")).unwrap();

    let files = collect_tracked_files(&[dir.path().to_path_buf()]).await;
    let relative = relative(dir.path(), &files);

    assert_eq!(relative, ["real/inner.rs", "top.rs"]);
}

#[cfg(unix)]
#[tokio::test]
async fn tracked_resolves_and_dedups_symlinks_to_files() {
    let dir = TempRulesDir::new("tracked-symlink-file");
    dir.write("real.rs", "");
    std::os::unix::fs::symlink(dir.path().join("real.rs"), dir.path().join("alias.rs")).unwrap();

    let files = collect_tracked_files(&[dir.path().to_path_buf()]).await;

    assert_eq!(relative(dir.path(), &files), ["real.rs"]);
}
