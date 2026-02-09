# Rust Helper CLI

A cross-platform CLI tool to manage and execute your helper scripts, replacing manual shell scripts.

## Features
- **Centralized Registry**: Store all your script commands in one config file.
- **Interactive Menu**: Fuzzy search and select scripts to run.
- **Cross-Platform**: Works on macOS, Linux, and Windows.
- **Parameter Support**: Prompts for optional arguments before execution.

## Installation

1. Ensure you have Rust installed.
2. Clone this repository.
3. Build and install:
   ```bash
   cargo install --path .
   ```
   This will install the `helper-cli` binary to your cargo bin path (usually `~/.cargo/bin`).

## Usage

### Interactive Mode (Default)
Simply run `helper` (or whatever you named the binary):
```bash
helper
```
Select a script from the list and follow the prompts.

### Add a Script
```bash
helper add
```
- **Name**: A short alias for the script.
- **Command**: The actual shell command (e.g., `node ~/scripts/my-script.js`, `python script.py`).
- **Description**: Optional description.

### List Scripts
```bash
helper list
```

### Remove a Script
```bash
helper remove
```

### Run Directly
```bash
helper run <script_name>
```

## Configuration
Scripts are stored in `scripts.json` in your system's standard configuration directory:
- **macOS**: `~/Library/Application Support/helper-cli/scripts.json`
- **Linux**: `~/.config/helper-cli/scripts.json`
- **Windows**: `%APPDATA%\helper-cli\scripts.json`
