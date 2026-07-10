use crate::{config, git, root};
use std::collections::HashMap;
use std::path::PathBuf;

pub(crate) const NO_GIT_DIR_ERROR: &str =
    "cannot install git hooks: repository root has no .git (jj workspace without colocated git)";

pub(crate) fn init_directory<F, G, H>(
    run_command: F,
    write_file: G,
    file_exists: H,
    target_directory: Option<&str>,
    hook_file_skip_list: Vec<&str>,
) -> Result<(), String>
where
    F: Fn(
        &str,
        Option<&str>,
        bool,
        Option<&HashMap<String, String>>,
    ) -> Result<Option<String>, Option<String>>,
    G: Fn(&str, &str, bool) -> Result<(), String>,
    H: Fn(&str) -> Result<bool, ()>,
{
    let start = match target_directory {
        Some(dir) => PathBuf::from(dir),
        None => std::env::current_dir().map_err(|e| e.to_string())?,
    };
    let repo = root::find_repo_root(&start)?;

    if repo.kind == root::RepoKind::JjOnly {
        return Err(String::from(NO_GIT_DIR_ERROR));
    }

    let root_directory_path = repo
        .path
        .into_os_string()
        .into_string()
        .map_err(|_| String::from("repository root path is not valid UTF-8"))?;
    if git::setup_hooks(
        &run_command,
        &write_file,
        &root_directory_path,
        &hook_file_skip_list,
    )
    .is_err()
    {
        return Err(String::from("Unable to create git hooks"));
    };

    if config::create_default_config_file(&write_file, &file_exists, &root_directory_path).is_err()
    {
        return Err(String::from("Unable to create config file"));
    }

    Ok(())
}
