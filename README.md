# mini-git

[![CI](https://github.com/vasudhanarayanan/mini-git/actions/workflows/ci.yml/badge.svg)](https://github.com/vasudhanarayanan/mini-git/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
![Rust](https://img.shields.io/badge/rust-2024-orange.svg)

A minimal Git implementation in Rust. Implements the core data model and operations from scratch — no libgit2, no shelling out to git.

## What's Implemented

| Command | Description |
|---------|-------------|
| `mini-git init` | Initialize a new repository (`.mini-git/`) |
| `mini-git add <files>` | Stage files into the index |
| `mini-git commit -m "msg"` | Create a commit from the current index |
| `mini-git status` | Show staged, modified, and untracked files |
| `mini-git log` | Walk the commit DAG and print history |
| `mini-git diff` | Show line-by-line changes (working tree vs. index) |
| `mini-git branch [name]` | List branches or create a new one |
| `mini-git checkout <target>` | Switch branches or detach HEAD to a commit |
| `mini-git merge <branch>` | Three-way merge with fast-forward and conflict detection |
| `mini-git cat-file <hash>` | Inspect any object (blob, tree, commit) |

## Architecture

```
┌─────────────────────────────────────────────────┐
│  CLI (clap)                                     │
├─────────────────────────────────────────────────┤
│  Commands: init, add, commit, log, status, ...  │
├──────────┬──────────┬──────────┬────────────────┤
│  Objects │  Index   │  Refs    │  Diff / Merge  │
│  (store) │  (stage) │  (HEAD)  │  (LCS + 3-way) │
├──────────┴──────────┴──────────┴────────────────┤
│  .mini-git/objects/   (SHA-1 + zlib)            │
│  .mini-git/refs/heads/                          │
│  .mini-git/HEAD                                 │
│  .mini-git/index                                │
└─────────────────────────────────────────────────┘
```

### Object Model (identical to real Git)

- **Blob** — raw file content
- **Tree** — directory listing (mode + name + SHA-1 hash per entry)
- **Commit** — points to a tree, has parent(s), author, and message

Objects are stored as `header + content`, SHA-1 hashed, zlib-compressed, and written to `.mini-git/objects/<first-2-hex>/<remaining-38-hex>` — the same layout as real `.git/objects`.

### Diffing

Uses the LCS (Longest Common Subsequence) algorithm via dynamic programming to produce a minimal line-level edit script. Runs in O(mn) time/space.

### Merging

Three-way merge algorithm:
1. Find the merge base (common ancestor via BFS on the commit DAG)
2. Compare each file across base, ours, and theirs
3. Auto-resolve when only one side changed; report conflicts when both sides diverged
4. Fast-forward when the base equals the current branch tip

## Building

```bash
cargo build --release
# Binary at target/release/mini-git
```

## Testing

The crate is split into a library (`src/lib.rs`) and a thin CLI binary so the
core logic can be tested directly. Run the full suite with:

```bash
cargo test
```

Coverage spans three layers:

- **Unit tests** (inline in each module) — LCS diffing, the SHA-1 + zlib object
  store, index save/load, and tree/commit (de)serialization. One test asserts
  that a blob hashes to the *same* SHA-1 as real Git, proving the object framing
  is byte-for-byte compatible.
- **Merge integration tests** (`tests/merge.rs`) — build real commit graphs and
  exercise the three-way merge engine: fast-forward, clean auto-merge of
  disjoint edits, one-sided edits, and edit/edit and edit/delete conflicts.
- **CLI tests** (`tests/cli.rs`) — run the compiled binary end-to-end through a
  full `init → add → commit → branch → checkout → merge → log` workflow, plus
  error paths (outside a repo, double init, empty commit).

CI runs `cargo fmt --check`, `cargo clippy -D warnings`, and the test suite on
Linux, macOS, and Windows.

## Usage

```bash
# Initialize
mkdir my-project && cd my-project
mini-git init

# Track and commit
echo "hello" > file.txt
mini-git add file.txt
mini-git commit -m "first commit"

# Branch and merge
mini-git branch feature
mini-git checkout feature
echo "world" >> file.txt
mini-git add file.txt
mini-git commit -m "add world"
mini-git checkout main
mini-git merge feature

# Inspect
mini-git log
mini-git status
mini-git diff
mini-git cat-file <hash>
```

## Design Decisions

- **No external git dependency** — everything from SHA-1 hashing to zlib compression is handled in-process
- **Flat index** — the staging area is a simple sorted text file (mode + hash + path per line), not a binary format
- **BTreeMap for trees** — entries are always sorted, matching Git's canonical tree ordering
- **LCS diff over Myers** — simpler to reason about; O(mn) is fine for the file sizes this tool targets

## Tech Stack

- **Rust** (2024 edition)
- `sha1` — SHA-1 hashing
- `flate2` — zlib compression/decompression
- `clap` — CLI argument parsing
- `hex` — hex encoding/decoding
- `chrono` — timestamps for commit authors
