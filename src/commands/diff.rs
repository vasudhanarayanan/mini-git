use std::fs;
use std::path::Path;

use crate::diff::format_diff;
use crate::index::Index;
use crate::objects::{Blob, Object, ObjectStore};

pub fn run(repo_path: &Path, git_dir: &Path) -> Result<(), String> {
    let store = ObjectStore::new(git_dir);
    let index = Index::load(git_dir)?;

    let mut has_diff = false;

    for (path, entry) in &index.entries {
        let file_path = repo_path.join(path);
        if !file_path.exists() {
            println!("diff --mini-git a/{} b/{}", path, path);
            println!("deleted file");
            println!();
            has_diff = true;
            continue;
        }

        let working_content = fs::read(&file_path).unwrap_or_default();
        let working_blob = Blob::new(working_content.clone());
        let working_hash = store.hash_object(&Object::Blob(working_blob));

        if working_hash != entry.hash {
            let old_content = match store.read_object(&entry.hash)? {
                Object::Blob(b) => String::from_utf8_lossy(&b.data).to_string(),
                _ => String::new(),
            };
            let new_content = String::from_utf8_lossy(&working_content).to_string();

            print!("{}", format_diff(path, &old_content, &new_content));
            has_diff = true;
        }
    }

    if !has_diff {
        println!("no changes");
    }

    Ok(())
}
