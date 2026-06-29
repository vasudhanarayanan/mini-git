use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Commit {
    pub tree_hash: String,
    pub parent_hashes: Vec<String>,
    pub author: String,
    pub committer: String,
    pub message: String,
}

impl Commit {
    pub fn new(
        tree_hash: String,
        parent_hashes: Vec<String>,
        author: String,
        message: String,
    ) -> Self {
        Self {
            tree_hash,
            parent_hashes: parent_hashes,
            committer: author.clone(),
            author,
            message,
        }
    }

    pub fn serialize(&self) -> Vec<u8> {
        let mut s = String::new();
        s.push_str(&format!("tree {}\n", self.tree_hash));
        for parent in &self.parent_hashes {
            s.push_str(&format!("parent {}\n", parent));
        }
        s.push_str(&format!("author {}\n", self.author));
        s.push_str(&format!("committer {}\n", self.committer));
        s.push('\n');
        s.push_str(&self.message);
        s.into_bytes()
    }

    pub fn deserialize(data: &[u8]) -> Result<Self, String> {
        let text = String::from_utf8(data.to_vec())
            .map_err(|e| format!("invalid commit: {}", e))?;

        let mut tree_hash = String::new();
        let mut parent_hashes = Vec::new();
        let mut author = String::new();
        let mut committer = String::new();

        let (headers, message) = text.split_once("\n\n")
            .ok_or("invalid commit: no message separator")?;

        for line in headers.lines() {
            if let Some(hash) = line.strip_prefix("tree ") {
                tree_hash = hash.to_string();
            } else if let Some(hash) = line.strip_prefix("parent ") {
                parent_hashes.push(hash.to_string());
            } else if let Some(a) = line.strip_prefix("author ") {
                author = a.to_string();
            } else if let Some(c) = line.strip_prefix("committer ") {
                committer = c.to_string();
            }
        }

        if tree_hash.is_empty() {
            return Err("invalid commit: no tree".into());
        }

        Ok(Self {
            tree_hash,
            parent_hashes,
            author,
            committer,
            message: message.to_string(),
        })
    }
}

impl fmt::Display for Commit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "tree {}", self.tree_hash)?;
        for parent in &self.parent_hashes {
            writeln!(f, "parent {}", parent)?;
        }
        writeln!(f, "author {}", self.author)?;
        writeln!(f, "committer {}", self.committer)?;
        writeln!(f)?;
        write!(f, "{}", self.message)?;
        Ok(())
    }
}
