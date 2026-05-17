mod cli_args;
mod command;
mod config;
mod installer;

use clap::Parser;
use cli_args::Args;
use config::Config;
use installer::Installer;
use std::process;

/// Arch Linux automated installer
///
/// This tool provides automated installation of Arch Linux from an ISO environment.
/// It partitions a disk, formats it, mounts it, installs the base system, generates
/// fstab, and configures the system with a user and hostname.
///
/// Configuration can be provided via a JSON5 file and command-line arguments.

fn main() {
    let args = Args::parse();
    let test_mode = args.test;

    // Load configuration
    let config = match Config::new(args) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("Configuration error: {}", e);
            process::exit(100);
        }
    };

    // Create and run installer
    let installer = match Installer::new(config, test_mode) {
        Ok(inst) => inst,
        Err(e) => {
            eprintln!("Installation error: {}", e);
            process::exit(200);
        }
    };

    if let Err(e) = installer.run() {
        eprintln!("Installation failed: {}", e);
        process::exit(201);
    }
}
