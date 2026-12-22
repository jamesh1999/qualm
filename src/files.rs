use ignore::WalkBuilder;
use std::collections::HashSet;
use std::env;
use std::path::PathBuf;
use tokio::fs;

const GIT_DIRECTORY: &str = ".git";
const PROJECT_QUALM_DIRECTORY: &str = ".qualm";
const QUALM_DIRECTORY: &str = "qualm";
const QUALMIGNORE_FILE: &str = ".qualmignore";

/// Resolves the XDG cache directory, falling back to `~/.cache` when
/// `XDG_CACHE_HOME` is unset.
fn xdg_cache_dir() -> Result<PathBuf, Box<dyn std::error::Error + Send + Sync>> {
    if let Ok(dir) = env::var("XDG_CACHE_HOME")
        && !dir.is_empty()
    {
        return Ok(PathBuf::from(dir));
    }

    let home = env::var("HOME").map_err(|_| "neither `XDG_CACHE_HOME` nor `HOME` is set")?;
    Ok(PathBuf::from(home).join(".cache"))
}

pub fn cache_dir() -> Result<PathBuf, Box<dyn std::error::Error + Send + Sync>> {
    return Ok(xdg_cache_dir()?.join(QUALM_DIRECTORY));
}

/// Resolves the XDG configuration directory, falling back to `~/.config` when
/// `XDG_CONFIG_HOME` is unset.
fn xdg_config_dir() -> Result<PathBuf, Box<dyn std::error::Error + Send + Sync>> {
    if let Ok(dir) = env::var("XDG_CONFIG_HOME")
        && !dir.is_empty()
    {
        return Ok(PathBuf::from(dir));
    }

    let home = env::var("HOME").map_err(|_| "neither `XDG_CONFIG_HOME` nor `HOME` is set")?;
    Ok(PathBuf::from(home).join(".config"))
}

pub fn config_dir() -> Result<PathBuf, Box<dyn std::error::Error + Send + Sync>> {
    return Ok(xdg_config_dir()?.join(QUALM_DIRECTORY));
}

/// Resolves the root of the Git repository containing the current directory
/// by walking up until a `.git` folder is found.
///
/// It falls back to the current directory when not inside a repository.
pub fn repo_root() -> PathBuf {
    let root = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

    let mut candidate = root.clone();
    while !candidate.join(GIT_DIRECTORY).is_dir() {
        match candidate.parent() {
            Some(parent) => candidate = parent.to_path_buf(),
            None => return root,
        }
    }

    candidate
}

pub fn project_rules_dir() -> PathBuf {
    repo_root().join(PROJECT_QUALM_DIRECTORY).join("rules")
}

/// Recursively collects every file under the given directories,
/// following symlinks.
pub async fn collect_all_files(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = paths.to_vec();
    let mut visited = HashSet::new();

    while let Some(path) = stack.pop() {
        let canonical = match fs::canonicalize(&path).await {
            Ok(path) => path,
            Err(err) => {
                log::warn!("Failed to read {}: {err}", path.display());
                continue;
            }
        };

        let file_type = match fs::metadata(&canonical).await {
            Ok(metadata) => metadata.file_type(),
            Err(err) => {
                log::warn!("Failed to read {}: {err}", canonical.display());
                continue;
            }
        };

        if file_type.is_dir() {
            if !visited.insert(canonical.clone()) {
                continue;
            }

            let mut entries = match fs::read_dir(&canonical).await {
                Ok(entries) => entries,
                Err(err) => {
                    log::warn!(
                        "Failed to read the directory {}: {err}",
                        canonical.display()
                    );
                    continue;
                }
            };

            loop {
                match entries.next_entry().await {
                    Ok(Some(entry)) => stack.push(entry.path()),
                    Ok(None) => break,
                    Err(err) => {
                        log::warn!(
                            "Failed to read the directory {}: {err}",
                            canonical.display()
                        );
                        break;
                    }
                };
            }
        } else if file_type.is_file() {
            found.push(canonical);
        }
    }

    found.sort();
    found.dedup();
    found
}

/// Recursively collects tracked files under the given directories.
///
/// This respects `.qualmignore` and also `.gitignore` when in a Git repository.
/// Symlinks are resolved to the filesystem objects they point to, though
/// symlinked directories are not descended into, as with Git.
pub async fn collect_tracked_files(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut builder = WalkBuilder::empty();
    builder
        .require_git(true)
        .add_custom_ignore_filename(QUALMIGNORE_FILE);

    for path in paths {
        builder.add(path);
    }

    let mut found = Vec::new();
    for entry in builder.build() {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                log::warn!("Failed to search the given directories: {err}");
                continue;
            }
        };

        let path = entry.into_path();
        let canonical = match fs::canonicalize(&path).await {
            Ok(path) => path,
            Err(err) => {
                log::warn!("Failed to read {}: {err}", path.display());
                continue;
            }
        };

        let file_type = match fs::metadata(&canonical).await {
            Ok(metadata) => metadata.file_type(),
            Err(err) => {
                log::warn!("Failed to read {}: {err}", canonical.display());
                continue;
            }
        };

        if file_type.is_file() {
            found.push(canonical);
        }
    }

    found.sort();
    found.dedup();
    found
}
