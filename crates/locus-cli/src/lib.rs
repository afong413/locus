//! The Locus command-line interface (`locus dev`, `locus render`, ...).
//!
//! The logic lives in this library so it can run both as the standalone
//! `locus` binary and from Python through `locus._locus.cli`.
#![allow(clippy::print_stdout, clippy::print_stderr, reason = "CLI output")]

/// Run the CLI with `args` and return the exit code.
pub fn run(args: &[String]) -> i32 {
    let _ = args;
    println!("locus {}", env!("CARGO_PKG_VERSION"));
    0
}
