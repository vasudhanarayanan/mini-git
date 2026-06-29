use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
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
        encoder.write_all(&full_content).map_err(|e| format!("compression error: {}", e))?;
        let compressed = encoder.finish().map_err(|e| format!("compression error: {}", e))?;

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
        decoder.read_to_end(&mut decompressed).map_err(|e| format!("decompression error: {}", e))?;

        // Parse header: "type size\0content"
        let null_pos = decompressed.iter().position(|&b| b == 0)
            .ok_or("invalid object: no null byte in header")?;

        let header = String::from_utf8(decompressed[..null_pos].to_vec())
            .map_err(|e| format!("invalid header: {}", e))?;

        let (type_str, _size_str) = header.split_once(' ')
            .ok_or("invalid header format")?;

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
