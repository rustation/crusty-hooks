use std::path::{Path, PathBuf};

pub(crate) const NO_REPO_FOUND_ERROR: &str = "not inside a git or jj repository";

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RepoKind {
    /// A `.git` directory or pointer file is present; may also be a colocated jj repo.
    Git,
    /// Only `.jj` is present, e.g. a secondary jj workspace.
    JjOnly,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct RepoRoot {
    pub(crate) path: PathBuf,
    pub(crate) kind: RepoKind,
}

pub(crate) fn find_repo_root(start: &Path) -> Result<RepoRoot, String> {
    for dir in start.ancestors() {
        // .exists() rather than .is_dir(): git worktrees mark the root with a .git pointer file
        if dir.join(".git").exists() {
            return Ok(RepoRoot {
                path: dir.to_path_buf(),
                kind: RepoKind::Git,
            });
        }

        if dir.join(".jj").is_dir() {
            return Ok(RepoRoot {
                path: dir.to_path_buf(),
                kind: RepoKind::JjOnly,
            });
        }
    }

    Err(String::from(NO_REPO_FOUND_ERROR))
}

#[cfg(test)]
mod tests;
