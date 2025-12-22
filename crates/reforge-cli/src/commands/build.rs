//! `forge build` command

use std::process::{Command, Stdio};

pub fn run(release: bool) -> anyhow::Result<()> {
    println!("🔨 Building project...");

    let mut args = vec!["build"];
    if release {
        args.push("--release");
        println!("   Mode: release");
    } else {
        println!("   Mode: debug");
    }

    let status = Command::new("cargo")
        .args(&args)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()?;

    if status.success() {
        println!("✅ Build successful!");
        if release {
            println!("   Binary: target/release/<your-app>");
        } else {
            println!("   Binary: target/debug/<your-app>");
        }
    } else {
        anyhow::bail!("Build failed");
    }

    Ok(())
}
