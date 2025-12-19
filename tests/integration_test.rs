//! Integration tests for the CLI application

use assert_cmd::Command;
use predicates::prelude::*;

/// Get a Command for the binary
fn cmd() -> Command {
    Command::cargo_bin("my-cli").unwrap()
}

#[test]
fn test_help_flag() {
    cmd()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "production-ready Rust CLI template",
        ))
        .stdout(predicate::str::contains("--verbose"))
        .stdout(predicate::str::contains("--help"))
        .stdout(predicate::str::contains("--version"));
}

#[test]
fn test_version_flag() {
    cmd()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("my-cli"));
}

#[test]
fn test_default_greeting() {
    cmd()
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, World!"));
}

#[test]
fn test_named_greeting() {
    cmd()
        .args(["--name", "Rust"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, Rust!"));
}

#[test]
fn test_verbose_flag() {
    cmd().arg("--verbose").assert().success();
}

#[test]
fn test_quiet_flag() {
    cmd()
        .arg("--quiet")
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, World!"));
}

#[test]
fn test_short_verbose_flag() {
    cmd().arg("-v").assert().success();
}

#[test]
fn test_multiple_verbose_flags() {
    cmd().arg("-vvv").assert().success();
}
