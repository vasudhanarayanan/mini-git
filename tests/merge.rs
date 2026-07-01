//! End-to-end tests for the three-way merge engine.
//!
//! Each test builds a real commit graph in a temporary `.mini-git` repository
//! and drives the public [`mini_git::merge::merge`] entry point, exercising the
//! same code path the `mini-git merge` CLI uses.

use std::collections::BTreeMap;
use std::path::Path;

use mini_git::index::Index;
use mini_git::merge::{MergeResult, merge};
use mini_git::objects::{Blob, Commit, Object, ObjectStore, Tree, TreeEntry};
use mini_git::refs::Refs;

/// A minimal repository harness backed by a temp dir.
struct Repo {
    _dir: tempfile::TempDir,
    git_dir: std::path::PathBuf,
}

impl Repo {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let git_dir = dir.path().join(".mini-git");
        std::fs::create_dir_all(git_dir.join("objects")).unwrap();
        std::fs::create_dir_all(git_dir.join("refs").join("heads")).unwrap();
        std::fs::write(git_dir.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        Repo { _dir: dir, git_dir }
    }

    fn store(&self) -> ObjectStore {
        ObjectStore::new(&self.git_dir)
    }

    fn refs(&self) -> Refs {
        Refs::new(&self.git_dir)
    }

    fn git_dir(&self) -> &Path {
        &self.git_dir
    }

    /// Write a blob and return its hash.
    fn blob(&self, content: &str) -> String {
        self.store()
            .write_object(&Object::Blob(Blob::new(content.as_bytes().to_vec())))
            .unwrap()
    }

    /// Build a tree from `path -> content`, writing each blob, and return the
    /// tree hash.
    fn tree(&self, files: &[(&str, &str)]) -> String {
        let entries: Vec<TreeEntry> = files
            .iter()
            .map(|(name, content)| TreeEntry {
                mode: "100644".into(),
                name: (*name).into(),
                hash: self.blob(content),
            })
            .collect();
        self.store()
            .write_object(&Object::Tree(Tree::new(entries)))
            .unwrap()
    }

    /// Create a commit pointing at a tree built from `files`, and return its
    /// hash.
    fn commit(&self, files: &[(&str, &str)], parents: Vec<String>, msg: &str) -> String {
        let tree_hash = self.tree(files);
        let commit = Commit::new(
            tree_hash,
            parents,
            "Test <test@example.com> 0 +0000".into(),
            msg.into(),
        );
        self.store().write_object(&Object::Commit(commit)).unwrap()
    }

    fn set_branch(&self, name: &str, hash: &str) {
        self.refs()
            .update_ref(&format!("refs/heads/{}", name), hash)
            .unwrap();
    }

    /// Resolve a merged tree hash back into a `path -> blob_hash` map.
    fn tree_files(&self, tree_hash: &str) -> BTreeMap<String, String> {
        match self.store().read_object(tree_hash).unwrap() {
            Object::Tree(t) => t.entries.into_iter().map(|e| (e.name, e.hash)).collect(),
            _ => panic!("not a tree"),
        }
    }
}

#[test]
fn merging_a_branch_equal_to_head_is_a_noop_fast_forward() {
    let repo = Repo::new();
    let c = repo.commit(&[("a.txt", "hello")], vec![], "root");
    repo.set_branch("main", &c);
    repo.set_branch("feature", &c);

    let mut index = Index::load(repo.git_dir()).unwrap();
    let result = merge(
        &repo.store(),
        &repo.refs(),
        &mut index,
        "feature",
        repo.git_dir(),
    )
    .unwrap();

    assert!(matches!(result, MergeResult::FastForward(h) if h == c));
}

#[test]
fn merging_a_descendant_fast_forwards_to_the_target() {
    // main --> feature, where feature is strictly ahead of main.
    let repo = Repo::new();
    let base = repo.commit(&[("a.txt", "hello")], vec![], "root");
    let ahead = repo.commit(
        &[("a.txt", "hello"), ("b.txt", "new")],
        vec![base.clone()],
        "ahead",
    );
    repo.set_branch("main", &base);
    repo.set_branch("feature", &ahead);

    let mut index = Index::load(repo.git_dir()).unwrap();
    let result = merge(
        &repo.store(),
        &repo.refs(),
        &mut index,
        "feature",
        repo.git_dir(),
    )
    .unwrap();

    assert!(
        matches!(result, MergeResult::FastForward(h) if h == ahead),
        "merging a strict descendant should fast-forward to it"
    );
}

#[test]
fn diverged_edits_to_different_files_auto_merge() {
    // base has a.txt; ours adds b.txt, theirs adds c.txt — no overlap.
    let repo = Repo::new();
    let base = repo.commit(&[("a.txt", "shared")], vec![], "base");
    let ours = repo.commit(
        &[("a.txt", "shared"), ("b.txt", "ours")],
        vec![base.clone()],
        "ours",
    );
    let theirs = repo.commit(
        &[("a.txt", "shared"), ("c.txt", "theirs")],
        vec![base.clone()],
        "theirs",
    );
    repo.set_branch("main", &ours);
    repo.set_branch("feature", &theirs);

    let mut index = Index::load(repo.git_dir()).unwrap();
    let result = merge(
        &repo.store(),
        &repo.refs(),
        &mut index,
        "feature",
        repo.git_dir(),
    )
    .unwrap();

    let tree_hash = match result {
        MergeResult::Success(h) => h,
        other => panic!("expected clean merge, got {:?}", describe(&other)),
    };

    // The merged tree must contain all three files.
    let files = repo.tree_files(&tree_hash);
    assert_eq!(files.len(), 3);
    assert!(files.contains_key("a.txt"));
    assert!(files.contains_key("b.txt"));
    assert!(files.contains_key("c.txt"));

    // The merge must also be staged in the index.
    let saved = Index::load(repo.git_dir()).unwrap();
    assert_eq!(saved.entries.len(), 3);
}

#[test]
fn one_sided_edit_takes_the_changed_side() {
    // Only "theirs" modifies a.txt; ours leaves it at the base version.
    let repo = Repo::new();
    let base = repo.commit(&[("a.txt", "v1")], vec![], "base");
    let ours = repo.commit(&[("a.txt", "v1")], vec![base.clone()], "ours-unchanged");
    let theirs = repo.commit(&[("a.txt", "v2")], vec![base.clone()], "theirs-edit");
    repo.set_branch("main", &ours);
    repo.set_branch("feature", &theirs);

    let mut index = Index::load(repo.git_dir()).unwrap();
    let result = merge(
        &repo.store(),
        &repo.refs(),
        &mut index,
        "feature",
        repo.git_dir(),
    )
    .unwrap();

    let tree_hash = match result {
        MergeResult::Success(h) => h,
        other => panic!("expected clean merge, got {:?}", describe(&other)),
    };

    // a.txt should now hold theirs' version (v2), not the base.
    let files = repo.tree_files(&tree_hash);
    let expected = repo.blob("v2");
    assert_eq!(files["a.txt"], expected);
}

#[test]
fn both_sides_editing_the_same_file_conflicts() {
    // ours and theirs both change a.txt to different content.
    let repo = Repo::new();
    let base = repo.commit(&[("a.txt", "v1")], vec![], "base");
    let ours = repo.commit(&[("a.txt", "ours")], vec![base.clone()], "ours");
    let theirs = repo.commit(&[("a.txt", "theirs")], vec![base.clone()], "theirs");
    repo.set_branch("main", &ours);
    repo.set_branch("feature", &theirs);

    let mut index = Index::load(repo.git_dir()).unwrap();
    let result = merge(
        &repo.store(),
        &repo.refs(),
        &mut index,
        "feature",
        repo.git_dir(),
    )
    .unwrap();

    match result {
        MergeResult::Conflict(paths) => assert_eq!(paths, vec!["a.txt".to_string()]),
        other => panic!("expected conflict, got {:?}", describe(&other)),
    }
}

#[test]
fn edit_versus_delete_conflicts() {
    // ours deletes a.txt; theirs edits it — a classic edit/delete conflict.
    let repo = Repo::new();
    let base = repo.commit(&[("a.txt", "v1"), ("keep.txt", "k")], vec![], "base");
    let ours = repo.commit(&[("keep.txt", "k")], vec![base.clone()], "ours-delete");
    let theirs = repo.commit(
        &[("a.txt", "v2"), ("keep.txt", "k")],
        vec![base.clone()],
        "theirs-edit",
    );
    repo.set_branch("main", &ours);
    repo.set_branch("feature", &theirs);

    let mut index = Index::load(repo.git_dir()).unwrap();
    let result = merge(
        &repo.store(),
        &repo.refs(),
        &mut index,
        "feature",
        repo.git_dir(),
    )
    .unwrap();

    match result {
        MergeResult::Conflict(paths) => assert_eq!(paths, vec!["a.txt".to_string()]),
        other => panic!("expected conflict, got {:?}", describe(&other)),
    }
}

#[test]
fn merging_an_unknown_branch_errors() {
    let repo = Repo::new();
    let c = repo.commit(&[("a.txt", "hello")], vec![], "root");
    repo.set_branch("main", &c);

    let mut index = Index::load(repo.git_dir()).unwrap();
    let result = merge(
        &repo.store(),
        &repo.refs(),
        &mut index,
        "does-not-exist",
        repo.git_dir(),
    );
    assert!(result.is_err());
}

/// Small helper so panic messages describe the unexpected variant.
fn describe(result: &MergeResult) -> String {
    match result {
        MergeResult::FastForward(h) => format!("FastForward({})", h),
        MergeResult::Success(h) => format!("Success({})", h),
        MergeResult::Conflict(p) => format!("Conflict({:?})", p),
    }
}
