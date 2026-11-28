use mm_rust::commands::{
    add_shortcut, create_file, execute_shortcut, is_file_exists, list_shortcut_names,
    list_shortcuts, remove_shortcut, show_shortcut,
};
use mm_rust::utils::{expand_path, resolve_config_path};
use std::collections::HashMap;
use std::env;
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_path() -> String {
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    let mut p = env::temp_dir();
    p.push(format!("mm_test_{}_{}.json", std::process::id(), id));
    p.to_string_lossy().into_owned()
}

fn cleanup(path: &str) {
    let _ = std::fs::remove_file(expand_path(path));
}

fn read_map(path: &str) -> HashMap<String, String> {
    let content = std::fs::read_to_string(expand_path(path)).unwrap();
    serde_json::from_str(&content).unwrap()
}

fn write_raw(path: &str, content: &str) {
    std::fs::write(expand_path(path), content).unwrap();
}

#[test]
fn create_file_writes_empty_map() {
    let path = temp_path();
    assert!(!is_file_exists(&path));
    assert!(create_file(&path).unwrap());
    assert!(is_file_exists(&path));
    assert_eq!(read_map(&path), HashMap::new());
    cleanup(&path);
}

#[test]
fn create_file_fails_if_exists() {
    let path = temp_path();
    create_file(&path).unwrap();
    assert!(create_file(&path).is_err());
    cleanup(&path);
}

#[test]
fn add_shortcut_persists_and_reports() {
    let path = temp_path();
    create_file(&path).unwrap();
    let mut out = Vec::new();
    add_shortcut(&path, "build", "cargo build", &mut out).unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "Added shortcut: build -> cargo build\n"
    );
    assert_eq!(read_map(&path).get("build").unwrap(), "cargo build");

    // overwrite esistente
    let mut out2 = Vec::new();
    add_shortcut(&path, "build", "make", &mut out2).unwrap();
    assert_eq!(read_map(&path).get("build").unwrap(), "make");
    cleanup(&path);
}

#[test]
fn remove_shortcut_existing_and_missing() {
    let path = temp_path();
    create_file(&path).unwrap();
    let mut out = Vec::new();
    add_shortcut(&path, "a", "echo a", &mut out).unwrap();

    let mut rm = Vec::new();
    remove_shortcut(&path, "a", &mut rm).unwrap();
    assert_eq!(String::from_utf8(rm).unwrap(), "Removed shortcut: a\n");
    assert!(!read_map(&path).contains_key("a"));

    let mut missing = Vec::new();
    remove_shortcut(&path, "nope", &mut missing).unwrap();
    assert_eq!(
        String::from_utf8(missing).unwrap(),
        "Shortcut not found: nope\n"
    );
    cleanup(&path);
}

#[test]
fn list_shortcuts_empty_and_sorted() {
    let path = temp_path();
    create_file(&path).unwrap();

    let mut out = Vec::new();
    list_shortcuts(&path, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "No shortcuts found.\n");

    let mut sink = Vec::new();
    add_shortcut(&path, "zeta", "z", &mut sink).unwrap();
    add_shortcut(&path, "alpha", "a", &mut sink).unwrap();
    add_shortcut(&path, "middle", "m", &mut sink).unwrap();

    let mut listed = Vec::new();
    list_shortcuts(&path, &mut listed).unwrap();
    assert_eq!(
        String::from_utf8(listed).unwrap(),
        "Listing all shortcuts:\n  alpha -> a\n  middle -> m\n  zeta -> z\n"
    );
    cleanup(&path);
}

#[test]
fn show_shortcut_found_and_missing() {
    let path = temp_path();
    create_file(&path).unwrap();
    let mut sink = Vec::new();
    add_shortcut(&path, "k", "v", &mut sink).unwrap();

    let mut out = Vec::new();
    show_shortcut(&path, "k", &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "v\n");

    let mut missing = Vec::new();
    show_shortcut(&path, "other", &mut missing).unwrap();
    assert_eq!(
        String::from_utf8(missing).unwrap(),
        "Shortcut not found: other\n"
    );
    cleanup(&path);
}

#[test]
fn execute_shortcut_empty_args_writes_nothing() {
    let path = temp_path();
    create_file(&path).unwrap();
    let mut out = Vec::new();
    execute_shortcut(&path, vec![], &mut out).unwrap();
    assert!(out.is_empty());
    cleanup(&path);
}

#[test]
fn execute_shortcut_unknown_alias() {
    let path = temp_path();
    create_file(&path).unwrap();
    let mut out = Vec::new();
    execute_shortcut(&path, vec!["nope".to_string()], &mut out).unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "Shortcut not found: nope\n"
    );
    cleanup(&path);
}

#[test]
fn execute_shortcut_success_and_failure() {
    let path = temp_path();
    create_file(&path).unwrap();
    let mut sink = Vec::new();
    add_shortcut(&path, "ok", "true", &mut sink).unwrap();
    add_shortcut(&path, "ko", "false", &mut sink).unwrap();

    let mut out_ok = Vec::new();
    execute_shortcut(&path, vec!["ok".to_string()], &mut out_ok).unwrap();
    assert_eq!(String::from_utf8(out_ok).unwrap(), "Executing: true\n");

    let mut out_ko = Vec::new();
    execute_shortcut(&path, vec!["ko".to_string()], &mut out_ko).unwrap();
    let text = String::from_utf8(out_ko).unwrap();
    assert!(text.starts_with("Executing: false\nCommand failed with status: "));
    cleanup(&path);
}

#[test]
fn missing_config_returns_not_found_error() {
    let path = temp_path();
    assert!(!is_file_exists(&path));
    let mut out = Vec::new();
    let err = show_shortcut(&path, "k", &mut out).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::NotFound);
    assert!(out.is_empty());
}

#[test]
fn corrupt_config_returns_invalid_data_and_preserves_file() {
    let path = temp_path();
    create_file(&path).unwrap();
    write_raw(&path, "{ not valid json");
    let before = std::fs::read_to_string(expand_path(&path)).unwrap();

    let mut out = Vec::new();
    let err = show_shortcut(&path, "k", &mut out).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);

    let mut sink = Vec::new();
    let err = add_shortcut(&path, "k", "v", &mut sink).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);

    // nessun overwrite silenzioso del file corrotto
    let after = std::fs::read_to_string(expand_path(&path)).unwrap();
    assert_eq!(before, after);
    cleanup(&path);
}

#[test]
fn write_failure_returns_error() {
    // path che punta a una directory: la lettura fallisce o la scrittura fallisce
    let dir = env::temp_dir()
        .join(format!("mm_test_dir_{}", COUNTER.fetch_add(1, Ordering::SeqCst)));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.to_string_lossy().into_owned();

    let mut out = Vec::new();
    assert!(add_shortcut(&path, "k", "v", &mut out).is_err());
    assert!(list_shortcuts(&path, &mut out).is_err());

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn is_file_exists_false_for_directory() {
    let dir = env::temp_dir()
        .join(format!(
            "mm_test_isfile_{}",
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.to_string_lossy().into_owned();
    assert!(!is_file_exists(&path));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn expand_path_leaves_plain_paths_unchanged() {
    assert_eq!(expand_path("/tmp/foo"), "/tmp/foo");
    assert_eq!(expand_path("relative/path"), "relative/path");
}

#[test]
fn expand_path_expands_tilde_with_home() {
    let home = env::var("HOME").expect("HOME must be set for tests");
    assert_eq!(expand_path("~/.mm_global"), format!("{home}/.mm_global"));
}

#[test]
fn resolve_config_path_global_and_local() {
    assert_eq!(resolve_config_path(true), "~/.mm_global");
    let local = resolve_config_path(false);
    assert!(local.ends_with("/.mm"), "unexpected local path: {local}");
}

#[test]
fn cli_parses_add_with_global_before_subcommand() {
    use clap::Parser;
    use mm_rust::cli::{Cli, Commands};

    let cli = Cli::try_parse_from(["mm", "--global", "add", "b", "echo hi"]).unwrap();
    assert!(cli.global);
    match cli.action {
        Commands::Add {
            short_cmd,
            long_cmd,
        } => {
            assert_eq!(short_cmd, "b");
            assert_eq!(long_cmd, vec!["echo hi"]);
        }
        _ => panic!("expected Add"),
    }
}

#[test]
fn cli_accepts_global_after_subcommand() {
    use clap::Parser;
    use mm_rust::cli::{Cli, Commands};

    let cli = Cli::try_parse_from(["mm", "add", "b", "echo hi", "--global"]).unwrap();
    assert!(cli.global);
    assert!(matches!(cli.action, Commands::Add { .. }));
}

#[test]
fn cli_rejects_add_without_command_or_alias() {
    use clap::Parser;
    use mm_rust::cli::Cli;

    assert!(Cli::try_parse_from(["mm", "add", "onlyalias"]).is_err());
    assert!(Cli::try_parse_from(["mm", "add"]).is_err());
    assert!(Cli::try_parse_from(["mm", "remove"]).is_err());
    assert!(Cli::try_parse_from(["mm", "show"]).is_err());
}

#[test]
fn cli_routes_unknown_name_to_external() {
    use clap::Parser;
    use mm_rust::cli::{Cli, Commands};

    let cli = Cli::try_parse_from(["mm", "myalias"]).unwrap();
    match cli.action {
        Commands::External(args) => assert_eq!(args, vec!["myalias"]),
        _ => panic!("expected External"),
    }
}

#[test]
fn validate_alias_rejects_reserved_and_empty() {
    use mm_rust::cli::validate_alias;

    for reserved in [
        "add",
        "remove",
        "show",
        "list",
        "help",
        "completions",
        "__complete",
    ] {
        assert!(
            validate_alias(reserved).is_err(),
            "{reserved} should be reserved"
        );
    }
    assert!(validate_alias("").is_err());
    assert!(validate_alias("   ").is_err());
    assert!(validate_alias("build").is_ok());
}

#[test]
fn execute_shortcut_substitutes_single_placeholder() {
    let path = temp_path();
    create_file(&path).unwrap();
    let mut sink = Vec::new();
    add_shortcut(&path, "saluto", "echo ciao {{}}, come stai", &mut sink).unwrap();

    let mut out = Vec::new();
    execute_shortcut(&path, vec!["saluto".to_string(), "pippo".to_string()], &mut out).unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "Executing: echo ciao pippo, come stai\n"
    );
    cleanup(&path);
}

#[test]
fn execute_shortcut_substitutes_multiple_placeholders_in_order() {
    let path = temp_path();
    create_file(&path).unwrap();
    let mut sink = Vec::new();
    add_shortcut(&path, "pair", "echo {{}} and {{}}", &mut sink).unwrap();

    let mut out = Vec::new();
    execute_shortcut(
        &path,
        vec!["pair".to_string(), "a".to_string(), "b".to_string()],
        &mut out,
    )
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "Executing: echo a and b\n");
    cleanup(&path);
}

#[test]
fn execute_shortcut_appends_extra_args_without_placeholders() {
    let path = temp_path();
    create_file(&path).unwrap();
    let mut sink = Vec::new();
    add_shortcut(&path, "hi", "echo hi", &mut sink).unwrap();

    let mut out = Vec::new();
    execute_shortcut(
        &path,
        vec!["hi".to_string(), "a".to_string(), "b".to_string()],
        &mut out,
    )
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "Executing: echo hi a b\n");
    cleanup(&path);
}

#[test]
fn execute_shortcut_escapes_args_with_spaces() {
    let path = temp_path();
    create_file(&path).unwrap();
    let mut sink = Vec::new();
    add_shortcut(&path, "say", "echo {{}}", &mut sink).unwrap();

    let mut out = Vec::new();
    execute_shortcut(
        &path,
        vec!["say".to_string(), "hello world".to_string()],
        &mut out,
    )
    .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "Executing: echo 'hello world'\n"
    );
    cleanup(&path);
}

#[test]
fn execute_shortcut_does_not_run_when_required_arguments_are_missing() {
    let path = temp_path();
    let side_effect = format!("{path}.executed");
    create_file(&path).unwrap();
    let command = format!("printf executed > {side_effect} {{{{}}}} {{{{}}}}");
    let mut sink = Vec::new();
    add_shortcut(&path, "pair", &command, &mut sink).unwrap();

    let mut out = Vec::new();
    let result = execute_shortcut(&path, vec!["pair".to_string(), "only".to_string()], &mut out);
    let command_ran = std::path::Path::new(&side_effect).exists();

    let _ = std::fs::remove_file(&side_effect);
    cleanup(&path);

    let error = result.expect_err("missing required arguments should abort execution");
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    assert!(!command_ran, "shortcut command ran despite missing arguments");
    assert!(out.is_empty(), "an incomplete command should not be announced as executing");
}

#[test]
fn list_shortcut_names_outputs_sorted_aliases_for_completion() {
    let path = temp_path();
    create_file(&path).unwrap();
    let mut sink = Vec::new();
    add_shortcut(&path, "zeta", "z", &mut sink).unwrap();
    add_shortcut(&path, "alpha", "a", &mut sink).unwrap();

    let mut out = Vec::new();
    list_shortcut_names(&path, &mut out).unwrap();

    assert_eq!(String::from_utf8(out).unwrap(), "alpha\nzeta\n");
    cleanup(&path);
}

#[test]
fn cli_parses_internal_completion_commands() {
    use clap::Parser;
    use mm_rust::cli::{Cli, Commands};

    let candidates = Cli::try_parse_from(["mm", "__complete"]).unwrap();
    assert!(matches!(candidates.action, Commands::Complete));

    let script = Cli::try_parse_from(["mm", "completions", "fish"]).unwrap();
    assert!(matches!(script.action, Commands::Completions { shell } if shell == "fish"));
}

#[test]
fn completion_command_returns_local_and_global_aliases() {
    let dir = env::temp_dir().join(format!(
        "mm_completion_{}_{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(".mm"), r#"{"local-z":"z","local-a":"a"}"#).unwrap();
    std::fs::write(dir.join(".mm_global"), r#"{"global-a":"a"}"#).unwrap();

    let local = std::process::Command::new(env!("CARGO_BIN_EXE_mm-rust"))
        .arg("__complete")
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(local.status.success());
    assert_eq!(
        String::from_utf8(local.stdout).unwrap(),
        "local-a\nlocal-z\n"
    );

    let global = std::process::Command::new(env!("CARGO_BIN_EXE_mm-rust"))
        .args(["--global", "__complete"])
        .current_dir(&dir)
        .env("HOME", &dir)
        .output()
        .unwrap();
    assert!(global.status.success());
    assert_eq!(String::from_utf8(global.stdout).unwrap(), "global-a\n");

    let script = std::process::Command::new(env!("CARGO_BIN_EXE_mm-rust"))
        .args(["completions", "bash"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(script.status.success());
    assert!(String::from_utf8(script.stdout)
        .unwrap()
        .contains("complete -F _mm_complete mm"));

    std::fs::remove_dir_all(dir).unwrap();
}
