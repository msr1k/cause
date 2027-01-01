use cause::{Cause, ResultExt};
use std::path::Path;
use std::process::ExitCode;

#[derive(Debug)]
enum ConfigKind {
    ReadConfig,
    InvalidPort,
}

cause::display_from_debug!(ConfigKind);

fn load_port(path: &Path) -> Result<u16, Cause<ConfigKind>> {
    let text = std::fs::read_to_string(path)
        .with_cause(ConfigKind::ReadConfig, || path.display().to_string())?;
    text.trim().parse().cause(ConfigKind::InvalidPort)
}

fn main() -> ExitCode {
    let Some(path) = std::env::args_os().nth(1) else {
        eprintln!("Usage: cargo run --example config -- PATH");
        return ExitCode::FAILURE;
    };

    match load_port(Path::new(&path)) {
        Ok(port) => {
            println!("{port}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::FAILURE
        }
    }
}
