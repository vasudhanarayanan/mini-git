use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct TreeEntry {
    pub mode: String,
    pub name: String,
    pub hash: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tree {
    pub entries: Vec<TreeEntry>,
}

impl Tree {
    pub fn new(entries: Vec<TreeEntry>) -> Self {
        Self { entries }
    }

    pub fn serialize(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        for entry in &self.entries {
            buf.extend_from_slice(entry.mode.as_bytes());
            buf.push(b' ');
            buf.extend_from_slice(entry.name.as_bytes());
            buf.push(0);
            buf.extend_from_slice(&hex::decode(&entry.hash).unwrap());
        }
        buf
    }

    pub fn deserialize(data: &[u8]) -> Result<Self, String> {
        let mut entries = Vec::new();
        let mut i = 0;

        while i < data.len() {
            // Parse mode (until space)
            let space_pos = data[i..]
                .iter()
                .position(|&b| b == b' ')
                .ok_or("invalid tree: no space after mode")?;
            let mode = String::from_utf8(data[i..i + space_pos].to_vec())
                .map_err(|e| format!("invalid mode: {}", e))?;
            i += space_pos + 1;

            // Parse name (until null byte)
            let null_pos = data[i..]
                .iter()
                .position(|&b| b == 0)
                .ok_or("invalid tree: no null after name")?;
            let name = String::from_utf8(data[i..i + null_pos].to_vec())
                .map_err(|e| format!("invalid name: {}", e))?;
            i += null_pos + 1;

            // Parse hash (20 bytes raw SHA-1)
            if i + 20 > data.len() {
                return Err("invalid tree: truncated hash".into());
            }
            let hash = hex::encode(&data[i..i + 20]);
            i += 20;

            entries.push(TreeEntry { mode, name, hash });
        }

        Ok(Self { entries })
    }
}

impl fmt::Display for Tree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for entry in &self.entries {
            let obj_type = if entry.mode == "40000" {
                "tree"
            } else {
                "blob"
            };
            writeln!(
                f,
                "{:0>6} {} {}    {}",
                entry.mode, obj_type, entry.hash, entry.name
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_tree() -> Tree {
        Tree::new(vec![
            TreeEntry {
                mode: "100644".into(),
                name: "README.md".into(),
                hash: "ce013625030ba8dba906f756967f9e9ca394464a".into(),
            },
            TreeEntry {
                mode: "40000".into(),
                name: "src".into(),
                hash: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
            },
        ])
    }

    #[test]
    fn serialize_then_deserialize_roundtrips() {
        let tree = sample_tree();
        let bytes = tree.serialize();
        let parsed = Tree::deserialize(&bytes).unwrap();
        assert_eq!(parsed, tree);
    }

    #[test]
    fn empty_tree_roundtrips() {
        let tree = Tree::new(vec![]);
        let parsed = Tree::deserialize(&tree.serialize()).unwrap();
        assert!(parsed.entries.is_empty());
    }

    #[test]
    fn serialized_hash_is_raw_20_bytes() {
        // "mode name\0" + 20 raw bytes of SHA-1 per entry.
        let tree = Tree::new(vec![TreeEntry {
            mode: "100644".into(),
            name: "f".into(),
            hash: "ce013625030ba8dba906f756967f9e9ca394464a".into(),
        }]);
        let bytes = tree.serialize();
        // "100644 f\0" is 9 bytes, followed by 20 raw hash bytes = 29.
        assert_eq!(bytes.len(), 9 + 20);
    }

    #[test]
    fn truncated_hash_is_rejected() {
        // Valid prefix "100644 f\0" but only 3 hash bytes instead of 20.
        let mut bytes = b"100644 f\0".to_vec();
        bytes.extend_from_slice(&[0u8; 3]);
        assert!(Tree::deserialize(&bytes).is_err());
    }

    #[test]
    fn display_labels_trees_and_blobs() {
        let out = sample_tree().to_string();
        assert!(out.contains("blob"));
        assert!(out.contains("tree"));
        assert!(out.contains("README.md"));
    }
}
