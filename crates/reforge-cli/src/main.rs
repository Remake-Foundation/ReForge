//! Reforge CLI - Command line tools for the Reforge framework

mod commands;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "reforge")]
#[command(author, version, about = "🔥 Reforge - A batteries-included Rust web framework", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new Reforge project
    New {
        /// Project name
        name: String,
    },
    /// Run commands (dev server, tests, etc.)
    #[command(subcommand)]
    Run(RunCommands),
    /// Build the project for production
    Build {
        /// Build in release mode
        #[arg(short, long)]
        release: bool,
    },
    /// Generate a new component
    #[command(subcommand)]
    Generate(GenerateCommands),
    /// Database commands
    #[command(subcommand)]
    Db(DbCommands),
}

#[derive(Subcommand)]
enum RunCommands {
    /// Run the project in development mode with auto-restart
    Dev {
        /// Port to run on (overrides reforge.toml)
        #[arg(short, long)]
        port: Option<u16>,
    },
    /// Run the project in production mode
    Prod,
}

#[derive(Subcommand)]
enum DbCommands {
    /// Run pending migrations
    Migrate,
    /// Revert the last migration
    Rollback,
    /// Reset the database
    Reset,
}

#[derive(Subcommand)]
enum GenerateCommands {
    /// Generate a new route module
    Route { name: String },
    /// Generate a new model
    Model { name: String },
    /// Generate a new service
    Service { name: String },
    /// Generate a new repository
    Repo { name: String },
    /// Generate a new migration
    Migration { name: String },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::New { name } => {
            commands::new_project::run(&name)?;
        }
        Commands::Run(cmd) => match cmd {
            RunCommands::Dev { port } => {
                commands::dev::run(port).await?;
            }
            RunCommands::Prod => {
                commands::build::run(true)?;
                println!("🚀 Run with: ./target/release/<your-app>");
            }
        },
        Commands::Build { release } => {
            commands::build::run(release)?;
        }
        Commands::Generate(cmd) => match cmd {
            GenerateCommands::Route { name } => commands::generate::route(&name)?,
            GenerateCommands::Model { name } => commands::generate::model(&name)?,
            GenerateCommands::Service { name } => commands::generate::service(&name)?,
            GenerateCommands::Repo { name } => commands::generate::repo(&name)?,
            GenerateCommands::Migration { name } => commands::generate::migration(&name)?,
        },
        Commands::Db(cmd) => match cmd {
            DbCommands::Migrate => commands::migrate::run(true, false)?,
            DbCommands::Rollback => commands::migrate::run(false, true)?,
            DbCommands::Reset => {
                println!("⚠️  This will drop and recreate the database. Use sqlx database reset.");
            }
        },
    }

    Ok(())
}
