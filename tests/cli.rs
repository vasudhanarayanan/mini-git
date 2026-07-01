//! Black-box CLI tests: run the compiled `mini-git` binary against a real
//! temp directory and assert on its behavior, exactly as a user would.

use std::path::Path;
use std::process::Command;

/// Path to the binary under test, provided by Cargo for integration tests.
const BIN: &str = env!("CARGO_BIN_EXE_mini-git");

fn run(dir: &Path, args: &[&str]) -> std::process::Output {
    Command::new(BIN)
        .args(args)
        .current_dir(dir)
        .output()
        .expect("failed to run mini-git")
}

fn stdout(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string()
}

#[test]
fn full_add_commit_branch_merge_workflow() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    // init
    let out = run(root, &["init"]);
    assert!(out.status.success(), "init failed: {:?}", out);
    assert!(root.join(".mini-git").is_dir());

    // add + commit on main
    std::fs::write(root.join("file.txt"), "hello\n").unwrap();
    assert!(run(root, &["add", "file.txt"]).status.success());
    let out = run(root, &["commit", "-m", "first", "-a", "T <t@e.com>"]);
    assert!(out.status.success(), "commit failed: {:?}", out);
    assert!(stdout(&out).contains("first"));

    // branch + checkout + commit on feature
    assert!(run(root, &["branch", "feature"]).status.success());
    assert!(run(root, &["checkout", "feature"]).status.success());
    std::fs::write(root.join("other.txt"), "world\n").unwrap();
    assert!(run(root, &["add", "other.txt"]).status.success());
    assert!(
        run(root, &["commit", "-m", "second", "-a", "T <t@e.com>"])
            .status
            .success()
    );

    // back to main and fast-forward merge
    assert!(run(root, &["checkout", "main"]).status.success());
    let out = run(root, &["merge", "feature", "-a", "T <t@e.com>"]);
    assert!(out.status.success(), "merge failed: {:?}", out);

    // log should now show both commits
    let log = stdout(&run(root, &["log"]));
    assert!(log.contains("first"), "log missing first commit: {}", log);
    assert!(log.contains("second"), "log missing second commit: {}", log);
}

#[test]
fn commands_outside_a_repo_fail_cleanly() {
    let dir = tempfile::tempdir().unwrap();
    // No `init` — status should fail rather than panic.
    let out = run(dir.path(), &["status"]);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("not a mini-git repository"),
        "got: {}",
        stderr
    );
}

#[test]
fn double_init_is_reported_as_an_error() {
    let dir = tempfile::tempdir().unwrap();
    assert!(run(dir.path(), &["init"]).status.success());
    let out = run(dir.path(), &["init"]);
    assert!(!out.status.success(), "second init should fail");
}

#[test]
fn committing_with_nothing_staged_fails() {
    let dir = tempfile::tempdir().unwrap();
    assert!(run(dir.path(), &["init"]).status.success());
    let out = run(dir.path(), &["commit", "-m", "empty"]);
    assert!(!out.status.success(), "commit with empty index should fail");
}
