use clap::{Parser, Subcommand};
use colored::Colorize;
use dialoguer::{theme::ColorfulTheme, Input, FuzzySelect, Select};
use std::process::{Command, Stdio};

mod config;
use config::{Config, Script};

#[derive(Parser)]
#[command(name = "helper")]
#[command(about = "A CLI tool to manage and execute helper scripts", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Internal use: output the command to a file for shell evaluation
    #[arg(long, hide = true)]
    out: Option<std::path::PathBuf>,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new script to the registry
    Add,
    /// List all registered scripts
    List,
    /// Edit a registered script
    Edit,
    /// Remove a registered script
    Remove,
    /// Execute a script directly by name
    Run {
        /// Name of the script to run
        name: String,
    },
    /// Initialize shell integration
    Init {
        /// Shell type (bash, zsh, powershell)
        shell: String,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let mut config = Config::load()?;

    match &cli.command {
        Some(Commands::Add) => add_script(&mut config)?,
        Some(Commands::List) => list_scripts(&config),
        Some(Commands::Edit) => edit_script(&mut config)?,
        Some(Commands::Remove) => remove_script(&mut config)?,
        Some(Commands::Run { name }) => run_script_by_name(&config, name, cli.out.as_ref())?,
        Some(Commands::Init { shell }) => init_shell(shell)?,
        None => interactive_mode(&config, cli.out.as_ref())?,
    }

    Ok(())
}

fn add_script(config: &mut Config) -> anyhow::Result<()> {
    println!("{}", "Adding a new script...".cyan().bold());

    let name: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Script Name (alias)")
        .interact_text()?;

    let command: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Command to execute (e.g., 'node ./scripts/myscript.js')")
        .interact_text()?;

    let description: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Description (optional)")
        .allow_empty(true)
        .interact_text()?;

    let script = Script {
        name,
        command,
        description: if description.is_empty() { None } else { Some(description) },
    };

    config.add_script(script);
    config.save()?;
    println!("{}", "Script added successfully!".green());
    Ok(())
}

fn edit_script(config: &mut Config) -> anyhow::Result<()> {
    if config.scripts.is_empty() {
        println!("{}", "No scripts to edit.".yellow());
        return Ok(());
    }

    let items: Vec<String> = config.scripts
        .iter()
        .map(|s| {
            if let Some(desc) = &s.description {
                format!("{: <20}  {}", s.name, desc)
            } else {
                format!("{}", s.name)
            }
        })
        .collect();

    let selection = FuzzySelect::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a script to edit")
        .default(0)
        .items(&items)
        .interact()?;

    let old_script = &config.scripts[selection];

    println!("{}", "Editing script. Press Enter to keep current value.".cyan());

    let name: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Script Name (alias)")
        .default(old_script.name.clone())
        .interact_text()?;

    let command: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Command to execute")
        .default(old_script.command.clone())
        .interact_text()?;

    let description_default = old_script.description.clone().unwrap_or_default();
    let description: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Description (optional)")
        .default(description_default)
        .allow_empty(true)
        .interact_text()?;

    let new_script = Script {
        name,
        command,
        description: if description.is_empty() { None } else { Some(description) },
    };

    if config.update_script(selection, new_script) {
        config.save()?;
        println!("{}", "Script updated successfully!".green());
    } else {
        println!("{}", "Failed to update script.".red());
    }

    Ok(())
}

fn list_scripts(config: &Config) {
    if config.scripts.is_empty() {
        println!("{}", "No scripts registered. Use 'helper add' to add one.".yellow());
        return;
    }

    println!("{}", "Registered Scripts:".cyan().bold());
    for (i, script) in config.scripts.iter().enumerate() {
        println!("{}. {} - {}", i + 1, script.name.bold(), script.command);
        if let Some(desc) = &script.description {
            println!("   └── {}", desc.dimmed());
        }
    }
}

fn remove_script(config: &mut Config) -> anyhow::Result<()> {
    if config.scripts.is_empty() {
        println!("{}", "No scripts to remove.".yellow());
        return Ok(())
    }

    let items: Vec<String> = config.scripts
        .iter()
        .map(|s| format!("{} ({})", s.name, s.command))
        .collect();

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a script to remove")
        .default(0)
        .items(&items)
        .interact()?;

    if let Some(removed) = config.remove_script(selection) {
        config.save()?;
        println!("Removed script: {}", removed.name.red());
    }

    Ok(())
}

fn run_script_by_name(config: &Config, name: &str, out_file: Option<&std::path::PathBuf>) -> anyhow::Result<()> {
    if let Some(script) = config.scripts.iter().find(|s| s.name == name) {
        execute_script(script, out_file)?;
    } else {
        println!("{}", format!("Script '{}' not found.", name).red());
    }
    Ok(())
}

fn interactive_mode(config: &Config, out_file: Option<&std::path::PathBuf>) -> anyhow::Result<()> {
    if config.scripts.is_empty() {
        println!("{}", "No scripts registered.".yellow());
        println!("Use '{}' to add your first script.", "helper add".bold());
        return Ok(())
    }

    let items: Vec<String> = config.scripts
        .iter()
        .map(|s| {
            if let Some(desc) = &s.description {
                format!("{: <20}  {}", s.name, desc)
            } else {
                format!("{}", s.name)
            }
        })
        .collect();

    let selection = FuzzySelect::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a script to run")
        .default(0)
        .items(&items)
        .interact()?;

    let script = &config.scripts[selection];
    execute_script(script, out_file)?;

    Ok(())
}

fn execute_script(script: &Script, out_file: Option<&std::path::PathBuf>) -> anyhow::Result<()> {
    println!("\nExecuting: {}", script.name.green().bold());
    println!("Command: {}", script.command.dimmed());

    // Prompt for additional arguments
    let args_input: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Enter parameters (optional, press Enter to skip)")
        .allow_empty(true)
        .interact_text()?;

    let final_command = if args_input.trim().is_empty() {
        script.command.clone()
    } else {
        format!("{} {}", script.command, args_input)
    };

    if let Some(path) = out_file {
        std::fs::write(path, &final_command)?;
        println!("{}", "Command prepared for shell execution.".cyan());
        return Ok(());
    }

    println!("Running: {}\n", final_command.cyan());

    #[cfg(target_os = "windows")]
    let status = Command::new("powershell")
        .args(&["-Command", &final_command])
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()?;

    #[cfg(not(target_os = "windows"))]
    let status = Command::new("sh")
        .arg("-c")
        .arg(&final_command)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()?;

    if !status.success() {
        println!("{}", "Script execution failed.".red());
    } else {
        println!("{}", "Script execution finished successfully.".green());
    }

    Ok(())
}

fn init_shell(shell: &str) -> anyhow::Result<()> {
    match shell.to_lowercase().as_str() {
        "powershell" | "pwsh" => {
            println!(r#"function h {{
    $tmp = [System.IO.Path]::GetTempFileName()
    try {{
        # Find the executable path
        $exe = (Get-Command helper).Source
        & $exe --out $tmp @args
        if (Test-Path $tmp) {{
            $cmd = Get-Content $tmp
            if ($cmd) {{
                Invoke-Expression $cmd
            }}
        }}
    }} finally {{
        if (Test-Path $tmp) {{ Remove-Item $tmp }}
    }}
}}"#);
        }
        "bash" | "zsh" => {
            println!(r#"h() {{
    local tmp=$(mktemp)
    helper --out "$tmp" "$@"
    if [ -s "$tmp" ]; then
        eval "$(cat "$tmp")"
    fi
    rm -f "$tmp"
}}"#);
        }
        _ => {
            println!("Unsupported shell: {}. Supported shells: bash, zsh, powershell", shell);
        }
    }
    Ok(())
}
