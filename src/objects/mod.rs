pub mod blob;
pub mod tree;
pub mod commit;
pub mod store;

pub use blob::Blob;
pub use tree::{Tree, TreeEntry};
pub use commit::Commit;
pub use store::ObjectStore;

#[derive(Debug, Clone, PartialEq)]
pub enum Object {
    Blob(Blob),
    Tree(Tree),
    Commit(Commit),
}

impl Object {
    pub fn serialize(&self) -> Vec<u8> {
        match self {
            Object::Blob(b) => b.serialize(),
            Object::Tree(t) => t.serialize(),
            Object::Commit(c) => c.serialize(),
        }
    }

    pub fn type_str(&self) -> &str {
        match self {
            Object::Blob(_) => "blob",
            Object::Tree(_) => "tree",
            Object::Commit(_) => "commit",
        }
    }

    pub fn deserialize(type_str: &str, data: &[u8]) -> Result<Self, String> {
        match type_str {
            "blob" => Ok(Object::Blob(Blob::new(data.to_vec()))),
            "tree" => Ok(Object::Tree(Tree::deserialize(data)?)),
            "commit" => Ok(Object::Commit(Commit::deserialize(data)?)),
            _ => Err(format!("unknown object type: {}", type_str)),
        }
    }
}
