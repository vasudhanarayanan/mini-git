use std::path::Path;

use crate::objects::{Object, ObjectStore};

pub fn run(git_dir: &Path, hash: &str) -> Result<(), String> {
    let store = ObjectStore::new(git_dir);
    let obj = store.read_object(hash)?;

    match &obj {
        Object::Blob(blob) => {
            print!("{}", String::from_utf8_lossy(&blob.data));
        }
        Object::Tree(tree) => {
            print!("{}", tree);
        }
        Object::Commit(commit) => {
            print!("{}", commit);
        }
    }

    Ok(())
}
