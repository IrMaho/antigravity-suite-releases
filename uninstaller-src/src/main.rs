#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod desktop;
mod platform;
mod uninstaller;

use clap::Parser;
use desktop::run_desktop_app;
use uninstaller::{run_full_uninstall, UninstallOptions};

#[derive(Parser, Debug)]
#[command(
    name = "AntigravitySuite-Uninstaller",
    version,
    about = "Antigravity Suite Open-Source Native Rust Uninstaller & Factory Reset"
)]
struct Cli {
    /// Run headless CLI uninstall and print JSON report
    #[arg(long)]
    cli: bool,

    /// Alias for --cli (silent mode)
    #[arg(long)]
    silent: bool,

    /// Preview actions without modifying any files
    #[arg(long = "dry-run")]
    dry_run: bool,

    /// Also clear Antigravity IDE auth/region caches
    #[arg(long = "reset-cache")]
    reset_cache: bool,

    /// Also delete isolated profile directories (host C:\Gravity-3 & junctions targets are always protected)
    #[arg(long = "delete-profiles")]
    delete_profiles: bool,

    /// Bind HTTP UI/API server to a specific local port (0 = auto)
    #[arg(long, default_value_t = 0)]
    port: u16,

    /// Run HTTP/API server without opening a GUI window
    #[arg(long)]
    headless: bool,
}

fn main() {
    let cli = Cli::parse();

    if cli.cli || cli.silent {
        let opts = UninstallOptions {
            revert_ide_patches: true,
            remove_extensions: true,
            remove_harness: true,
            reset_cache_and_region: cli.reset_cache,
            delete_profiles: cli.delete_profiles,
            remove_shortcuts: true,
            dry_run: cli.dry_run,
        };
        let report = run_full_uninstall(&opts);
        println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
        return;
    }

    if let Err(e) = run_desktop_app("Antigravity Suite Uninstaller v3.1.1", cli.port, cli.headless) {
        eprintln!("Fatal UI host error: {}", e);
        std::process::exit(1);
    }
}
