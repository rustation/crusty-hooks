use super::*;

mod find_repo_root_tests {
    use super::*;
    use std::fs;

    #[test]
    fn finds_jj_only_root() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".jj")).unwrap();

        let act = find_repo_root(dir.path()).unwrap();

        assert_eq!(
            act,
            RepoRoot {
                path: dir.path().to_path_buf(),
                kind: RepoKind::JjOnly,
            }
        );
    }

    #[test]
    fn finds_git_directory_root() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();

        let act = find_repo_root(dir.path()).unwrap();

        assert_eq!(
            act,
            RepoRoot {
                path: dir.path().to_path_buf(),
                kind: RepoKind::Git,
            }
        );
    }

    #[test]
    fn finds_git_pointer_file_root() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(".git"),
            "gitdir: /elsewhere/.git/worktrees/x",
        )
        .unwrap();

        let act = find_repo_root(dir.path()).unwrap();

        assert_eq!(
            act,
            RepoRoot {
                path: dir.path().to_path_buf(),
                kind: RepoKind::Git,
            }
        );
    }

    #[test]
    fn finds_root_from_nested_directory() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".jj")).unwrap();
        let nested = dir.path().join("a/b/c");
        fs::create_dir_all(&nested).unwrap();

        let act = find_repo_root(&nested).unwrap();

        assert_eq!(
            act,
            RepoRoot {
                path: dir.path().to_path_buf(),
                kind: RepoKind::JjOnly,
            }
        );
    }

    #[test]
    fn colocated_root_resolves_as_git() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();
        fs::create_dir(dir.path().join(".jj")).unwrap();

        let act = find_repo_root(dir.path()).unwrap();

        assert_eq!(
            act,
            RepoRoot {
                path: dir.path().to_path_buf(),
                kind: RepoKind::Git,
            }
        );
    }

    #[test]
    fn errors_when_no_marker_found() {
        let dir = tempfile::tempdir().unwrap();

        let act = find_repo_root(dir.path()).unwrap_err();

        assert_eq!(act, NO_REPO_FOUND_ERROR);
    }
}
