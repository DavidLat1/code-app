use clap::{Parser, Subcommand};
use std::path::PathBuf;
use anyhow::Result;

#[derive(Parser, Debug)]
#[command(name = "code-app")]
#[command(about = "Code App - Coding Session Manager", long_about = None)]
#[command(version)]
pub struct Cli {
    #[arg(short, long, help = "Print version")]
    pub version: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Create a new coding session
    New {
        #[arg(short, long, help = "Session name")]
        name: String,

        #[arg(short, long, help = "Working directory", default_value = ".")]
        dir: PathBuf,

        #[arg(short, long, help = "Description")]
        description: Option<String>,
    },

    /// List all sessions
    List {
        #[arg(short, long, help = "Show detailed info")]
        detailed: bool,
    },

    /// Show session details
    Show {
        #[arg(help = "Session ID or name")]
        session: String,
    },

    /// Delete a session
    Delete {
        #[arg(help = "Session ID or name")]
        session: String,

        #[arg(short, long, help = "Force delete without confirmation")]
        force: bool,
    },

    /// Export session data
    Export {
        #[arg(help = "Session ID or name")]
        session: String,

        #[arg(short, long, help = "Output file")]
        output: PathBuf,

        #[arg(short, long, help = "Format: json, msgpack", default_value = "json")]
        format: String,
    },

    /// Import session data
    Import {
        #[arg(help = "Input file")]
        input: PathBuf,
    },

    /// Start a session (launch CLI integration)
    Start {
        #[arg(help = "Session ID or name")]
        session: String,
    },

    /// Show statistics
    Stats {
        #[arg(help = "Session ID or name (optional, shows all if omitted)")]
        session: Option<String>,
    },
}

impl Cli {
    pub fn parse() -> Self {
        <Self as Parser>::parse()
    }
}

pub fn handle_command(cmd: Commands) -> Result<()> {
    match cmd {
        Commands::New { name, dir, description } => {
            println!("Creating new session: {}", name);
            println!("Directory: {}", dir.display());
            if let Some(desc) = description {
                println!("Description: {}", desc);
            }
            // TODO: Implement session creation via storage
        }
        Commands::List { detailed } => {
            println!("Listing sessions (detailed: {})", detailed);
            // TODO: Implement listing
        }
        Commands::Show { session } => {
            println!("Showing session: {}", session);
        }
        Commands::Delete { session, force } => {
            println!("Deleting session: {} (force: {})", session, force);
        }
        Commands::Export { session, output, format } => {
            println!("Exporting session {} to {} ({})", session, output.display(), format);
        }
        Commands::Import { input } => {
            println!("Importing from {}", input.display());
        }
        Commands::Start { session } => {
            println!("Starting session: {}", session);
        }
        Commands::Stats { session } => {
            if let Some(s) = session {
                println!("Stats for session: {}", s);
            } else {
                println!("Overall statistics");
            }
        }
    }
    Ok(())
}

// change 005 - CLI module with clap for command-line interface