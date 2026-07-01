use std::fs;
use std::path::Path;

use crate::index::Index;
use crate::objects::{Object, ObjectStore};
use crate::refs::Refs;

pub fn run(repo_path: &Path, git_dir: &Path, target: &str) -> Result<(), String> {
    let store = ObjectStore::new(git_dir);
    let refs = Refs::new(git_dir);

    // Determine if target is a branch or a commit hash
    let ref_path = format!("refs/heads/{}", target);
    let (commit_hash, is_branch) = if let Some(hash) = refs.resolve_ref(&ref_path)? {
        (hash, true)
    } else if store.exists(target) {
        (target.to_string(), false)
    } else {
        return Err(format!("'{}' is not a branch or commit", target));
    };

    // Read the commit's tree
    let commit = match store.read_object(&commit_hash)? {
        Object::Commit(c) => c,
        _ => return Err(format!("{} is not a commit", commit_hash)),
    };

    let tree = match store.read_object(&commit.tree_hash)? {
        Object::Tree(t) => t,
        _ => return Err("invalid tree in commit".into()),
    };

    // Update working directory from tree
    let mut index = Index::new();

    // Remove files tracked by current index that aren't in new tree
    let old_index = Index::load(git_dir)?;
    for path in old_index.entries.keys() {
        let file_path = repo_path.join(path);
        if file_path.exists() && !tree.entries.iter().any(|e| e.name == *path) {
            fs::remove_file(&file_path).ok();
        }
    }

    // Write files from tree
    for entry in &tree.entries {
        let blob = match store.read_object(&entry.hash)? {
            Object::Blob(b) => b,
            _ => continue,
        };

        let file_path = repo_path.join(&entry.name);
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent).ok();
        }
        fs::write(&file_path, &blob.data)
            .map_err(|e| format!("failed to write '{}': {}", entry.name, e))?;

        index.add(entry.name.clone(), entry.hash.clone(), entry.mode.clone());
    }

    index.save(git_dir)?;

    // Update HEAD
    if is_branch {
        refs.set_head(&format!("ref: refs/heads/{}", target))?;
        println!("Switched to branch '{}'", target);
    } else {
        refs.set_head(&commit_hash)?;
        println!("HEAD is now at {}", &commit_hash[..7]);
    }

    Ok(())
}
