use std::path::Path;

use crate::objects::{Object, ObjectStore};
use crate::refs::Refs;

pub fn run(git_dir: &Path) -> Result<(), String> {
    let store = ObjectStore::new(git_dir);
    let refs = Refs::new(git_dir);

    let mut current = refs.resolve_head()?;

    while let Some(hash) = current {
        let obj = store.read_object(&hash)?;
        match obj {
            Object::Commit(commit) => {
                println!("\x1b[33mcommit {}\x1b[0m", hash);
                println!("Author: {}", commit.author);
                println!();
                for line in commit.message.lines() {
                    println!("    {}", line);
                }
                println!();

                current = commit.parent_hashes.first().cloned();
            }
            _ => return Err(format!("{} is not a commit", hash)),
        }
    }

    Ok(())
}
