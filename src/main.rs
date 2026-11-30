use clap::Parser;
use mm_rust::cli::{Cli, Commands, validate_alias};
use mm_rust::commands::{
    add_shortcut, create_file, execute_shortcut, is_file_exists, list_shortcut_names,
    list_shortcuts, remove_shortcut, show_shortcut,
};
use mm_rust::utils::{resolve_config_path, resolve_read_paths};

fn main() {
    let cli = Cli::parse();
    // `-g` sceglie solo il file di destinazione di add/remove.
    let write_path = resolve_config_path(cli.global);
    // Letture ed esecuzione vedono sempre locale + globale (il locale vince).
    let read_paths = resolve_read_paths();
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
            if let Err(error) = list_shortcut_names(&read_paths, &mut stdout) {
                eprintln!("Error: {error}");
                std::process::exit(1);
            }
            return;
        }
        _ => {}
    }

    if !is_file_exists(&write_path)
        && let Err(e) = create_file(&write_path)
    {
        eprintln!("Error: cannot create config file '{write_path}': {e}");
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
            add_shortcut(write_path.as_str(), alias, &command_string, &mut stdout)
        }
        Commands::Remove { short_cmd: alias } => {
            remove_shortcut(write_path.as_str(), alias, &mut stdout)
        }
        Commands::Show { short_cmd } => show_shortcut(&read_paths, short_cmd, &mut stdout),
        Commands::List {} => list_shortcuts(&read_paths, &mut stdout),
        Commands::External(args) => execute_shortcut(&read_paths, args.clone(), &mut stdout),
        Commands::Completions { .. } | Commands::Complete => unreachable!(),
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
