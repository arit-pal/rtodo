mod cli;
mod storage;
mod task;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use task::Task;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut tasks = storage::load_tasks()?;

    match cli.command {
        Commands::Add { title } => {
            let next_id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            let new_task = Task::new(next_id, title.clone());

            tasks.push(new_task);
            storage::save_tasks(&tasks)?;

            println!("Added task {}: '{}'", next_id, title);
        }

        Commands::List { pending, completed } => {
            if tasks.is_empty() {
                println!("No tasks found. Enjoy your day!");
                return Ok(());
            }

            println!("{:<5} | {:<12} | {}", "ID", "Status", "Title");
            println!("{:-<5}-+-{:-<12}-+-{:-<30}", "", "", "");

            for task in &tasks {
                if pending && task.completed {
                    continue;
                }
                if completed && !task.completed {
                    continue;
                }

                let status = if task.completed {
                    "[x] Done"
                } else {
                    "[ ] Pending"
                };
                println!("{:<5} | {:<12} | {}", task.id, status, task.title);
            }
        }

        Commands::Done { id } => {
            if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
                if task.completed {
                    println!("Task {} is already completed.", id);
                } else {
                    task.completed = true;
                    storage::save_tasks(&tasks)?;
                    println!("Marked task {} as completed!", id);
                }
            } else {
                println!("Task with ID {} not found.", id);
            }
        }

        Commands::Delete { id } => {
            let initial_len = tasks.len();
            tasks.retain(|t| t.id != id);

            if tasks.len() < initial_len {
                storage::save_tasks(&tasks)?;
                println!("Deleted task {}.", id);
            } else {
                println!("Task with ID {} not found.", id);
            }
        }
    }

    Ok(())
}
