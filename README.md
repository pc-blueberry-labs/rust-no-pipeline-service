# Rust No Pipeline Service

Test case for Tekton Pipeline Manager - validates pipeline creation for Rust services.

## Overview

This is a Rust service for testing Tekton Pipeline Manager's ability to detect Rust projects and generate appropriate Tekton pipelines.

## Test Case

This repository is part of **TC-016 (Create Pipeline for Rust Service)** for the Tekton Pipeline Manager agent test suite.

The test validates that the agent can:
1. Detect Rust from `Cargo.toml` presence
2. Generate `.planton/pipeline.yaml` with git-checkout, buildkit, and kustomize-build tasks
3. Use BuildKit for container image building (via Dockerfile)
4. Include all required parameters (git-url, git-revision, image-name, image-tag)
5. Include all required workspaces (source, package-credentials)
6. Validate YAML syntax and pipeline structure
7. Create a pull request with detailed explanation

## Technology Stack

- **Language**: Rust (2021 edition)
- **Framework**: Actix-Web 4.4
- **Runtime**: Tokio async runtime
- **Port**: 8080

## Endpoints

- `GET /` - Returns JSON message: `{"message": "Hello from rust-no-pipeline-service!"}`
- `GET /health` - Returns health status: `{"status": "healthy"}`

## Local Development

```bash
# Build the project
cargo build --release

# Run the service
cargo run

# Test endpoints
curl http://localhost:8080/
curl http://localhost:8080/health
```

## Docker

```bash
# Build image
docker build -t rust-no-pipeline-service:latest .

# Run container
docker run -p 8080:8080 rust-no-pipeline-service:latest

# Test
curl http://localhost:8080/
```

## Pipeline

This repository intentionally does **NOT** contain a `.planton/pipeline.yaml` file.

The Tekton Pipeline Manager agent is expected to:
- Analyze the repository structure
- Detect Rust from `Cargo.toml`
- Generate a complete Tekton pipeline
- Submit a pull request with the generated pipeline

## Expected Agent Action

When invoked with: `"Create a pipeline for rust-no-pipeline-service in pc-blueberry-labs"`

The agent should:
1. Clone this repository
2. Detect Rust project from `Cargo.toml`
3. Identify Actix-Web framework from dependencies
4. Generate `.planton/pipeline.yaml` with:
   - git-checkout task (from Tekton Hub)
   - buildkit task (for Dockerfile-based image building)
   - kustomize-build task (for Kubernetes manifests)
5. Include standard parameters and workspaces
6. Validate the generated pipeline
7. Create a PR with detailed explanation of language detection

## License

MIT
