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
   This will install the `helper` binary to your cargo bin path (usually `~/.cargo/bin`).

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

### Edit a Script
```bash
helper edit
```
Select a script to modify. You can update its name, command, or description. Press Enter to keep the current value.

### Remove a Script
```bash
helper remove
```

### Run Directly
```bash
helper run <script_name>
```

### Testing with Example Scripts

This repository includes an `example_scripts` directory with sample shell, Python, and Node.js scripts to help you get started and test the `helper` CLI.

1.  **Register the Example Scripts:**
    Use the `helper add` command to register each of these scripts. When prompted, provide the following details:

    *   **For `greet.sh`:**
        -   **Script Name**: `greet`
        -   **Command**: `bash ./example_scripts/greet.sh`
        -   **Description**: 인사하는 쉘 스크립트

    *   **For `calc.py`:**
        -   **Script Name**: `calc`
        -   **Command**: `python3 ./example_scripts/calc.py`
        -   **Description**: 두 숫자를 더하기 (예: 10 20)

    *   **For `info.js`:**
        -   **Script Name**: `info`
        -   **Command**: `node ./example_scripts/info.js`
        -   **Description**: JS 정보 출력

    Example of adding `greet` script:
    ```bash
    helper add
    # Follow prompts:
    # Script Name (alias): greet
    # Command to execute (e.g., 'node ./scripts/myscript.js'): bash ./example_scripts/greet.sh
    # Description (optional): 인사하는 쉘 스크립트
    ```
    Repeat this for `calc` and `info`.

2.  **Run the Example Scripts:**
    Once registered, you can run them in interactive mode or directly:

    *   **Interactive Mode:**
        ```bash
        helper
        ```
        Select `greet`, `calc`, or `info` from the list. When prompted for parameters:
        -   `greet`: Type your name (e.g., `World` or `Jaeho`)
        -   `calc`: Type two numbers (e.g., `10 20`)
        -   `info`: Type any arguments you want (e.g., `first_arg second_arg`)

    *   **Direct Run (e.g., `greet`):**
        ```bash
        helper run greet
        # When prompted for parameters, type your name
        ```

### Shell Integration (for `cd` and directory-changing scripts)

When a script contains a `cd` command, running it via `helper` won't change your actual shell's working directory — because `helper` runs in a subprocess. To fix this, use `helper init` to set up a shell wrapper function `h`.

**1. Generate the integration snippet:**

```bash
# For bash or zsh
helper init bash

# For zsh
helper init zsh

# For PowerShell
helper init powershell
```

**2. Add the output to your shell profile:**

- **bash**: append to `~/.bashrc` or `~/.bash_profile`
- **zsh**: append to `~/.zshrc`
- **PowerShell**: append to your `$PROFILE`

Example (bash/zsh):
```bash
helper init bash >> ~/.bashrc
source ~/.bashrc
```

Example (PowerShell):
```powershell
helper init powershell >> $PROFILE
. $PROFILE
```

**3. Use `h` instead of `helper`:**

```bash
h              # interactive mode
h run <name>   # run a script by name
```

The `h` wrapper captures the command output via a temp file and `eval`s it in the current shell, so directory changes (and any other shell-level side effects) take effect immediately.

> **Note**: `helper` itself still works for all other commands (`add`, `list`, `edit`, `remove`, `init`). Only use `h` when you need shell-level evaluation (e.g., scripts that `cd` into a directory).

## Configuration
Scripts are stored in `scripts.json` in your system's standard configuration directory:
- **macOS**: `~/Library/Application Support/helper/scripts.json`
- **Linux**: `~/.config/helper/scripts.json`
- **Windows**: `%APPDATA%\helper\scripts.json`
