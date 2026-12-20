use super::*;

#[test]
fn identifies_worker_subcommands() {
    #[cfg(unix)]
    assert!(is_worker_invocation(&terminal_server_subcommand()));
    assert!(is_worker_invocation(&ripgrep_search_subcommand()));
    assert!(!is_worker_invocation("--debug"));
}

#[test]
fn parses_ripgrep_search_worker() {
    let args = Args::try_parse_from([
        "warp-oss",
        "ripgrep-search",
        "--parent-pid",
        "123",
        "--ignore-case",
        "needle",
        "src",
    ])
    .unwrap();
    let Some(Command::Worker(WorkerCommand::RipgrepSearch {
        parent,
        ignore_case,
        multiline,
        pattern,
        paths,
    })) = args.command()
    else {
        panic!("expected ripgrep-search worker, got {:?}", args.command());
    };
    assert_eq!(parent.pid, Some(123));
    assert!(*ignore_case);
    assert!(!*multiline);
    assert_eq!(pattern, "needle");
    assert_eq!(paths, &[std::path::PathBuf::from("src")]);
}

#[test]
fn parses_dump_debug_info_and_settings_schema() {
    let debug_args = Args::try_parse_from(["warp-oss", "--dump-debug-info"]).unwrap();
    assert!(matches!(debug_args.command(), Some(Command::DumpDebugInfo)));

    let schema_args =
        Args::try_parse_from(["warp-oss", "dump-settings-schema", "schema.json"]).unwrap();
    assert!(matches!(
        schema_args.command(),
        Some(Command::DumpSettingsSchema {
            output_path: Some(_)
        })
    ));
}
