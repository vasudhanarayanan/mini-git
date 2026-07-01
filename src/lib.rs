//! mini-git — a minimal Git implementation in Rust.
//!
//! The crate is split into a thin binary (`main.rs`) and this library so the
//! core data model and operations can be exercised directly by unit and
//! integration tests. The public modules mirror Git's own concepts:
//!
//! - [`objects`] — the content-addressable object store (blobs, trees, commits)
//! - [`index`] — the staging area
//! - [`refs`] — HEAD and branch references
//! - [`diff`] — LCS-based line diffing
//! - [`merge`] — three-way merge with fast-forward and conflict detection
//! - [`commands`] — the implementation behind each CLI subcommand

pub mod commands;
pub mod diff;
pub mod index;
pub mod merge;
pub mod objects;
pub mod refs;
