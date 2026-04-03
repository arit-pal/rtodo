use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rtodo")]
#[command(about = "A fast, lightweight CLI task manager", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Add {
        title: String,
    },
    List {
        #[arg(long, conflicts_with = "completed")]
        pending: bool,
        #[arg(long, conflicts_with = "pending")]
        completed: bool,
    },
    Done {
        id: u32,
    },
    Delete {
        id: u32,
    },
}
