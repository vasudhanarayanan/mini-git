use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct IndexEntry {
    pub path: String,
    pub hash: String,
    pub mode: String,
}

#[derive(Debug, Clone)]
pub struct Index {
    pub entries: BTreeMap<String, IndexEntry>,
}

impl Index {
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }

    pub fn load(repo_path: &Path) -> Result<Self, String> {
        let index_path = repo_path.join("index");
        if !index_path.exists() {
            return Ok(Self::new());
        }

        let content = fs::read_to_string(&index_path)
            .map_err(|e| format!("failed to read index: {}", e))?;

        let mut entries = BTreeMap::new();
        for line in content.lines() {
            if line.is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.splitn(3, ' ').collect();
            if parts.len() != 3 {
                return Err(format!("invalid index entry: {}", line));
            }
            let mode = parts[0].to_string();
            let hash = parts[1].to_string();
            let path = parts[2].to_string();
            entries.insert(path.clone(), IndexEntry { path, hash, mode });
        }

        Ok(Self { entries })
    }

    pub fn save(&self, repo_path: &Path) -> Result<(), String> {
        let index_path = repo_path.join("index");
        let mut content = String::new();
        for entry in self.entries.values() {
            content.push_str(&format!("{} {} {}\n", entry.mode, entry.hash, entry.path));
        }
        fs::write(&index_path, content)
            .map_err(|e| format!("failed to write index: {}", e))
    }

    pub fn add(&mut self, path: String, hash: String, mode: String) {
        self.entries.insert(path.clone(), IndexEntry { path, hash, mode });
    }

    #[allow(dead_code)]
    pub fn remove(&mut self, path: &str) {
        self.entries.remove(path);
    }
}
