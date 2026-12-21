use std::env;
use std::path::PathBuf;

// Qualm folder within the XDG directories
const QUALM_DIRECTORY: &str = "qualm";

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
