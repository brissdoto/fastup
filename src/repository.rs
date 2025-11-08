use crate::config::Repository;
use anyhow::{Context, Result};
use git2::{Repository as GitRepository, FetchOptions, RemoteCallbacks, Cred};
use std::path::Path;
use std::fs;

/// Clone or update a repository based on configuration
pub struct RepoManager;

impl RepoManager {
    /// Clone or update repository to the specified directory
    pub fn ensure_repo(repo_config: &Repository, target_dir: &Path) -> Result<GitRepository> {
        // Create parent directory if it doesn't exist
        if let Some(parent) = target_dir.parent() {
            fs::create_dir_all(parent)?;
        }

        let repo = if target_dir.exists() && target_dir.join(".git").exists() {
            // Repository exists, open it
            let repo = GitRepository::open(target_dir)
                .context("Failed to open existing repository")?;
            
            // Update repository
            Self::update_repo(&repo, repo_config)?;
            repo
        } else {
            // Clone repository
            Self::clone_repo(repo_config, target_dir)?
        };

        // Checkout the specified branch/commit
        Self::checkout_ref(&repo, &repo_config.branch)?;

        Ok(repo)
    }

    fn clone_repo(repo_config: &Repository, target_dir: &Path) -> Result<GitRepository> {
        let mut callbacks = RemoteCallbacks::new();
        Self::setup_callbacks(&mut callbacks, repo_config)?;

        let mut fetch_options = FetchOptions::new();
        fetch_options.remote_callbacks(callbacks);

        let mut builder = git2::build::RepoBuilder::new();
        builder.fetch_options(fetch_options);

        let repo = builder.clone(&repo_config.url, target_dir)
            .context("Failed to clone repository")?;

        Ok(repo)
    }

    fn update_repo(repo: &GitRepository, repo_config: &Repository) -> Result<()> {
        let mut remote = repo.find_remote("origin")
            .or_else(|_| repo.remote("origin", &repo_config.url))?;

        let mut callbacks = RemoteCallbacks::new();
        Self::setup_callbacks(&mut callbacks, repo_config)?;

        let mut fetch_options = FetchOptions::new();
        fetch_options.remote_callbacks(callbacks);

        remote.fetch(&["refs/heads/*:refs/remotes/origin/*"], Some(&mut fetch_options), None)
            .context("Failed to fetch from remote")?;

        Ok(())
    }

    fn checkout_ref(repo: &GitRepository, ref_name: &str) -> Result<()> {
        // Try to find the reference (branch, tag, or commit)
        let (object, reference) = repo.revparse_ext(ref_name)
            .context(format!("Failed to find reference: {}", ref_name))?;

        repo.checkout_tree(&object, None)
            .context("Failed to checkout tree")?;

        // If it's a branch, set HEAD to it
        if let Some(ref_) = reference {
            repo.set_head(ref_.name().unwrap())
                .context("Failed to set HEAD")?;
        } else {
            // Detached HEAD for commits/tags
            repo.set_head_detached(object.id())
                .context("Failed to set detached HEAD")?;
        }

        Ok(())
    }

    fn setup_callbacks(callbacks: &mut RemoteCallbacks, repo_config: &Repository) -> Result<()> {
        // Handle authentication
        if let Some(token) = &repo_config.token {
            let token = token.clone();
            callbacks.credentials(move |_url, username, _allowed| {
                Cred::userpass_plaintext(username.unwrap_or("git"), &token)
            });
        } else if let Some(ssh_key) = &repo_config.ssh_key {
            let ssh_key = ssh_key.clone();
            callbacks.credentials(move |_url, username, _allowed| {
                Cred::ssh_key(
                    username.unwrap_or("git"),
                    None,
                    Path::new(&ssh_key),
                    None,
                )
            });
        }

        Ok(())
    }
}

