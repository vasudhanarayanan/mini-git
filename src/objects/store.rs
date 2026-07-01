use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use sha1::{Digest, Sha1};

use super::Object;

pub struct ObjectStore {
    objects_dir: PathBuf,
}

impl ObjectStore {
    pub fn new(repo_path: &Path) -> Self {
        Self {
            objects_dir: repo_path.join("objects"),
        }
    }

    pub fn hash_object(&self, obj: &Object) -> String {
        let content = obj.serialize();
        let header = format!("{} {}\0", obj.type_str(), content.len());

        let mut hasher = Sha1::new();
        hasher.update(header.as_bytes());
        hasher.update(&content);
        hex::encode(hasher.finalize())
    }

    pub fn write_object(&self, obj: &Object) -> Result<String, String> {
        let content = obj.serialize();
        let header = format!("{} {}\0", obj.type_str(), content.len());

        let mut full_content = header.into_bytes();
        full_content.extend_from_slice(&content);

        let mut hasher = Sha1::new();
        hasher.update(&full_content);
        let hash = hex::encode(hasher.finalize());

        let dir = self.objects_dir.join(&hash[..2]);
        let file = dir.join(&hash[2..]);

        if file.exists() {
            return Ok(hash);
        }

        fs::create_dir_all(&dir).map_err(|e| format!("failed to create object dir: {}", e))?;

        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(&full_content)
            .map_err(|e| format!("compression error: {}", e))?;
        let compressed = encoder
            .finish()
            .map_err(|e| format!("compression error: {}", e))?;

        fs::write(&file, compressed).map_err(|e| format!("write error: {}", e))?;

        Ok(hash)
    }

    pub fn read_object(&self, hash: &str) -> Result<Object, String> {
        if hash.len() < 4 {
            return Err("hash too short".into());
        }

        let dir = self.objects_dir.join(&hash[..2]);
        let file = dir.join(&hash[2..]);

        if !file.exists() {
            return Err(format!("object not found: {}", hash));
        }

        let compressed = fs::read(&file).map_err(|e| format!("read error: {}", e))?;

        let mut decoder = ZlibDecoder::new(&compressed[..]);
        let mut decompressed = Vec::new();
        decoder
            .read_to_end(&mut decompressed)
            .map_err(|e| format!("decompression error: {}", e))?;

        // Parse header: "type size\0content"
        let null_pos = decompressed
            .iter()
            .position(|&b| b == 0)
            .ok_or("invalid object: no null byte in header")?;

        let header = String::from_utf8(decompressed[..null_pos].to_vec())
            .map_err(|e| format!("invalid header: {}", e))?;

        let (type_str, _size_str) = header.split_once(' ').ok_or("invalid header format")?;

        let content = &decompressed[null_pos + 1..];
        Object::deserialize(type_str, content)
    }

    pub fn exists(&self, hash: &str) -> bool {
        if hash.len() < 4 {
            return false;
        }
        self.objects_dir.join(&hash[..2]).join(&hash[2..]).exists()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objects::{Blob, Commit, Tree, TreeEntry};

    fn blob(content: &str) -> Object {
        Object::Blob(Blob::new(content.as_bytes().to_vec()))
    }

    #[test]
    fn blob_hash_matches_real_git() {
        // Real Git hashes "hello\n" (with the "blob 6\0" header) to this SHA-1.
        // Matching it proves our object framing is byte-for-byte compatible.
        let store = ObjectStore::new(std::path::Path::new("/unused"));
        assert_eq!(
            store.hash_object(&blob("hello\n")),
            "ce013625030ba8dba906f756967f9e9ca394464a"
        );
    }

    #[test]
    fn write_then_read_roundtrips_a_blob() {
        let dir = tempfile::tempdir().unwrap();
        let store = ObjectStore::new(dir.path());

        let obj = blob("some file contents\n");
        let hash = store.write_object(&obj).unwrap();

        assert!(store.exists(&hash));
        assert_eq!(store.read_object(&hash).unwrap(), obj);
    }

    #[test]
    fn write_is_content_addressed_and_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let store = ObjectStore::new(dir.path());

        let h1 = store.write_object(&blob("dup")).unwrap();
        let h2 = store.write_object(&blob("dup")).unwrap();
        assert_eq!(h1, h2, "identical content must hash identically");

        // Different content must produce a different hash.
        let h3 = store.write_object(&blob("other")).unwrap();
        assert_ne!(h1, h3);
    }

    #[test]
    fn objects_are_stored_in_git_style_sharded_dirs() {
        let dir = tempfile::tempdir().unwrap();
        let store = ObjectStore::new(dir.path());
        let hash = store.write_object(&blob("shard me")).unwrap();

        let path = dir.path().join("objects").join(&hash[..2]).join(&hash[2..]);
        assert!(path.exists(), "object should live at objects/<xx>/<rest>");
    }

    #[test]
    fn tree_and_commit_survive_a_store_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let store = ObjectStore::new(dir.path());

        let tree = Object::Tree(Tree::new(vec![TreeEntry {
            mode: "100644".into(),
            name: "file.txt".into(),
            hash: "ce013625030ba8dba906f756967f9e9ca394464a".into(),
        }]));
        let tree_hash = store.write_object(&tree).unwrap();
        assert_eq!(store.read_object(&tree_hash).unwrap(), tree);

        let commit = Object::Commit(Commit::new(
            tree_hash,
            vec![],
            "Ada <ada@example.com> 0 +0000".into(),
            "initial commit".into(),
        ));
        let commit_hash = store.write_object(&commit).unwrap();
        assert_eq!(store.read_object(&commit_hash).unwrap(), commit);
    }

    #[test]
    fn reading_missing_object_errors() {
        let dir = tempfile::tempdir().unwrap();
        let store = ObjectStore::new(dir.path());
        assert!(
            store
                .read_object("deadbeefdeadbeefdeadbeefdeadbeefdeadbeef")
                .is_err()
        );
    }

    #[test]
    fn short_hashes_are_rejected() {
        let store = ObjectStore::new(std::path::Path::new("/unused"));
        assert!(store.read_object("abc").is_err());
        assert!(!store.exists("abc"));
    }
}
