use std::fs;
use std::path::{Path, PathBuf};

pub struct Refs {
    repo_path: PathBuf,
}

impl Refs {
    pub fn new(repo_path: &Path) -> Self {
        Self {
            repo_path: repo_path.to_path_buf(),
        }
    }

    pub fn head(&self) -> Result<String, String> {
        let head_path = self.repo_path.join("HEAD");
        let content =
            fs::read_to_string(&head_path).map_err(|e| format!("failed to read HEAD: {}", e))?;
        Ok(content.trim().to_string())
    }

    pub fn resolve_head(&self) -> Result<Option<String>, String> {
        let head = self.head()?;
        if let Some(ref_path) = head.strip_prefix("ref: ") {
            self.resolve_ref(ref_path)
        } else {
            Ok(Some(head))
        }
    }

    pub fn resolve_ref(&self, ref_path: &str) -> Result<Option<String>, String> {
        let full_path = self.repo_path.join(ref_path);
        if !full_path.exists() {
            return Ok(None);
        }
        let content = fs::read_to_string(&full_path)
            .map_err(|e| format!("failed to read ref {}: {}", ref_path, e))?;
        Ok(Some(content.trim().to_string()))
    }

    pub fn update_ref(&self, ref_path: &str, hash: &str) -> Result<(), String> {
        let full_path = self.repo_path.join(ref_path);
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("failed to create ref dir: {}", e))?;
        }
        fs::write(&full_path, format!("{}\n", hash))
            .map_err(|e| format!("failed to write ref: {}", e))
    }

    pub fn set_head(&self, content: &str) -> Result<(), String> {
        let head_path = self.repo_path.join("HEAD");
        fs::write(&head_path, format!("{}\n", content))
            .map_err(|e| format!("failed to write HEAD: {}", e))
    }

    pub fn current_branch(&self) -> Result<Option<String>, String> {
        let head = self.head()?;
        if let Some(ref_path) = head.strip_prefix("ref: refs/heads/") {
            Ok(Some(ref_path.to_string()))
        } else {
            Ok(None)
        }
    }

    pub fn list_branches(&self) -> Result<Vec<String>, String> {
        let heads_dir = self.repo_path.join("refs").join("heads");
        if !heads_dir.exists() {
            return Ok(Vec::new());
        }

        let mut branches = Vec::new();
        let entries =
            fs::read_dir(&heads_dir).map_err(|e| format!("failed to read refs/heads: {}", e))?;

        for entry in entries {
            let entry = entry.map_err(|e| format!("read dir error: {}", e))?;
            if let Some(name) = entry.file_name().to_str() {
                branches.push(name.to_string());
            }
        }

        branches.sort();
        Ok(branches)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A repo with HEAD pointing at refs/heads/main (as `init` leaves it).
    fn fresh_repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("refs").join("heads")).unwrap();
        fs::write(dir.path().join("HEAD"), "ref: refs/heads/main\n").unwrap();
        dir
    }

    #[test]
    fn head_of_fresh_repo_is_symbolic_and_unresolved() {
        let dir = fresh_repo();
        let refs = Refs::new(dir.path());
        assert_eq!(refs.head().unwrap(), "ref: refs/heads/main");
        // No commit yet, so the branch ref does not resolve.
        assert_eq!(refs.resolve_head().unwrap(), None);
        assert_eq!(refs.current_branch().unwrap().as_deref(), Some("main"));
    }

    #[test]
    fn update_ref_then_resolve_head_follows_the_symref() {
        let dir = fresh_repo();
        let refs = Refs::new(dir.path());
        refs.update_ref("refs/heads/main", "abc123").unwrap();
        assert_eq!(refs.resolve_head().unwrap().as_deref(), Some("abc123"));
    }

    #[test]
    fn detached_head_resolves_to_itself() {
        let dir = fresh_repo();
        let refs = Refs::new(dir.path());
        refs.set_head("deadbeef").unwrap();
        assert_eq!(refs.resolve_head().unwrap().as_deref(), Some("deadbeef"));
        // A detached HEAD is on no branch.
        assert_eq!(refs.current_branch().unwrap(), None);
    }

    #[test]
    fn list_branches_is_sorted() {
        let dir = fresh_repo();
        let refs = Refs::new(dir.path());
        refs.update_ref("refs/heads/zebra", "h").unwrap();
        refs.update_ref("refs/heads/apple", "h").unwrap();
        assert_eq!(refs.list_branches().unwrap(), vec!["apple", "zebra"]);
    }

    #[test]
    fn resolving_a_missing_ref_is_none_not_error() {
        let dir = fresh_repo();
        let refs = Refs::new(dir.path());
        assert_eq!(refs.resolve_ref("refs/heads/nope").unwrap(), None);
    }
}
