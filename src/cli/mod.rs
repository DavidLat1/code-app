use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::fs;
use std::io::{self, Write};
use anyhow::{anyhow, bail, Context, Result};
use crate::session::{Session, SessionManager};
use crate::storage::Storage;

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

        #[arg(short, long, help = "Export format: json", default_value = "json")]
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

        #[arg(long, default_value = "claude", help = "Agent CLI to launch (claude or codex)")]
        agent: String,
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
            let working_directory = dir.canonicalize()
                .with_context(|| format!("Working directory does not exist: {}", dir.display()))?;
            if !working_directory.is_dir() {
                bail!("Working path is not a directory: {}", working_directory.display());
            }
            let manager = session_manager()?;
            let mut session = manager.create_session(name, working_directory)?;
            if let Some(description) = description {
                session.description = description;
                manager.update_session(session.clone())?;
            }
            println!("Created session: {} ({})", session.name, session.id);
        }
        Commands::List { detailed } => {
            let manager = session_manager()?;
            let mut sessions = manager.get_all_sessions();
            sessions.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
            if sessions.is_empty() {
                println!("No sessions found.");
            }
            for session in sessions {
                if detailed {
                    println!("{} ({})\n  Directory: {}\n  Description: {}\n  Updated: {}",
                        session.name, session.id, session.working_directory.display(),
                        session.description, session.updated_at.format("%Y-%m-%d %H:%M:%S UTC"));
                } else {
                    println!("{} ({})", session.name, session.id);
                }
            }
        }
        Commands::Show { session } => {
            let manager = session_manager()?;
            let selected = resolve_session(&manager, &session)?;
            println!("{} ({})", selected.name, selected.id);
            println!("  Description: {}", selected.description);
            println!("  Directory: {}", selected.working_directory.display());
            println!("  Created: {}", selected.created_at.format("%Y-%m-%d %H:%M:%S UTC"));
            println!("  Updated: {}", selected.updated_at.format("%Y-%m-%d %H:%M:%S UTC"));
            println!("  Last active: {}", selected.last_active.map(|date| date.format("%Y-%m-%d %H:%M:%S UTC").to_string()).unwrap_or_else(|| "Never".to_string()));
            println!("  Tags: {}", if selected.tags.is_empty() { "None".to_string() } else { selected.tags.join(", ") });
            println!("  Commands: {}", selected.metadata.total_commands);
            println!("  Tokens: {}", selected.metadata.total_tokens);
            println!("  Git commits: {}", selected.metadata.git_commits);
            println!("  Files changed: {}", selected.metadata.files_changed);
            println!("  Duration: {} seconds", selected.metadata.duration_seconds);
            println!("  Tools: {}", if selected.metadata.tools_used.is_empty() { "None".to_string() } else { selected.metadata.tools_used.join(", ") });
        }
        Commands::Delete { session, force } => {
            let manager = session_manager()?;
            let selected = resolve_session(&manager, &session)?;
            if !force {
                print!("Delete session '{}' ({})? [y/N] ", selected.name, selected.id);
                io::stdout().flush().context("Could not display confirmation prompt")?;
                let mut answer = String::new();
                io::stdin().read_line(&mut answer).context("Could not read confirmation")?;
                if !matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
                    println!("Deletion cancelled.");
                    return Ok(());
                }
            }
            manager.delete_session(selected.id)?;
            println!("Deleted session '{}' ({}).", selected.name, selected.id);
        }
        Commands::Export { session, output, format } => {
            if !format.eq_ignore_ascii_case("json") {
                bail!("Unsupported export format '{}'. Only JSON is supported.", format);
            }
            let manager = session_manager()?;
            let selected = resolve_session(&manager, &session)?;
            let json = serde_json::to_vec_pretty(&selected).context("Could not encode session as JSON")?;
            fs::write(&output, json).with_context(|| format!("Could not write export file: {}", output.display()))?;
            println!("Exported session '{}' to {}.", selected.name, output.display());
        }
        Commands::Import { input } => {
            let contents = fs::read(&input).with_context(|| format!("Could not read import file: {}", input.display()))?;
            let manager = session_manager()?;
            if let Ok(session) = serde_json::from_slice::<Session>(&contents) {
                manager.update_session(session.clone()).context("Could not save imported session")?;
                println!("Imported session '{}' ({}).", session.name, session.id);
            } else {
                let sessions = serde_json::from_slice::<Vec<Session>>(&contents)
                    .with_context(|| format!("Import file is not valid session JSON: {}", input.display()))?;
                if sessions.is_empty() {
                    println!("No sessions found in import file.");
                }
                for session in sessions {
                    manager.update_session(session.clone()).context("Could not save imported session")?;
                    println!("Imported session '{}' ({}).", session.name, session.id);
                }
            }
        }
        Commands::Start { session, agent } => {
            let agent = if agent == "claude" {
                std::env::var("CODE_APP_AGENT").unwrap_or(agent)
            } else {
                agent
            };
            if agent != "claude" && agent != "codex" {
                bail!("Unsupported agent CLI '{}'. Choose 'claude' or 'codex'.", agent);
            }
            let manager = session_manager()?;
            let mut selected = resolve_session(&manager, &session)?;
            if !selected.working_directory.is_dir() {
                bail!("Session working directory does not exist or is not a directory: {}", selected.working_directory.display());
            }
            selected.update_activity();
            manager.update_session(selected.clone())?;
            let status = Command::new(&agent)
                .current_dir(&selected.working_directory)
                .status()
                .with_context(|| format!("Could not start '{}'. Make sure the {} CLI is installed and available on PATH.", agent, agent))?;
            if !status.success() {
                bail!("{} exited with status {}", agent, status);
            }
        }
        Commands::Stats { session } => {
            let manager = session_manager()?;
            if let Some(selector) = session {
                let selected = resolve_session(&manager, &selector)?;
                print_stats(&[selected], true);
            } else {
                print_stats(&manager.get_all_sessions(), false);
            }
        }
    }
    Ok(())
}

fn print_stats(sessions: &[Session], single: bool) {
    let title = if single { format!("Statistics for {}", sessions[0].name) } else { "Overall statistics".to_string() };
    println!("{}", title);
    println!("  Sessions: {}", sessions.len());
    println!("  Commands: {}", sessions.iter().map(|session| session.metadata.total_commands).sum::<u64>());
    println!("  Tokens: {}", sessions.iter().map(|session| session.metadata.total_tokens).sum::<u64>());
    println!("  Git commits: {}", sessions.iter().map(|session| session.metadata.git_commits as u64).sum::<u64>());
    println!("  Files changed: {}", sessions.iter().map(|session| session.metadata.files_changed as u64).sum::<u64>());
    println!("  Duration: {} seconds", sessions.iter().map(|session| session.metadata.duration_seconds).sum::<u64>());
}

fn session_manager() -> Result<SessionManager> {
    let storage = Arc::new(Storage::new().context("Could not initialize session storage")?);
    let manager = SessionManager::new(storage);
    manager.load_sessions().context("Could not load sessions from storage")?;
    Ok(manager)
}

fn resolve_session(manager: &SessionManager, selector: &str) -> Result<Session> {
    if let Ok(id) = selector.parse() {
        return manager.get_session(id)
            .ok_or_else(|| anyhow!("No session found with ID '{}'. Run 'code-app list' to see sessions.", selector));
    }
    let mut matching: Vec<Session> = manager.get_all_sessions().into_iter()
        .filter(|item| item.name == selector)
        .collect();
    match matching.len() {
        0 => bail!("No session found with name '{}'. Run 'code-app list' to see sessions.", selector),
        1 => Ok(matching.remove(0)),
        _ => bail!("More than one session is named '{}'. Start it by ID instead.", selector),
    }
}

// change 007 - Add session details, deletion, JSON import/export, and statistics
