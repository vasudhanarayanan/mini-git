use std::fs;
use std::path::Path;

use crate::index::Index;
use crate::objects::{Blob, Object, ObjectStore};

pub fn run(repo_path: &Path, git_dir: &Path, paths: &[String]) -> Result<(), String> {
    let store = ObjectStore::new(git_dir);
    let mut index = Index::load(git_dir)?;

    for path_str in paths {
        let file_path = repo_path.join(path_str);
        if !file_path.exists() {
            return Err(format!("pathspec '{}' did not match any files", path_str));
        }

        if file_path.is_dir() {
            add_directory(&store, &mut index, repo_path, &file_path)?;
        } else {
            add_file(&store, &mut index, repo_path, &file_path)?;
        }
    }

    index.save(git_dir)?;
    Ok(())
}

fn add_file(
    store: &ObjectStore,
    index: &mut Index,
    repo_root: &Path,
    file_path: &Path,
) -> Result<(), String> {
    let content = fs::read(file_path)
        .map_err(|e| format!("failed to read '{}': {}", file_path.display(), e))?;

    let blob = Blob::new(content);
    let hash = store.write_object(&Object::Blob(blob))?;

    let relative = file_path
        .strip_prefix(repo_root)
        .map_err(|_| "failed to compute relative path")?
        .to_string_lossy()
        .to_string();

    index.add(relative, hash, "100644".to_string());
    Ok(())
}

fn add_directory(
    store: &ObjectStore,
    index: &mut Index,
    repo_root: &Path,
    dir: &Path,
) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("failed to read directory: {}", e))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("dir entry error: {}", e))?;
        let path = entry.path();

        // Skip .mini-git directory
        if path.file_name().map(|n| n == ".mini-git").unwrap_or(false) {
            continue;
        }

        if path.is_dir() {
            add_directory(store, index, repo_root, &path)?;
        } else {
            add_file(store, index, repo_root, &path)?;
        }
    }

    Ok(())
}
