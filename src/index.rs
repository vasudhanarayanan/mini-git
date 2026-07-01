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

impl Default for Index {
    fn default() -> Self {
        Self::new()
    }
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

        let content =
            fs::read_to_string(&index_path).map_err(|e| format!("failed to read index: {}", e))?;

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
        fs::write(&index_path, content).map_err(|e| format!("failed to write index: {}", e))
    }

    pub fn add(&mut self, path: String, hash: String, mode: String) {
        self.entries
            .insert(path.clone(), IndexEntry { path, hash, mode });
    }

    #[allow(dead_code)]
    pub fn remove(&mut self, path: &str) {
        self.entries.remove(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loading_without_an_index_file_yields_empty() {
        let dir = tempfile::tempdir().unwrap();
        let index = Index::load(dir.path()).unwrap();
        assert!(index.entries.is_empty());
    }

    #[test]
    fn save_then_load_roundtrips_entries() {
        let dir = tempfile::tempdir().unwrap();

        let mut index = Index::new();
        index.add("b.txt".into(), "hash_b".into(), "100644".into());
        index.add("a.txt".into(), "hash_a".into(), "100644".into());
        index.save(dir.path()).unwrap();

        let loaded = Index::load(dir.path()).unwrap();
        assert_eq!(loaded.entries.len(), 2);
        assert_eq!(loaded.entries["a.txt"].hash, "hash_a");
        assert_eq!(loaded.entries["b.txt"].mode, "100644");
    }

    #[test]
    fn entries_are_kept_sorted_by_path() {
        // BTreeMap ordering mirrors Git's canonical index ordering.
        let mut index = Index::new();
        index.add("zebra".into(), "h".into(), "100644".into());
        index.add("apple".into(), "h".into(), "100644".into());
        index.add("mango".into(), "h".into(), "100644".into());

        let paths: Vec<&String> = index.entries.keys().collect();
        assert_eq!(paths, vec!["apple", "mango", "zebra"]);
    }

    #[test]
    fn adding_same_path_twice_overwrites() {
        let mut index = Index::new();
        index.add("f".into(), "old".into(), "100644".into());
        index.add("f".into(), "new".into(), "100644".into());
        assert_eq!(index.entries.len(), 1);
        assert_eq!(index.entries["f"].hash, "new");
    }

    #[test]
    fn paths_with_spaces_survive_a_roundtrip() {
        // The index format splits on the first two spaces only, so the path
        // (which may contain spaces) must be preserved intact.
        let dir = tempfile::tempdir().unwrap();
        let mut index = Index::new();
        index.add("dir/my file.txt".into(), "abc123".into(), "100644".into());
        index.save(dir.path()).unwrap();

        let loaded = Index::load(dir.path()).unwrap();
        assert_eq!(loaded.entries["dir/my file.txt"].hash, "abc123");
    }

    #[test]
    fn remove_deletes_an_entry() {
        let mut index = Index::new();
        index.add("f".into(), "h".into(), "100644".into());
        index.remove("f");
        assert!(index.entries.is_empty());
    }
}
