use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Main configuration structure for the deployment tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Source repository information
    pub repository: Repository,
    
    /// Deployment configuration
    pub deployment: Deployment,
    
    /// Optional environment variables
    #[serde(default)]
    pub environment: HashMap<String, String>,
    
    /// Optional build steps before deployment
    #[serde(default)]
    pub build: Option<BuildConfig>,
}

/// Repository configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Repository {
    /// Repository URL (SSH or HTTPS)
    pub url: String,
    
    /// Branch, tag, or commit to checkout
    #[serde(default = "default_branch")]
    pub branch: String,
    
    /// Optional authentication token
    pub token: Option<String>,
    
    /// Optional SSH key path
    pub ssh_key: Option<String>,
}

fn default_branch() -> String {
    "main".to_string()
}

/// Deployment configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deployment {
    /// Deployment type
    #[serde(rename = "type")]
    pub deployment_type: DeploymentType,
    
    /// Deployment target (e.g., server address, Kubernetes namespace)
    pub target: String,
    
    /// Optional deployment-specific configuration
    #[serde(default)]
    pub options: HashMap<String, String>,
}

/// Supported deployment types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeploymentType {
    /// Docker deployment
    Docker,
    /// Kubernetes deployment
    Kubernetes,
    /// SSH-based deployment
    Ssh,
    /// Local deployment (for testing)
    Local,
    /// Custom deployment script
    Custom,
}

/// Build configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildConfig {
    /// Build command to run
    pub command: String,
    
    /// Working directory for build (relative to repo root)
    #[serde(default)]
    pub working_dir: Option<String>,
    
    /// Environment variables for build
    #[serde(default)]
    pub env: HashMap<String, String>,
}

impl Config {
    /// Load configuration from a YAML file
    pub fn from_file(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = serde_yaml::from_str(&content)?;
        Ok(config)
    }
}

