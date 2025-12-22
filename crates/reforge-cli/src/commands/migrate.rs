//! `forge migrate` command

use std::process::{Command, Stdio};

pub fn run(run_migrations: bool, revert: bool) -> anyhow::Result<()> {
    if !run_migrations && !revert {
        println!("Usage:");
        println!("  forge migrate --run     Run pending migrations");
        println!("  forge migrate --revert  Revert the last migration");
        return Ok(());
    }

    // Check if sqlx-cli is installed
    let sqlx_check = Command::new("sqlx")
        .arg("--version")
        .output();

    if sqlx_check.is_err() {
        println!("⚠️  sqlx-cli not found. Install it with:");
        println!("   cargo install sqlx-cli");
        anyhow::bail!("sqlx-cli not installed");
    }

    if run_migrations {
        println!("🗄️  Running migrations...");
        
        let status = Command::new("sqlx")
            .args(["migrate", "run"])
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()?;

        if status.success() {
            println!("✅ Migrations applied successfully!");
        } else {
            anyhow::bail!("Migration failed");
        }
    }

    if revert {
        println!("🗄️  Reverting last migration...");
        
        let status = Command::new("sqlx")
            .args(["migrate", "revert"])
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()?;

        if status.success() {
            println!("✅ Migration reverted successfully!");
        } else {
            anyhow::bail!("Revert failed");
        }
    }

    Ok(())
}
