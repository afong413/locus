//! Standalone `locus` binary for Rust-only development (`cargo run -p locus-cli`).

fn main() {
    let args: Vec<String> = std::env::args().collect();
    std::process::exit(locus_cli::run(&args));
}
