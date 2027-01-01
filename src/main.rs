// No console window on Windows
#![windows_subsystem = "windows"]
use std::process::ExitCode;

const HELP: &str = "\
Synthorizon shows a retro landscape that dances to the music playing on your computer.

Usage:
  Synthorizon [OPTION]

Options:
  -f, --fullscreen  start in full screen
  -h, --help        this help
  -V, --version     version

Keys:
  1 2 3      horizon, bars, waves
  C          next colors
  F, F11     full screen
  Esc        leave full screen";

fn main() -> ExitCode {
    synthorizon::system::use_console();
    let arg = std::env::args().nth(1);
    let fullscreen = match arg.as_deref() {
        Some("-h" | "--help") => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version") => {
            println!("Synthorizon {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("-f" | "--fullscreen") => true,
        None => false,
        Some(a) => {
            eprintln!("Error: Unknown option: {a}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(e) = synthorizon::gui::run(fullscreen) {
        synthorizon::system::fatal(&e);
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
