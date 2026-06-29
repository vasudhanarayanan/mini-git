mod commands;
mod diff;
mod index;
mod merge;
mod objects;
mod refs;

use std::env;
use std::path::PathBuf;
use std::process;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "mini-git", about = "A minimal Git implementation in Rust")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new repository
    Init,
    /// Add files to the staging area
    Add {
        /// Files to add
        #[arg(required = true)]
        paths: Vec<String>,
    },
    /// Record changes to the repository
    Commit {
        /// Commit message
        #[arg(short, long)]
        message: String,
        /// Author (format: "Name <email>")
        #[arg(short, long)]
        author: Option<String>,
    },
    /// Show commit log
    Log,
    /// Show working tree status
    Status,
    /// List or create branches
    Branch {
        /// Branch name to create (omit to list)
        name: Option<String>,
    },
    /// Switch branches or restore working tree files
    Checkout {
        /// Branch name or commit hash
        target: String,
    },
    /// Show changes between working tree and index
    Diff,
    /// Join two development histories together
    Merge {
        /// Branch to merge into current
        branch: String,
        /// Author for merge commit
        #[arg(short, long)]
        author: Option<String>,
    },
    /// Display contents of an object
    CatFile {
        /// Object hash
        hash: String,
    },
}

fn find_repo() -> Option<(PathBuf, PathBuf)> {
    let mut dir = env::current_dir().ok()?;
    loop {
        let git_dir = dir.join(".mini-git");
        if git_dir.is_dir() {
            return Some((dir, git_dir));
        }
        if !dir.pop() {
            return None;
        }
    }
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Init => {
            let cwd = env::current_dir().unwrap();
            commands::init::run(&cwd)
        }
        _ => {
            let (repo_path, git_dir) = match find_repo() {
                Some(r) => r,
                None => {
                    eprintln!("fatal: not a mini-git repository");
                    process::exit(1);
                }
            };

            match cli.command {
                Commands::Add { paths } => commands::add::run(&repo_path, &git_dir, &paths),
                Commands::Commit { message, author } => {
                    commands::commit::run(&git_dir, &message, author.as_deref())
                }
                Commands::Log => commands::log::run(&git_dir),
                Commands::Status => commands::status::run(&repo_path, &git_dir),
                Commands::Branch { name } => commands::branch::run(&git_dir, name.as_deref()),
                Commands::Checkout { target } => {
                    commands::checkout::run(&repo_path, &git_dir, &target)
                }
                Commands::Diff => commands::diff::run(&repo_path, &git_dir),
                Commands::Merge { branch, author } => {
                    commands::merge::run(&repo_path, &git_dir, &branch, author.as_deref())
                }
                Commands::CatFile { hash } => commands::cat_file::run(&git_dir, &hash),
                Commands::Init => unreachable!(),
            }
        }
    };

    if let Err(e) = result {
        eprintln!("error: {}", e);
        process::exit(1);
    }
}
