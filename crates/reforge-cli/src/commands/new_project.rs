//! `reforge new` command - Create a new Reforge project

use std::fs;
use std::path::Path;

pub fn run(name: &str) -> anyhow::Result<()> {
    println!("🔥 Creating new Reforge project: {}", name);

    let project_dir = Path::new(name);
    
    if project_dir.exists() {
        anyhow::bail!("Directory '{}' already exists", name);
    }

    // Create directory structure
    fs::create_dir_all(project_dir.join("src/routes"))?;
    fs::create_dir_all(project_dir.join("src/models"))?;
    fs::create_dir_all(project_dir.join("src/services"))?;
    fs::create_dir_all(project_dir.join("src/repositories"))?;
    fs::create_dir_all(project_dir.join("src/middleware"))?;
    fs::create_dir_all(project_dir.join("migrations"))?;
    fs::create_dir_all(project_dir.join("tests/common"))?;
    fs::create_dir_all(project_dir.join("tests/integration"))?;

    // Cargo.toml
    fs::write(
        project_dir.join("Cargo.toml"),
        format!(
            r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]
reforge = {{ git = "https://github.com/Daumas-hugo/reforge" }}
tokio = {{ version = "1", features = ["full"] }}
serde = {{ version = "1", features = ["derive"] }}
"#,
            name
        ),
    )?;

    // reforge.toml
    fs::write(
        project_dir.join("reforge.toml"),
        r#"# Reforge configuration
host = "127.0.0.1"
port = 3000
env = "development"

# Uncomment to configure database
# database_url = "postgres://user:pass@localhost/db"
"#,
    )?;

    // .env.example
    fs::write(
        project_dir.join(".env.example"),
        r#"# Environment variables
REFORGE_ENV=development
REFORGE_PORT=3000
# DATABASE_URL=postgres://user:pass@localhost/db
# JWT_SECRET=your-secret-here
"#,
    )?;

    // .gitignore
    fs::write(
        project_dir.join(".gitignore"),
        r#"/target
.env
*.log
"#,
    )?;

    // src/main.rs
    fs::write(
        project_dir.join("src/main.rs"),
        r#"use reforge::prelude::*;

mod config;
mod errors;
mod routes;
mod models;
mod services;
mod repositories;
mod middleware;

#[tokio::main]
async fn main() -> Result<()> {
    Reforge::new()
        .with_config()
        .with_tracing()
        .with_routes(routes::register)
        .run()
        .await
}
"#,
    )?;

    // src/config.rs
    fs::write(
        project_dir.join("src/config.rs"),
        r#"use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    // Add your custom config fields here
}
"#,
    )?;

    // src/errors.rs
    fs::write(
        project_dir.join("src/errors.rs"),
        r#"use reforge::prelude::*;

// Re-export AppError for convenience
pub use reforge::AppError;

// Add custom error types here if needed
"#,
    )?;

    // src/routes/mod.rs
    fs::write(
        project_dir.join("src/routes/mod.rs"),
        r#"mod health;

use reforge::Reforge;

pub fn register(app: Reforge) -> Reforge {
    app.get("/health", health::check)
}
"#,
    )?;

    // src/routes/health.rs
    fs::write(
        project_dir.join("src/routes/health.rs"),
        r#"use reforge::prelude::*;

pub async fn check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "service": env!("CARGO_PKG_NAME"),
        "version": env!("CARGO_PKG_VERSION")
    }))
}
"#,
    )?;

    // src/models/mod.rs
    fs::write(project_dir.join("src/models/mod.rs"), "// Add your models here\n")?;

    // src/services/mod.rs
    fs::write(project_dir.join("src/services/mod.rs"), "// Add your services here\n")?;

    // src/repositories/mod.rs
    fs::write(project_dir.join("src/repositories/mod.rs"), "// Add your repositories here\n")?;

    // src/middleware/mod.rs
    fs::write(project_dir.join("src/middleware/mod.rs"), "// Add your middleware here\n")?;

    // tests/common/mod.rs
    fs::write(
        project_dir.join("tests/common/mod.rs"),
        r#"// Test utilities and helpers
"#,
    )?;

    // README.md
    fs::write(
        project_dir.join("README.md"),
        format!(
            r#"# {}

A web application built with [Reforge](https://github.com/Daumas-hugo/reforge).

## Getting Started

```bash
# Run in development mode (with auto-restart)
reforge run dev

# Or run directly
cargo run
```

## Project Structure

```
src/
├── main.rs          # Application entry point
├── config.rs        # Configuration struct
├── errors.rs        # Error handling
├── routes/          # HTTP handlers
├── models/          # Data structures
├── services/        # Business logic
├── repositories/    # Database access
└── middleware/      # Custom middleware
```

## Available Commands

```bash
reforge run dev                  # Development server with auto-restart
reforge build --release          # Production build
reforge generate route <name>    # Generate a new route
reforge generate model <name>    # Generate a new model
reforge db migrate               # Run database migrations
```
"#,
            name
        ),
    )?;

    println!("✅ Project created successfully!");
    println!();
    println!("  cd {}", name);
    println!("  reforge run dev");
    println!();

    Ok(())
}
