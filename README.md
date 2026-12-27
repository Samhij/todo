# todo

A simple command-line todo app written in Rust. Tasks are stored as JSON in the user data directory and listed with IDs,
completion status, and optional due dates.

## Features

- Add one or more tasks, with an optional due date
- Mark tasks done or undone by ID
- Remove tasks by ID, or clear every completed task
- Color-coded list output: done tasks in green, overdue tasks in red
- Verbose mode for add, remove, done, undone, and clear
- Running `todo` with no subcommand lists tasks

## Installation

Requires [Rust](https://www.rust-lang.org/tools/install) 1.85 or later (edition 2024).

From crates.io:

```bash
cargo install samhij-todo-app
```

From a local clone:

```bash
git clone https://github.com/Samhij/todo.git
cd todo
cargo install --path .
```

Or build without installing:

```bash
cargo build --release
./target/release/todo --help
```

The crate name is `samhij-todo-app`. The installed binary is named `todo`.

## Usage

```text
Usage: todo [OPTIONS] [COMMAND]

Commands:
  add     Add one or more tasks by name
  remove  Remove tasks by their numeric IDs
  done    Mark tasks as done by their numeric IDs
  undone  Mark tasks as undone by their numeric IDs
  clear   Clear tasks that are marked as done
  list    List all tasks
  help    Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose
  -h, --help     Print help
  -V, --version  Print version
```

### Add tasks

**Multi-word tasks are to be wrapped in quotes, otherwise they are interpreted as multiple single-word tasks.**

```bash
todo add "Buy milk"
todo add "Write README" "Review PR"
todo add "Pay rent" --due 2027-01-01
```

`--due` accepts a date in `YYYY-MM-DD` format.

### List tasks

```bash
todo
todo list
```

Example output:

```text
1. [ ] Buy milk
2. [X] Write README
3. [X] Review PR
4. [ ] Pay rent (due 2027-01-01)
```

IDs are 1-based positions in this list. Use those IDs with `done`, `undone`, and `remove`.

### Update and remove

```bash
todo done 1 2
todo undone 2
todo remove 3
todo clear
```

`clear` deletes every task marked done and keeps unfinished tasks.

### Verbose output

```bash
todo -v add "Walk the dog"
todo --verbose done 1
```

## Data file

Tasks persist in `tasks.json` under the app data directory:

| Platform | Path                                                     |
|----------|----------------------------------------------------------|
| Linux    | `~/.local/share/todo/tasks.json`                         |
| macOS    | `~/Library/Application Support/net.lonk.Todo/tasks.json` |
| Windows  | `%APPDATA%\lonk\Todo\data\tasks.json`                    |

The file is created automatically on first use.

## License

MIT
