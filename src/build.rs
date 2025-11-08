use crate::config::BuildConfig;
use anyhow::Result;
use std::path::Path;
use tokio::process::Command as AsyncCommand;

/// Build manager
pub struct Builder;

impl Builder {
    /// Run build steps if configured
    pub async fn build(build_config: &BuildConfig, repo_path: &Path) -> Result<()> {
        println!("🔨 Building project...");
        println!("   Command: {}", build_config.command);

        let working_dir = if let Some(ref dir) = build_config.working_dir {
            repo_path.join(dir)
        } else {
            repo_path.to_path_buf()
        };

        // Set environment variables
        let mut command = Self::create_command(&build_config.command, &working_dir)?;

        for (key, value) in &build_config.env {
            command.env(key, value);
        }

        let output = command.output().await?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Build failed: {}", stderr);
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        if !stdout.trim().is_empty() {
            print!("{}", stdout);
        }

        println!("✅ Build completed successfully");

        Ok(())
    }

    fn create_command(cmd: &str, working_dir: &Path) -> Result<AsyncCommand> {
        #[cfg(unix)]
        {
            let mut command = AsyncCommand::new("sh");
            command.args(["-c", cmd]);
            command.current_dir(working_dir);
            Ok(command)
        }

        #[cfg(windows)]
        {
            let mut command = AsyncCommand::new("cmd");
            command.args(["/C", cmd]);
            command.current_dir(working_dir);
            Ok(command)
        }
    }
}

