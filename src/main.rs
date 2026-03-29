mod commands;
mod config;
mod formatter;
mod vault;

use anyhow::Result;
use clap::{Parser, Subcommand};
use config::Config;

#[derive(Parser)]
#[command(name = "taskvault")]
#[command(about = "CLI bridge between an Obsidian vault and the terminal")]
#[command(version)]
struct Cli {
    /// Initialize default config
    #[arg(long)]
    init: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// List tasks (active by default)
    Tasks {
        /// Show all tasks including completed
        #[arg(short, long)]
        all: bool,
    },

    /// List recent outputs
    Outputs {
        /// Number of outputs to show
        #[arg(short, long, default_value = "15")]
        limit: usize,
    },

    /// List projects
    Projects,

    /// Show a note's contents
    Show {
        /// Category: task, output, or project
        category: String,
        /// Note name (fuzzy matched)
        name: String,
    },

    /// Create a new task
    #[command(name = "new-task")]
    NewTask {
        /// Task name
        name: String,
        /// Associated project
        #[arg(short, long)]
        project: Option<String>,
    },

    /// Create a new output
    #[command(name = "new-output")]
    NewOutput {
        /// Output name
        name: String,
        /// Associated project
        #[arg(short, long)]
        project: Option<String>,
    },

    /// Mark a task as done
    Done {
        /// Task name (fuzzy matched)
        name: String,
    },

    /// Set a task's status
    Status {
        /// Task name (fuzzy matched)
        name: String,
        /// New status (active, blocked, paused, done)
        new_status: String,
    },

    /// Search across tasks, outputs, and projects
    Search {
        /// Search query
        query: String,
    },

    /// Vault summary dashboard
    Summary,

    /// Open a note in the default app
    Open {
        /// Category: task, output, or project
        category: String,
        /// Note name (fuzzy matched)
        name: String,
    },

    /// Edit a note in $EDITOR
    Edit {
        /// Category: task, output, or project
        category: String,
        /// Note name (fuzzy matched)
        name: String,
    },

    /// Print the file path of a note
    Path {
        /// Category: task, output, or project
        category: String,
        /// Note name (fuzzy matched)
        name: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.init {
        return Config::init_default();
    }

    let config = Config::load()?;

    match cli.command {
        Some(Commands::Tasks { all }) => commands::list_tasks(&config, all),
        Some(Commands::Outputs { limit }) => commands::list_outputs(&config, limit),
        Some(Commands::Projects) => commands::list_projects(&config),
        Some(Commands::Show { category, name }) => commands::show_note(&config, &category, &name),
        Some(Commands::NewTask { name, project }) => {
            commands::new_task(&config, &name, project.as_deref())
        }
        Some(Commands::NewOutput { name, project }) => {
            commands::new_output(&config, &name, project.as_deref())
        }
        Some(Commands::Done { name }) => commands::mark_done(&config, &name),
        Some(Commands::Status { name, new_status }) => {
            commands::set_status(&config, &name, &new_status)
        }
        Some(Commands::Search { query }) => commands::search_notes(&config, &query),
        Some(Commands::Summary) => commands::summary(&config),
        Some(Commands::Open { category, name }) => commands::open_note(&config, &category, &name),
        Some(Commands::Edit { category, name }) => commands::edit_note(&config, &category, &name),
        Some(Commands::Path { category, name }) => commands::path_note(&config, &category, &name),
        None => commands::summary(&config),
    }
}
