

# rtodo 🚀

A fast, lightweight, and user-friendly Command-Line Interface (CLI) application to manage your daily tasks directly from the terminal. Built with Rust for speed, memory safety, and cross-platform reliability.

## ✨ Features

* **Quick Task Management:** Add, complete, and delete tasks without leaving your keyboard.
* **Smart Filtering:** View all tasks, or filter by pending/completed status.
* **Persistent Storage:** Automatically saves your tasks locally in a structured JSON format.
* **Blazing Fast:** Built in Rust, ensuring sub-100ms startup times.
* **Cross-Platform:** Works seamlessly on macOS, Linux, and Windows.

## 📦 Installation

To install and build `rtodo` from source, you will need to have [Rust and Cargo installed](https://www.rust-lang.org/tools/install) on your system.

1. **Clone the repository:**
   ```bash
   git clone https://github.com/arit-pal/rtodo.git
   cd rtodo
   ```

2. **Build the release binary:**
   ```bash
   cargo build --release
   ```

3. **Install it globally (Optional but recommended):**
   Move the compiled executable to a directory in your system's PATH so you can use it from anywhere.
   
   *Linux / macOS:*
   ```bash
   sudo cp target/release/rtodo /usr/local/bin/
   ```
   *Windows:*
   Move `target\release\rtodo.exe` to a folder included in your system's Environment Variables (PATH).

## 💻 Usage

The general command structure is `rtodo <command> [options]`.

### Add a Task
Creates a new task and assigns it a unique ID.
```bash
rtodo add "Finish the Rust project"
rtodo add "Buy groceries"
```

### List Tasks
Displays your tasks in a clean, tabular format.
```bash
rtodo list
```

You can also filter the list to show only specific tasks:
```bash
rtodo list --pending
rtodo list --completed
```

### Complete a Task
Mark a specific task as done using its ID.
```bash
rtodo done 1
```

### Delete a Task
Permanently remove a task from your list using its ID.
```bash
rtodo delete 2
```

### Help
If you ever forget a command, you can bring up the built-in help menu:
```bash
rtodo help
```

## 🗄️ Data Storage

`rtodo` saves your data locally in a JSON file. It automatically creates the necessary directories safely across all operating systems. 

You can find your tasks file at:
* **Linux/macOS:** `~/.rtodo/tasks.json`
* **Windows:** `C:\Users\YourUsername\.rtodo\tasks.json`

## 🛠️ Built With

* [Rust](https://www.rust-lang.org/) - The core language
* [clap](https://crates.io/crates/clap) - Command-line argument parsing
* [serde](https://crates.io/crates/serde) & [serde_json](https://crates.io/crates/serde_json) - Serialization and JSON handling
* [anyhow](https://crates.io/crates/anyhow) - Flexible error handling
* [dirs](https://crates.io/crates/dirs) - Cross-platform directory pathing
* [chrono](https://crates.io/crates/chrono) - Date and time handling

***

Happy task managing!