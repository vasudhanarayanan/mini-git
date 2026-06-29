use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::objects::{Blob, Object, ObjectStore};
use crate::index::Index;
use crate::refs::Refs;

pub fn run(repo_path: &Path, git_dir: &Path) -> Result<(), String> {
    let refs = Refs::new(git_dir);
    let index = Index::load(git_dir)?;
    let store = ObjectStore::new(git_dir);

    // Print current branch
    match refs.current_branch()? {
        Some(branch) => println!("On branch {}", branch),
        None => println!("HEAD detached"),
    }
    println!();

    // Collect working directory files
    let mut working_files = BTreeSet::new();
    collect_files(repo_path, repo_path, &mut working_files)?;

    // Categorize changes
    let mut staged_new: Vec<String> = Vec::new();
    let mut staged_modified: Vec<String> = Vec::new();
    let mut not_staged: Vec<String> = Vec::new();
    let mut untracked: Vec<String> = Vec::new();
    let mut deleted: Vec<String> = Vec::new();

    // Check index entries against working directory
    for (path, entry) in &index.entries {
        let file_path = repo_path.join(path);
        if !file_path.exists() {
            deleted.push(path.clone());
            continue;
        }

        let content = fs::read(&file_path).unwrap_or_default();
        let blob = Blob::new(content);
        let current_hash = store.hash_object(&Object::Blob(blob));

        if current_hash != entry.hash {
            not_staged.push(path.clone());
        }
    }

    // Check for untracked files
    for path in &working_files {
        if !index.entries.contains_key(path) {
            untracked.push(path.clone());
        }
    }

    // Check staged vs last commit
    if let Some(head_hash) = refs.resolve_head()? {
        if let Ok(Object::Commit(commit)) = store.read_object(&head_hash) {
            if let Ok(Object::Tree(tree)) = store.read_object(&commit.tree_hash) {
                let committed: BTreeSet<String> = tree.entries.iter()
                    .map(|e| e.name.clone())
                    .collect();

                for (path, entry) in &index.entries {
                    if !committed.contains(path) {
                        staged_new.push(path.clone());
                    } else {
                        let tree_entry = tree.entries.iter().find(|e| e.name == *path).unwrap();
                        if tree_entry.hash != entry.hash {
                            staged_modified.push(path.clone());
                        }
                    }
                }
            }
        }
    } else {
        // No commits yet — everything in index is "new"
        for path in index.entries.keys() {
            staged_new.push(path.clone());
        }
    }

    if !staged_new.is_empty() || !staged_modified.is_empty() {
        println!("Changes to be committed:");
        for path in &staged_new {
            println!("  \x1b[32mnew file:   {}\x1b[0m", path);
        }
        for path in &staged_modified {
            println!("  \x1b[32mmodified:   {}\x1b[0m", path);
        }
        println!();
    }

    if !not_staged.is_empty() || !deleted.is_empty() {
        println!("Changes not staged for commit:");
        for path in &not_staged {
            println!("  \x1b[31mmodified:   {}\x1b[0m", path);
        }
        for path in &deleted {
            println!("  \x1b[31mdeleted:    {}\x1b[0m", path);
        }
        println!();
    }

    if !untracked.is_empty() {
        println!("Untracked files:");
        for path in &untracked {
            println!("  \x1b[31m{}\x1b[0m", path);
        }
        println!();
    }

    if staged_new.is_empty() && staged_modified.is_empty() && not_staged.is_empty()
        && untracked.is_empty() && deleted.is_empty() {
        println!("nothing to commit, working tree clean");
    }

    Ok(())
}

fn collect_files(root: &Path, dir: &Path, files: &mut BTreeSet<String>) -> Result<(), String> {
    let entries = fs::read_dir(dir)
        .map_err(|e| format!("failed to read directory: {}", e))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("dir entry error: {}", e))?;
        let path = entry.path();
        let name = path.file_name().unwrap_or_default();

        if name == ".mini-git" || name == ".git" || name == "target" {
            continue;
        }

        if path.is_dir() {
            collect_files(root, &path, files)?;
        } else {
            let relative = path.strip_prefix(root)
                .map_err(|_| "path error")?
                .to_string_lossy()
                .to_string();
            files.insert(relative);
        }
    }

    Ok(())
}
