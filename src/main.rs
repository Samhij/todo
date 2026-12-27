use clap::{CommandFactory, Parser, Subcommand};
use colored::Colorize;
use jiff::ZonedDateTime;
use jiff::civil::Date;
use samhij_todo_app::{
    HasVerbose, Task, Tasks, app_data_file, load_data, save_data, verbose_print,
};
use std::error::Error;

#[derive(Debug, Parser)]
#[command(name = "todo", version, author)]
struct Args {
    #[command(subcommand)]
    operation: Option<Operation>,

    #[arg(short, long)]
    verbose: bool,
}

impl HasVerbose for Args {
    fn is_verbose(&self) -> bool {
        self.verbose
    }
}

#[derive(Debug, Subcommand)]
enum Operation {
    /// Add one or more tasks by name.
    Add {
        /// Names of the tasks to create.
        #[arg(required = true)]
        names: Vec<String>,

        /// Due date in YYYY-MM-DD format.
        #[arg(long)]
        due: Option<Date>,
    },
    /// Remove tasks by their numeric IDs.
    Remove {
        /// IDs of the tasks to delete.
        #[arg(required = true)]
        ids: Vec<u32>,
    },
    /// Mark tasks as done by their numeric IDs.
    Done {
        /// IDs of the tasks to mark as done.
        #[arg(required = true)]
        ids: Vec<u32>,
    },
    /// Mark tasks as undone by their numeric IDs.
    Undone {
        /// IDs of the tasks to mark as undone
        #[arg(required = true)]
        ids: Vec<u32>,
    },
    /// Clear tasks that are marked as done.
    Clear,
    /// List all tasks.
    List,
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = Args::parse();
    let operation = args.operation.take().unwrap_or(Operation::List);

    let data_file = match app_data_file("tasks.json") {
        Some(data_file) => data_file,
        None => return Err("Unable to read data file".into()),
    };

    match operation {
        Operation::Add { names, due } => {
            let mut tasks: Tasks = load_data(&data_file)?;
            for name in names {
                if args.verbose {
                    verbose_print(&args, &format!("Adding task \"{}\"", name));
                }
                tasks.tasks.push(Task::new(name, false, due));
            }
            save_data(&data_file, &tasks)?;
        }

        Operation::Remove { ids } => {
            let mut tasks: Tasks = load_data(&data_file)?;
            let mut i = 1;
            tasks.tasks.retain(|task| {
                let should_remove = ids.contains(&i);
                if should_remove {
                    verbose_print(&args, &format!("Removing task: \"{}\"", task.name));
                }
                i += 1;
                !should_remove
            });
            save_data(&data_file, &tasks)?;
        }

        ref op @ (Operation::Done { ref ids } | Operation::Undone { ref ids }) => {
            let is_done = matches!(op, Operation::Done { .. });
            let mut tasks: Tasks = load_data(&data_file)?;
            for (i, task) in (1..).zip(tasks.tasks.iter_mut()) {
                if ids.contains(&i) {
                    task.is_done = is_done;
                    let msg = if is_done {
                        format!("Done: {}", task.name)
                    } else {
                        format!("Marked task \"{}\" as undone", task.name)
                    };
                    verbose_print(&args, &msg);
                }
            }
            save_data(&data_file, &tasks)?;
        }

        Operation::Clear => {
            let mut tasks: Tasks = load_data(&data_file)?;
            tasks.tasks.retain(|task| {
                if task.is_done {
                    verbose_print(&args, &format!("Cleared: {}", task.name));
                    false
                } else {
                    true
                }
            });
            save_data(&data_file, &tasks)?;
        }

        Operation::List => {
            let tasks: Tasks = load_data(&data_file)?;
            let today = ZonedDateTime::now().date();

            if tasks.tasks.is_empty() {
                println!("{}", "No tasks found".red());
                Args::command().print_help()?;
                return Ok(());
            }

            for (idx, task) in tasks.tasks.iter().enumerate() {
                let i = idx + 1;
                let prefix = if task.is_done { "[X]" } else { "[ ]" };

                let mut line = format!("{i}. {prefix} {}", task.name);
                if let Some(due) = task.due_date {
                    line.push_str(&format!(" (due {due})"));
                }

                let is_overdue = task
                    .due_date
                    .is_some_and(|due| due < today && !task.is_done);
                if is_overdue {
                    println!("{}", line.red());
                } else if task.is_done {
                    println!("{}", line.green());
                } else {
                    println!("{}", line);
                }
            }
        }
    }

    Ok(())
}
