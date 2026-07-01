use std::fs;
use std::path::Path;

pub fn run(path: &Path) -> Result<(), String> {
    let git_dir = path.join(".mini-git");

    if git_dir.exists() {
        return Err("already initialized".into());
    }

    fs::create_dir_all(git_dir.join("objects"))
        .map_err(|e| format!("failed to create objects dir: {}", e))?;
    fs::create_dir_all(git_dir.join("refs").join("heads"))
        .map_err(|e| format!("failed to create refs dir: {}", e))?;

    fs::write(git_dir.join("HEAD"), "ref: refs/heads/main\n")
        .map_err(|e| format!("failed to write HEAD: {}", e))?;

    println!(
        "Initialized empty mini-git repository in {}",
        git_dir.display()
    );
    Ok(())
}
