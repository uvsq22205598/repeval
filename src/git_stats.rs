use anyhow::Result;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct RepoStats {
    pub name: String,
    pub nb_commits: usize,
}

pub fn analyze_repo(path: &Path) -> Result<Option<RepoStats>> {
    panic!("Not implemented yet");
    Ok(None)
}

pub fn analyze_all(root: &str) -> Result<Vec<RepoStats>> {
    panic!("Not implemented yet");
    Ok(Vec::new())
}
