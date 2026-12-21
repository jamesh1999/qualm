use std::env;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::fs;

use crate::lint::Violation;

/// A cache of violation, stored under the XDG cache directory.
#[derive(Debug, Clone)]
pub struct Cache {
    dir: PathBuf,
}

/// A cache entry containing the violations for one file.
#[derive(Debug, Serialize, Deserialize)]
struct Entry {
    file: String,
    violations: Vec<Violation>,
}

impl Cache {
    /// Opens the cache in the `qualm` folder of the XDG cache directory,
    /// which defaults to `~/.cache`, creating it when missing.
    pub async fn open() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Self::open_in(&xdg_cache_dir()?.join("qualm")).await
    }

    /// Opens the cache in `dir`, creating it when missing.
    pub async fn open_in(dir: &Path) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        fs::create_dir_all(dir).await?;
        Ok(Self {
            dir: dir.to_path_buf(),
        })
    }

    /// Returns the cached violations for a `file` under the `system_prompt` and `prompt`,
    /// or `None` when nothing is cached for them or the entry cannot be read.
    pub async fn get(
        &self,
        file: &Path,
        content: &str,
        system_prompt: &str,
        prompt: &str,
    ) -> Option<Vec<Violation>> {
        let path = self.build_entry_path(file, content, system_prompt, prompt);

        let cached = match fs::read_to_string(&path).await {
            Ok(cached) => cached,
            Err(err) => {
                log::debug!("No cached completion at {}: {err}", path.display());
                return None;
            }
        };

        match serde_json::from_str::<Entry>(&cached) {
            Ok(entry) => Some(entry.violations),
            Err(err) => {
                log::warn!(
                    "Discarding unreadable cache entry {}: {err}",
                    path.display()
                );
                None
            }
        }
    }

    /// Caches the `violations` reported for the completion of the `file`
    /// under the `system_prompt` and `prompt`.
    pub async fn set(
        &self,
        file: &Path,
        content: &str,
        system_prompt: &str,
        prompt: &str,
        violations: &[Violation],
    ) {
        let path = self.build_entry_path(file, content, system_prompt, prompt);
        let entry = Entry {
            file: file.display().to_string(),
            violations: violations.to_vec(),
        };

        let cached = match serde_json::to_string(&entry) {
            Ok(cached) => cached,
            Err(err) => {
                log::warn!("Could not serialise the cached violations: {err}");
                return;
            }
        };

        if let Err(err) = fs::write(&path, cached).await {
            log::warn!("Could not write the cache entry {}: {err}", path.display());
        }
    }

    /// The path of the entry caching the completion of the `file` under the
    /// `system_prompt` and `prompt`, named after the hashes of both.
    fn build_entry_path(
        &self,
        file: &Path,
        content: &str,
        system_prompt: &str,
        prompt: &str,
    ) -> PathBuf {
        self.dir.join(format!(
            "{}-{}.json",
            hash(&format!("{}\n{}", file.display(), content)),
            hash(&format!("{system_prompt}\n{prompt}"))
        ))
    }
}

/// Hashes `text` with SHA-256, returning the digest in hexadecimal.
fn hash(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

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
