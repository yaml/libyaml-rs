#![allow(clippy::type_complexity, clippy::uninlined_format_args)]

mod bin;
#[path = "../src/bin/run-parser-test-suite.rs"]
#[allow(dead_code)]
mod run_parser_test_suite;

use std::fs;
use std::path::Path;

/// A plain scalar in a flow collection may end with a colon.
#[test]
fn plain_scalar_ending_with_colon() {
    let input = Path::new(env!("CARGO_TARGET_TMPDIR")).join("flow_colon.yaml");
    fs::write(
        &input,
        "[{server: 2001:db8::, port: 443}, {server: 2001:db8::}, a:]\n",
    )
    .unwrap();

    let output = bin::run(
        env!("CARGO_BIN_EXE_run-parser-test-suite"),
        run_parser_test_suite::unsafe_main,
        &input,
    );

    eprint!("{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let values: Vec<_> = stdout
        .lines()
        .filter_map(|line| line.strip_prefix("=VAL :"))
        .collect();
    assert!(output.success);
    assert_eq!(
        values,
        [
            "server",
            "2001:db8::",
            "port",
            "443",
            "server",
            "2001:db8::",
            "a:"
        ],
    );
}
