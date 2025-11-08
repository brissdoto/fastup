mod config;
mod repository;
mod deployer;
mod build;

use anyhow::Result;
use clap::Parser;
use config::Config;
use deployer::Deployer;
use repository::RepoManager;
use build::Builder;
use std::path::PathBuf;
use dirs;

#[derive(Parser)]
#[command(name = "fastup")]
#[command(about = "A deployment tool that reads YAML configuration and deploys repositories", long_about = None)]
struct Cli {
    /// Path to the YAML configuration file
    #[arg(short, long, default_value = "deploy.yaml")]
    config: PathBuf,

    /// Working directory for repository checkout
    #[arg(short, long)]
    work_dir: Option<PathBuf>,

    /// Skip build step
    #[arg(long)]
    skip_build: bool,

    /// Dry run (don't actually deploy)
    #[arg(long)]
    dry_run: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    println!("📋 Loading configuration from: {}", cli.config.display());
    let config = Config::from_file(
        cli.config.to_str().expect("Invalid config path")
    )?;

    println!("✅ Configuration loaded successfully");
    println!("   Repository: {}", config.repository.url);
    println!("   Branch: {}", config.repository.branch);

    // Determine work directory
    let work_dir = if let Some(dir) = cli.work_dir {
        dir
    } else {
        // Default to a temp directory in user's home or system temp
        let base_dir = dirs::home_dir()
            .or_else(|| dirs::cache_dir())
            .unwrap_or_else(|| PathBuf::from("."));
        base_dir.join(".fastup").join("repos")
    };

    // Create a safe directory name from repository URL
    let repo_name = sanitize_repo_name(&config.repository.url);
    let repo_path = work_dir.join(&repo_name);

    println!("📦 Repository will be checked out to: {}", repo_path.display());

    if cli.dry_run {
        println!("🔍 DRY RUN MODE - No changes will be made");
        println!("   Would clone/update: {}", config.repository.url);
        println!("   Would checkout: {}", config.repository.branch);
        if let Some(build) = &config.build {
            println!("   Would build: {}", build.command);
        }
        println!("   Would deploy to: {}", config.deployment.target);
        return Ok(());
    }

    // Clone or update repository
    println!("📥 Cloning/updating repository...");
    RepoManager::ensure_repo(&config.repository, &repo_path)?;
    println!("✅ Repository ready at: {}", repo_path.display());

    // Run build if configured
    if !cli.skip_build {
        if let Some(build_config) = &config.build {
            Builder::build(build_config, &repo_path).await?;
        }
    } else {
        println!("⏭️  Skipping build step");
    }

    // Deploy
    Deployer::deploy(&config, &repo_path).await?;

    println!("🎉 Deployment completed successfully!");

    Ok(())
}

fn sanitize_repo_name(url: &str) -> String {
    url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("git@")
        .trim_end_matches(".git")
        .replace(":", "/")
        .replace("/", "_")
        .replace("\\", "_")
        .replace(" ", "_")
}
