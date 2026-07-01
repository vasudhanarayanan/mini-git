use std::path::Path;

use chrono::Utc;

use crate::index::Index;
use crate::merge::{MergeResult, merge as do_merge};
use crate::objects::{Commit as CommitObj, Object, ObjectStore};
use crate::refs::Refs;

pub fn run(
    repo_path: &Path,
    git_dir: &Path,
    branch: &str,
    author: Option<&str>,
) -> Result<(), String> {
    let store = ObjectStore::new(git_dir);
    let refs = Refs::new(git_dir);
    let mut index = Index::load(git_dir)?;

    let result = do_merge(&store, &refs, &mut index, branch, git_dir)?;

    match result {
        MergeResult::FastForward(hash) => {
            // Update current branch to target
            let head = refs.head()?;
            if let Some(ref_path) = head.strip_prefix("ref: ") {
                refs.update_ref(ref_path, &hash)?;
            } else {
                refs.set_head(&hash)?;
            }

            // Checkout the tree
            crate::commands::checkout::run(repo_path, git_dir, &hash)?;
            println!("Fast-forward merge to {}", &hash[..7]);
            Ok(())
        }
        MergeResult::Success(tree_hash) => {
            // Create merge commit
            let current_hash = refs.resolve_head()?.unwrap();
            let target_ref = format!("refs/heads/{}", branch);
            let target_hash = refs.resolve_ref(&target_ref)?.unwrap();

            let timestamp = Utc::now().timestamp();
            let author_str = author.unwrap_or("User <user@example.com>");
            let full_author = format!("{} {} +0000", author_str, timestamp);

            let message = format!("Merge branch '{}'", branch);
            let commit = CommitObj::new(
                tree_hash,
                vec![current_hash, target_hash],
                full_author,
                message.clone(),
            );
            let commit_hash = store.write_object(&Object::Commit(commit))?;

            let head = refs.head()?;
            if let Some(ref_path) = head.strip_prefix("ref: ") {
                refs.update_ref(ref_path, &commit_hash)?;
            }

            println!("Merge made: {}", &commit_hash[..7]);
            Ok(())
        }
        MergeResult::Conflict(paths) => {
            println!("CONFLICT in {} file(s):", paths.len());
            for path in &paths {
                println!("  {}", path);
            }
            println!("Automatic merge failed; fix conflicts and commit.");
            Err("merge conflict".into())
        }
    }
}
