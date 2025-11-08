# Fastup - Deployment Tool

A Rust-based deployment tool that reads YAML configuration files and deploys repositories to various targets.

## Features

- 📦 **Repository Management**: Automatically clones or updates repositories from Git
- 🔨 **Build Support**: Optional build steps before deployment
- 🚀 **Multiple Deployment Types**:
  - Docker deployments
  - Kubernetes deployments
  - SSH-based deployments
  - Local deployments
  - Custom script deployments
- ⚙️ **Flexible Configuration**: YAML-based configuration with environment variables
- 🔍 **Dry Run Mode**: Test deployments without making changes

## Installation

```bash
# Clone the repository
git clone <your-repo-url>
cd fastup

# Build the project
cargo build --release

# Install globally (optional)
cargo install --path .
```

## Usage

### Basic Usage

```bash
# Use default config file (deploy.yaml)
fastup

# Specify a custom config file
fastup --config my-deploy.yaml

# Specify a custom working directory
fastup --config deploy.yaml --work-dir /tmp/my-deployments

# Skip build step
fastup --skip-build

# Dry run (test without deploying)
fastup --dry-run
```

### Configuration File Structure

The tool expects a YAML configuration file with the following structure:

```yaml
repository:
  url: "https://github.com/username/repo.git"
  branch: "main"
  token: "optional-token"  # For private repos
  ssh_key: "~/.ssh/id_rsa"  # For SSH-based auth

deployment:
  type: docker  # docker, kubernetes, ssh, local, custom
  target: "production-server"
  options:
    image_name: "my-app"
    dockerfile: "Dockerfile"

build:
  command: "cargo build --release"
  working_dir: "."
  env:
    RUST_BACKTRACE: "1"

environment:
  NODE_ENV: "production"
```

### Deployment Types

#### Docker Deployment

```yaml
deployment:
  type: docker
  target: "production"
  options:
    image_name: "my-app"
    dockerfile: "Dockerfile"
    registry: "registry.example.com"  # Optional
    deploy_command: "docker-compose up -d"  # Optional
```

#### Kubernetes Deployment

```yaml
deployment:
  type: kubernetes
  target: "my-cluster"
  options:
    namespace: "production"
    manifest: "k8s"  # Directory with K8s manifests
```

#### SSH Deployment

```yaml
deployment:
  type: ssh
  target: "user@example.com"
  options:
    deploy_path: "/opt/my-app"
    remote_command: "systemctl restart my-app"
```

#### Local Deployment

```yaml
deployment:
  type: local
  target: "local"
  options:
    command: "npm start"
```

#### Custom Deployment

```yaml
deployment:
  type: custom
  target: "custom"
  options:
    script: "scripts/deploy.sh"  # Path to script in repo
```

## Example Configuration Files

See the example files in the repository:
- `deploy.example.yaml` - Docker deployment example
- `deploy.kubernetes.example.yaml` - Kubernetes deployment example
- `deploy.ssh.example.yaml` - SSH deployment example

## Requirements

- Rust 1.70+ (for building)
- Git (for repository operations)
- Docker (for Docker deployments)
- kubectl (for Kubernetes deployments)
- SSH/rsync (for SSH deployments)

## Project Structure

```
fastup/
├── src/
│   ├── main.rs          # CLI application entry point
│   ├── config.rs        # Configuration structures and parsing
│   ├── repository.rs    # Git repository management
│   ├── deployer.rs      # Deployment logic
│   └── build.rs         # Build step execution
├── Cargo.toml           # Rust dependencies
└── README.md            # This file
```

## Development

```bash
# Run in development mode
cargo run -- --config deploy.example.yaml

# Run tests
cargo test

# Build for release
cargo build --release
```

## License

MIT License

