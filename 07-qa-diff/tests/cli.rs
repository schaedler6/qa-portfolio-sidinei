use std::process::Command;

fn code(args: &[&str]) -> i32 {
    Command::new(env!("CARGO_BIN_EXE_qa-diff"))
        .args(args)
        .output()
        .unwrap()
        .status
        .code()
        .unwrap()
}

const A: &str = "examples/antes.tsv";
const B: &str = "examples/depois.tsv";

#[test]
fn regression_sets_failure_exit_code() {
    assert_eq!(code(&[A, B]), 1);
}

#[test]
fn persistent_failure_only_blocks_strict_mode() {
    assert_eq!(code(&[A, A]), 0);
    assert_eq!(code(&[A, A, "--strict"]), 1);
}

#[test]
fn input_errors_are_distinct() {
    assert_eq!(code(&[]), 2);
    assert_eq!(code(&[A, "missing.tsv"]), 2);
    assert_eq!(code(&[A, B, "--unknown"]), 2);
}

#[test]
fn help_is_successful() {
    assert_eq!(code(&["--help"]), 0);
}
