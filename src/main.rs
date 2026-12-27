mod config;
mod folder;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use config::AppConfig;

struct CliOptions {
    dry_run: bool,
    base_dir: Option<PathBuf>,
}

fn parse_args() -> Result<CliOptions, String> {
    let mut opts = CliOptions {
        dry_run: false,
        base_dir: None,
    };

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dry-run" => opts.dry_run = true,
            "--base-dir" => {
                let val = args
                    .next()
                    .ok_or_else(|| "--base-dir requires a path argument".to_string())?;
                opts.base_dir = Some(PathBuf::from(val));
            }
            "-h" | "--help" => {
                println!(
                    "agoo-rig {}\n\nUsage:\n  agoo-rig [OPTIONS]\n\nOptions:\n  --dry-run           Preview actions without modifying files\n  --base-dir <PATH>   Override target base directory (default: %USERPROFILE%)\n  -h, --help          Show this help message",
                    env!("CARGO_PKG_VERSION")
                );
                std::process::exit(0);
            }
            other => return Err(format!("Unknown argument: {other}")),
        }
    }

    Ok(opts)
}

fn run() -> Result<(), String> {
    let opts = parse_args()?;
    let cfg = AppConfig::load()?;

    let base_dir = match opts.base_dir {
        Some(p) => p,
        None => PathBuf::from(
            env::var_os("USERPROFILE")
                .ok_or_else(|| "USERPROFILE environment variable is not set".to_string())?,
        ),
    };

    let local_app_data = PathBuf::from(
        env::var_os("LOCALAPPDATA")
            .ok_or_else(|| "LOCALAPPDATA environment variable is not set".to_string())?,
    );
    let icons_dir = local_app_data.join(&cfg.app_dir_name).join("icons");

    println!("agoo-rig v{}", env!("CARGO_PKG_VERSION"));
    println!("  Target base : {}", base_dir.display());
    println!(
        "  Icons store : {}",
        icons_dir.join(folder::icons_hash()).display()
    );
    if opts.dry_run {
        println!("  Mode        : DRY-RUN (no changes will be made)");
    }
    println!();

    println!("[1/3] Extracting embedded icons...");
    let extracted = folder::extract_icons(&icons_dir, opts.dry_run)?;
    println!("  -> {extracted} icon file(s) ready.\n");

    println!("[2/3] Configuring workspace folders...");
    for spec in &cfg.folders {
        folder::apply_folder(&base_dir, &cfg.app_dir_name, spec, opts.dry_run)?;
    }

    println!("\n[3/3] Refreshing Explorer icon cache & cleaning up old icons...");
    if !opts.dry_run {
        folder::refresh_explorer_icon_cache(&base_dir);
    }
    let removed = folder::cleanup_stale_icons(&icons_dir, opts.dry_run);
    if removed > 0 {
        println!("  -> Cleaned up {removed} stale icon entry(s).");
    }

    println!("\nDone!");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}
