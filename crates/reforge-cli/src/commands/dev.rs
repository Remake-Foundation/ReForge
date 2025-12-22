//! `reforge run dev` command - Development server with auto-restart

use notify_debouncer_mini::{new_debouncer, notify::RecursiveMode, DebounceEventResult};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::channel;
use std::time::Duration;
use tokio::sync::mpsc as tokio_mpsc;

pub async fn run(port: Option<u16>) -> anyhow::Result<()> {
    println!("🔥 Reforge dev server starting...");
    
    // Check if we're in a Reforge project
    if !Path::new("Cargo.toml").exists() {
        anyhow::bail!("Not a Cargo project. Run this command from your project root.");
    }

    // Set port override if provided
    if let Some(p) = port {
        std::env::set_var("REFORGE_PORT", p.to_string());
    }

    let (tx, mut rx) = tokio_mpsc::channel::<()>(1);

    // Spawn file watcher in a separate thread
    let watcher_tx = tx.clone();
    std::thread::spawn(move || {
        let (notify_tx, notify_rx) = channel();
        
        let mut debouncer = new_debouncer(
            Duration::from_millis(500),
            move |res: DebounceEventResult| {
                if let Ok(events) = res {
                    // Filter for relevant file changes
                    let relevant = events.iter().any(|e| {
                        let path = e.path.to_string_lossy();
                        (path.ends_with(".rs") || path.ends_with(".toml"))
                            && !path.contains("target")
                    });
                    
                    if relevant {
                        let _ = notify_tx.send(());
                    }
                }
            },
        ).expect("Failed to create file watcher");

        // Watch src directory
        debouncer
            .watcher()
            .watch(Path::new("src"), RecursiveMode::Recursive)
            .expect("Failed to watch src directory");

        // Watch Cargo.toml
        debouncer
            .watcher()
            .watch(Path::new("Cargo.toml"), RecursiveMode::NonRecursive)
            .ok();

        // Watch reforge.toml
        debouncer
            .watcher()
            .watch(Path::new("reforge.toml"), RecursiveMode::NonRecursive)
            .ok();

        println!("👀 Watching for changes in src/, Cargo.toml, reforge.toml");

        // Forward file change events to async channel
        loop {
            if notify_rx.recv().is_ok() {
                let _ = watcher_tx.blocking_send(());
            }
        }
    });

    // Initial build and run
    let mut child = build_and_run()?;

    // Handle file changes
    loop {
        tokio::select! {
            _ = rx.recv() => {
                println!();
                println!("🔄 Change detected, restarting...");
                
                // Kill the current process
                let _ = child.kill();
                let _ = child.wait();
                
                // Rebuild and restart
                child = build_and_run()?;
            }
            _ = tokio::signal::ctrl_c() => {
                println!();
                println!("👋 Shutting down...");
                let _ = child.kill();
                break;
            }
        }
    }

    Ok(())
}

fn build_and_run() -> anyhow::Result<Child> {
    println!("🔨 Building...");
    
    // Run cargo build
    let build_status = Command::new("cargo")
        .args(["build"])
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()?;

    if !build_status.success() {
        println!("❌ Build failed, waiting for changes...");
        // Return a dummy process that we can wait on
        return Ok(Command::new("cmd")
            .args(["/C", "echo Build failed"])
            .spawn()?);
    }

    println!("✅ Build successful");
    println!("🚀 Starting server...");
    println!();

    // Run the project
    let child = Command::new("cargo")
        .args(["run"])
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()?;

    Ok(child)
}
