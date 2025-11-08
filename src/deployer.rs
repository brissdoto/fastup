use crate::config::{Config, DeploymentType};
use anyhow::{Context, Result};
use std::path::Path;
use tokio::process::Command as AsyncCommand;

/// Deployment manager
pub struct Deployer;

impl Deployer {
    /// Deploy based on configuration
    pub async fn deploy(config: &Config, repo_path: &Path) -> Result<()> {
        println!("🚀 Starting deployment...");
        println!("   Type: {:?}", config.deployment.deployment_type);
        println!("   Target: {}", config.deployment.target);

        match config.deployment.deployment_type {
            DeploymentType::Docker => Self::deploy_docker(config, repo_path).await,
            DeploymentType::Kubernetes => Self::deploy_kubernetes(config, repo_path).await,
            DeploymentType::Ssh => Self::deploy_ssh(config, repo_path).await,
            DeploymentType::Local => Self::deploy_local(config, repo_path).await,
            DeploymentType::Custom => Self::deploy_custom(config, repo_path).await,
        }
    }

    async fn deploy_docker(config: &Config, repo_path: &Path) -> Result<()> {
        println!("🐳 Deploying with Docker...");

        // Build Docker image
        let image_name = config.deployment.options
            .get("image_name")
            .cloned()
            .unwrap_or_else(|| "deployment-image".to_string());

        let dockerfile_path = config.deployment.options
            .get("dockerfile")
            .cloned()
            .unwrap_or_else(|| "Dockerfile".to_string());

        let build_cmd = format!(
            "docker build -t {} -f {} {}",
            image_name,
            dockerfile_path,
            repo_path.display()
        );

        Self::run_command(&build_cmd, repo_path).await?;

        // Push if registry is specified
        if let Some(registry) = config.deployment.options.get("registry") {
            let push_cmd = format!("docker push {}/{}", registry, image_name);
            Self::run_command(&push_cmd, repo_path).await?;
        }

        // Deploy to target
        if let Some(deploy_cmd) = config.deployment.options.get("deploy_command") {
            Self::run_command(deploy_cmd, repo_path).await?;
        } else {
            println!("⚠️  No deploy_command specified, image built but not deployed");
        }

        Ok(())
    }

    async fn deploy_kubernetes(config: &Config, repo_path: &Path) -> Result<()> {
        println!("☸️  Deploying to Kubernetes...");

        let namespace = config.deployment.options
            .get("namespace")
            .cloned()
            .unwrap_or_else(|| "default".to_string());

        // Apply Kubernetes manifests
        let manifest_path = config.deployment.options
            .get("manifest")
            .cloned()
            .unwrap_or_else(|| "k8s".to_string());

        let manifest_dir = repo_path.join(&manifest_path);
        
        if manifest_dir.exists() {
            let apply_cmd = format!(
                "kubectl apply -f {} -n {}",
                manifest_dir.display(),
                namespace
            );
            Self::run_command(&apply_cmd, repo_path).await?;
        } else {
            anyhow::bail!("Kubernetes manifest directory not found: {}", manifest_dir.display());
        }

        Ok(())
    }

    async fn deploy_ssh(config: &Config, repo_path: &Path) -> Result<()> {
        println!("🔐 Deploying via SSH...");

        let target = &config.deployment.target;
        let deploy_path = config.deployment.options
            .get("deploy_path")
            .cloned()
            .unwrap_or_else(|| "/opt/deployment".to_string());

        // Rsync files to target
        let rsync_cmd = format!(
            "rsync -avz --delete {} {}:{}",
            repo_path.join("*").display(),
            target,
            deploy_path
        );

        Self::run_command(&rsync_cmd, repo_path).await?;

        // Run deployment command on remote if specified
        if let Some(remote_cmd) = config.deployment.options.get("remote_command") {
            let ssh_cmd = format!(
                "ssh {} 'cd {} && {}'",
                target,
                deploy_path,
                remote_cmd
            );
            Self::run_command(&ssh_cmd, repo_path).await?;
        }

        Ok(())
    }

    async fn deploy_local(config: &Config, repo_path: &Path) -> Result<()> {
        println!("💻 Deploying locally...");

        if let Some(deploy_cmd) = config.deployment.options.get("command") {
            Self::run_command(deploy_cmd, repo_path).await?;
        } else {
            println!("⚠️  No deployment command specified");
        }

        Ok(())
    }

    async fn deploy_custom(config: &Config, repo_path: &Path) -> Result<()> {
        println!("🔧 Running custom deployment...");

        let script_path = config.deployment.options
            .get("script")
            .context("Custom deployment requires 'script' option")?;

        let script = repo_path.join(script_path);
        
        if !script.exists() {
            anyhow::bail!("Custom script not found: {}", script.display());
        }

        // Make script executable (Unix-like systems)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&script)?.permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&script, perms)?;
        }

        Self::run_command(&script.display().to_string(), repo_path).await?;

        Ok(())
    }

    async fn run_command(cmd: &str, working_dir: &Path) -> Result<()> {
        println!("   Executing: {}", cmd);

        #[cfg(unix)]
        let mut command = AsyncCommand::new("sh");
        #[cfg(unix)]
        command.args(["-c", cmd]);

        #[cfg(windows)]
        let mut command = AsyncCommand::new("cmd");
        #[cfg(windows)]
        command.args(["/C", cmd]);

        command.current_dir(working_dir);

        let output = command.output().await
            .context("Failed to execute command")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Command failed: {}", stderr);
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        if !stdout.trim().is_empty() {
            print!("{}", stdout);
        }

        Ok(())
    }
}

