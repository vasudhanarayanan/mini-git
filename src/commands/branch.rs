use std::path::Path;

use crate::refs::Refs;

pub fn run(git_dir: &Path, name: Option<&str>) -> Result<(), String> {
    let refs = Refs::new(git_dir);

    match name {
        Some(branch_name) => {
            // Create new branch
            let head_hash = refs
                .resolve_head()?
                .ok_or("cannot create branch: no commits yet")?;
            let ref_path = format!("refs/heads/{}", branch_name);
            refs.update_ref(&ref_path, &head_hash)?;
            println!("Created branch '{}' at {}", branch_name, &head_hash[..7]);
        }
        None => {
            // List branches
            let current = refs.current_branch()?;
            let branches = refs.list_branches()?;

            for branch in &branches {
                if current.as_deref() == Some(branch) {
                    println!("* \x1b[32m{}\x1b[0m", branch);
                } else {
                    println!("  {}", branch);
                }
            }
        }
    }

    Ok(())
}
