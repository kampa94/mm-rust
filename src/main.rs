use clap::Parser;
use mm_rust::cli::{Cli, Commands, validate_alias};
use mm_rust::commands::{
    add_shortcut, create_file, execute_shortcut, is_file_exists, list_shortcut_names,
    list_shortcuts, remove_shortcut, show_shortcut,
};
use mm_rust::utils::resolve_config_path;
use std::io;

fn main() {
    let cli = Cli::parse();
    let path = resolve_config_path(cli.global);
    let mut stdout = std::io::stdout();

    match &cli.action {
        Commands::Completions { shell } => {
            let script = match shell.as_str() {
                "bash" => include_str!("../completions/bash"),
                "zsh" => include_str!("../completions/zsh"),
                "fish" => include_str!("../completions/fish"),
                _ => {
                    eprintln!("Unsupported shell '{shell}'. Use bash, zsh, or fish.");
                    std::process::exit(2);
                }
            };
            print!("{script}");
            return;
        }
        Commands::Complete => {
            if let Err(error) = list_shortcut_names(path.as_str(), &mut stdout)
                && error.kind() != io::ErrorKind::NotFound
            {
                eprintln!("Error: {error}");
                std::process::exit(1);
            }
            return;
        }
        _ => {}
    }

    if !is_file_exists(&path)
        && let Err(e) = create_file(&path)
    {
        eprintln!("Error: cannot create config file '{path}': {e}");
        std::process::exit(1);
    }

    let result = match &cli.action {
        Commands::Add {
            short_cmd: alias,
            long_cmd: cmd,
        } => {
            if cmd.is_empty() {
                eprintln!("Error: command is required for add");
                std::process::exit(2);
            }
            if let Err(e) = validate_alias(alias) {
                eprintln!("Error: {e}");
                std::process::exit(2);
            }
            let command_string = cmd.join(" ");
            add_shortcut(path.as_str(), alias, &command_string, &mut stdout)
        }
        Commands::Remove { short_cmd: alias } => {
            remove_shortcut(path.as_str(), alias, &mut stdout)
        }
        Commands::Show { short_cmd } => show_shortcut(path.as_str(), short_cmd, &mut stdout),
        Commands::List {} => list_shortcuts(path.as_str(), &mut stdout),
        Commands::External(args) => execute_shortcut(path.as_str(), args.clone(), &mut stdout),
        Commands::Completions { .. } | Commands::Complete => unreachable!(),
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
