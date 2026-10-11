//! Finds the cases under a vectors root and reports each one by its folder name.

use std::fs;
use std::path::{Path, PathBuf};

use crate::byte_diff::describe_difference;
use crate::case::load_case;
use crate::operations;

pub struct Failure {
    pub case_name: String,
    pub reason: String,
}

/// Runs every `<root>/<format>/<case>/` folder and returns the cases that failed.
pub fn run_all(root: &Path) -> Vec<Failure> {
    let folders = case_folders(root).unwrap_or_else(|error| panic!("{error}"));
    println!(
        "golden vectors: {} case(s) under {}",
        folders.len(),
        root.display()
    );
    folders
        .iter()
        .filter_map(|folder| run_case(root, folder))
        .collect()
}

fn run_case(root: &Path, folder: &Path) -> Option<Failure> {
    let case_name = case_name(root, folder);
    match check_case(folder) {
        Ok(()) => {
            println!("vector {case_name} ... ok");
            None
        }
        Err(reason) => {
            println!("vector {case_name} ... FAILED");
            Some(Failure { case_name, reason })
        }
    }
}

fn check_case(folder: &Path) -> Result<(), String> {
    let case = load_case(folder)?;
    let actual = operations::run(&case)?;
    if actual == case.expected {
        return Ok(());
    }
    Err(describe_difference(&case.expected, &actual))
}

fn case_name(root: &Path, folder: &Path) -> String {
    let relative = folder.strip_prefix(root).unwrap_or(folder);
    relative.to_string_lossy().replace('\\', "/")
}

fn case_folders(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut folders = Vec::new();
    for format in subfolders(root)? {
        folders.extend(subfolders(&format)?);
    }
    folders.sort();
    Ok(folders)
}

fn subfolders(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = fs::read_dir(folder)
        .map_err(|error| format!("cannot read {}: {error}", folder.display()))?;
    let paths = entries.filter_map(|entry| entry.ok().map(|entry| entry.path()));
    Ok(paths.filter(|path| path.is_dir()).collect())
}
