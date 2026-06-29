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
            let space_pos = data[i..].iter().position(|&b| b == b' ')
                .ok_or("invalid tree: no space after mode")?;
            let mode = String::from_utf8(data[i..i + space_pos].to_vec())
                .map_err(|e| format!("invalid mode: {}", e))?;
            i += space_pos + 1;

            // Parse name (until null byte)
            let null_pos = data[i..].iter().position(|&b| b == 0)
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
            let obj_type = if entry.mode == "40000" { "tree" } else { "blob" };
            writeln!(f, "{:0>6} {} {}    {}", entry.mode, obj_type, entry.hash, entry.name)?;
        }
        Ok(())
    }
}
