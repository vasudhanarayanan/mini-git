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
            parent_hashes,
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
        let text =
            String::from_utf8(data.to_vec()).map_err(|e| format!("invalid commit: {}", e))?;

        let mut tree_hash = String::new();
        let mut parent_hashes = Vec::new();
        let mut author = String::new();
        let mut committer = String::new();

        let (headers, message) = text
            .split_once("\n\n")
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_defaults_committer_to_author() {
        let c = Commit::new(
            "tree_hash".into(),
            vec![],
            "Ada <ada@example.com>".into(),
            "msg".into(),
        );
        assert_eq!(c.author, c.committer);
    }

    #[test]
    fn root_commit_roundtrips() {
        let c = Commit::new(
            "0123456789012345678901234567890123456789".into(),
            vec![],
            "Ada <ada@example.com> 100 +0000".into(),
            "initial".into(),
        );
        let parsed = Commit::deserialize(&c.serialize()).unwrap();
        assert_eq!(parsed, c);
        assert!(parsed.parent_hashes.is_empty());
    }

    #[test]
    fn merge_commit_with_two_parents_roundtrips() {
        let c = Commit::new(
            "0123456789012345678901234567890123456789".into(),
            vec!["a".repeat(40), "b".repeat(40)],
            "Ada <ada@example.com> 100 +0000".into(),
            "Merge branch 'feature'".into(),
        );
        let parsed = Commit::deserialize(&c.serialize()).unwrap();
        assert_eq!(parsed.parent_hashes.len(), 2);
        assert_eq!(parsed, c);
    }

    #[test]
    fn multiline_message_is_preserved() {
        let c = Commit::new(
            "0123456789012345678901234567890123456789".into(),
            vec![],
            "Ada <ada@example.com> 100 +0000".into(),
            "summary\n\nbody paragraph\nwith detail".into(),
        );
        let parsed = Commit::deserialize(&c.serialize()).unwrap();
        assert_eq!(parsed.message, c.message);
    }

    #[test]
    fn commit_without_tree_is_rejected() {
        // Headers present but no "tree" line.
        let data = b"author Ada <ada@example.com>\n\nmsg";
        assert!(Commit::deserialize(data).is_err());
    }

    #[test]
    fn commit_without_message_separator_is_rejected() {
        let data = b"tree 0123456789012345678901234567890123456789\n";
        assert!(Commit::deserialize(data).is_err());
    }
}
