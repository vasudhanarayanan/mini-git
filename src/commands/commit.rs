use std::path::Path;

use chrono::Utc;

use crate::index::Index;
use crate::objects::{Commit as CommitObj, Object, ObjectStore, Tree, TreeEntry};
use crate::refs::Refs;

pub fn run(git_dir: &Path, message: &str, author: Option<&str>) -> Result<(), String> {
    let store = ObjectStore::new(git_dir);
    let index = Index::load(git_dir)?;
    let refs = Refs::new(git_dir);

    if index.entries.is_empty() {
        return Err("nothing to commit (empty index)".into());
    }

    // Build tree from index
    let tree_entries: Vec<TreeEntry> = index
        .entries
        .values()
        .map(|e| TreeEntry {
            mode: e.mode.clone(),
            name: e.path.clone(),
            hash: e.hash.clone(),
        })
        .collect();

    let tree = Tree::new(tree_entries);
    let tree_hash = store.write_object(&Object::Tree(tree))?;

    // Get parent commit (if any)
    let parent_hashes = match refs.resolve_head()? {
        Some(h) => vec![h],
        None => vec![],
    };

    // Build commit
    let timestamp = Utc::now().timestamp();
    let author_str = author.unwrap_or("User <user@example.com>");
    let full_author = format!("{} {} +0000", author_str, timestamp);

    let commit = CommitObj::new(tree_hash, parent_hashes, full_author, message.to_string());
    let commit_hash = store.write_object(&Object::Commit(commit))?;

    // Update HEAD ref
    let head = refs.head()?;
    if let Some(ref_path) = head.strip_prefix("ref: ") {
        refs.update_ref(ref_path, &commit_hash)?;
    } else {
        refs.set_head(&commit_hash)?;
    }

    let short_hash = &commit_hash[..7];
    println!("[{}] {}", short_hash, message);

    Ok(())
}
