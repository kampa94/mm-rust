use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
#[command(disable_help_subcommand = true)]
pub struct Cli {
    #[arg(short, long, global = true)]
    pub global: bool,

    #[command(subcommand)]
    pub action: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    #[command(name = "--add", short_flag = 'a')]
    Add {
        short_cmd: String,
        #[arg(required = true, num_args = 1..)]
        long_cmd: Vec<String>,
    },
    #[command(name = "--remove", short_flag = 'r')]
    Remove {
        short_cmd: String,
    },

    #[command(name = "--show", short_flag = 's')]
    Show {
        short_cmd: String,
    },

    #[command(name = "--list", short_flag = 'l')]
    List {},

    Completions {
        shell: String,
    },

    #[command(name = "__complete", hide = true)]
    Complete,

    #[command(external_subcommand)]
    External(Vec<String>),
}

/// Alias che non possono essere usati perché collidono con sottocomandi o flag
/// (sarebbero irraggiungibili via `External`).
pub const RESERVED_ALIASES: &[&str] = &[
    "--add",
    "-a",
    "--remove",
    "-r",
    "--show",
    "-s",
    "--list",
    "-l",
    "--help",
    "-h",
    "--global",
    "-g",
    "completions",
    "__complete",
];

pub fn validate_alias(alias: &str) -> Result<(), String> {
    if alias.trim().is_empty() {
        return Err("alias must not be empty".to_string());
    }
    if RESERVED_ALIASES.contains(&alias) {
        return Err(format!(
            "alias '{alias}' is reserved and cannot be used"
        ));
    }
    Ok(())
}
