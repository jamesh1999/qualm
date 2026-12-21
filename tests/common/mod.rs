use std::fs;
use std::path::{Path, PathBuf};

pub struct TempRulesDir(pub PathBuf);

impl TempRulesDir {
    pub fn new(label: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("qualm-rules-test-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TempRulesDir(dir)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    #[allow(dead_code)]
    pub fn write(&self, relative: &str, content: &str) {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
}

impl Drop for TempRulesDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
