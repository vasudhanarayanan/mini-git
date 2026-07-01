use std::collections::BTreeMap;

use crate::index::Index;
use crate::objects::{Commit, Object, ObjectStore, Tree, TreeEntry};
use crate::refs::Refs;

pub enum MergeResult {
    FastForward(String),
    Success(String),
    Conflict(Vec<String>),
}

pub fn merge(
    store: &ObjectStore,
    refs: &Refs,
    index: &mut Index,
    branch_name: &str,
    repo_path: &std::path::Path,
) -> Result<MergeResult, String> {
    let current_hash = refs
        .resolve_head()?
        .ok_or("nothing to merge: HEAD has no commits")?;
    let target_ref = format!("refs/heads/{}", branch_name);
    let target_hash = refs
        .resolve_ref(&target_ref)?
        .ok_or(format!("branch '{}' not found", branch_name))?;

    if current_hash == target_hash {
        return Ok(MergeResult::FastForward(current_hash));
    }

    // Find merge base (simplified: walk back from both until we find a common ancestor)
    let base_hash = find_merge_base(store, &current_hash, &target_hash)?;

    // Fast-forward case: base == current
    if base_hash.as_deref() == Some(current_hash.as_str()) {
        return Ok(MergeResult::FastForward(target_hash));
    }

    // Three-way merge on trees
    let current_commit = read_commit(store, &current_hash)?;
    let target_commit = read_commit(store, &target_hash)?;

    let base_tree = match &base_hash {
        Some(h) => {
            let c = read_commit(store, h)?;
            get_tree_entries(store, &c.tree_hash)?
        }
        None => BTreeMap::new(),
    };

    let current_tree = get_tree_entries(store, &current_commit.tree_hash)?;
    let target_tree = get_tree_entries(store, &target_commit.tree_hash)?;

    let all_paths: Vec<String> = {
        let mut paths: Vec<String> = base_tree
            .keys()
            .chain(current_tree.keys())
            .chain(target_tree.keys())
            .cloned()
            .collect();
        paths.sort();
        paths.dedup();
        paths
    };

    let mut conflicts = Vec::new();
    let mut merged_entries: BTreeMap<String, (String, String)> = BTreeMap::new();

    for path in &all_paths {
        let base = base_tree.get(path).map(|s| s.as_str());
        let ours = current_tree.get(path).map(|s| s.as_str());
        let theirs = target_tree.get(path).map(|s| s.as_str());

        match (base, ours, theirs) {
            // Both same as base — no change
            (_, Some(o), Some(t)) if o == t => {
                merged_entries.insert(path.clone(), (o.to_string(), "100644".to_string()));
            }
            // Only ours changed
            (Some(b), Some(o), Some(t)) if t == b => {
                merged_entries.insert(path.clone(), (o.to_string(), "100644".to_string()));
            }
            // Only theirs changed
            (Some(b), Some(o), Some(t)) if o == b => {
                merged_entries.insert(path.clone(), (t.to_string(), "100644".to_string()));
            }
            // Both changed differently — conflict
            (_, Some(_), Some(_)) => {
                conflicts.push(path.clone());
            }
            // Added only in ours
            (None, Some(o), None) => {
                merged_entries.insert(path.clone(), (o.to_string(), "100644".to_string()));
            }
            // Added only in theirs
            (None, None, Some(t)) => {
                merged_entries.insert(path.clone(), (t.to_string(), "100644".to_string()));
            }
            // Deleted in ours, unchanged in theirs
            (Some(b), None, Some(t)) if t == b => {}
            // Deleted in theirs, unchanged in ours
            (Some(b), Some(o), None) if o == b => {}
            // Deleted in one, changed in other — conflict
            (Some(_), None, Some(_)) | (Some(_), Some(_), None) => {
                conflicts.push(path.clone());
            }
            _ => {}
        }
    }

    if !conflicts.is_empty() {
        return Ok(MergeResult::Conflict(conflicts));
    }

    // Build merged tree and commit
    let tree_entries: Vec<TreeEntry> = merged_entries
        .iter()
        .map(|(path, (hash, mode))| TreeEntry {
            mode: mode.clone(),
            name: path.clone(),
            hash: hash.clone(),
        })
        .collect();

    let tree = Tree::new(tree_entries.clone());
    let tree_hash = store.write_object(&Object::Tree(tree))?;

    // Update index
    for entry in &tree_entries {
        index.add(entry.name.clone(), entry.hash.clone(), entry.mode.clone());
    }
    index.save(repo_path)?;

    Ok(MergeResult::Success(tree_hash))
}

fn read_commit(store: &ObjectStore, hash: &str) -> Result<Commit, String> {
    match store.read_object(hash)? {
        Object::Commit(c) => Ok(c),
        _ => Err(format!("{} is not a commit", hash)),
    }
}

fn get_tree_entries(
    store: &ObjectStore,
    tree_hash: &str,
) -> Result<BTreeMap<String, String>, String> {
    let mut result = BTreeMap::new();
    match store.read_object(tree_hash)? {
        Object::Tree(tree) => {
            for entry in &tree.entries {
                result.insert(entry.name.clone(), entry.hash.clone());
            }
        }
        _ => return Err(format!("{} is not a tree", tree_hash)),
    }
    Ok(result)
}

fn find_merge_base(
    store: &ObjectStore,
    hash1: &str,
    hash2: &str,
) -> Result<Option<String>, String> {
    // Collect all ancestors of hash1
    let mut ancestors1 = std::collections::HashSet::new();
    let mut queue = vec![hash1.to_string()];
    while let Some(h) = queue.pop() {
        if ancestors1.contains(&h) {
            continue;
        }
        ancestors1.insert(h.clone());
        if let Ok(Object::Commit(c)) = store.read_object(&h) {
            for p in &c.parent_hashes {
                queue.push(p.clone());
            }
        }
    }

    // BFS from hash2 until we hit an ancestor of hash1
    let mut queue = vec![hash2.to_string()];
    let mut visited = std::collections::HashSet::new();
    while let Some(h) = queue.pop() {
        if visited.contains(&h) {
            continue;
        }
        if ancestors1.contains(&h) {
            return Ok(Some(h));
        }
        visited.insert(h.clone());
        if let Ok(Object::Commit(c)) = store.read_object(&h) {
            for p in &c.parent_hashes {
                queue.push(p.clone());
            }
        }
    }

    Ok(None)
}
