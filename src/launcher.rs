//! Double-click entry point.
//!
//! Launched with no arguments (e.g. from Explorer), the dumper runs the standard
//! live `ce-rebind` into an `out` folder next to the executable instead of
//! printing usage into a console that closes immediately. When the console
//! window belongs to this process alone, it waits for Enter before closing so
//! the result stays readable. Any explicit arguments take the normal CLI path.

use std::ffi::OsString;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

/// Gameplay pool for the current supported build (26796548 / ABC 8771a971).
/// Other builds are rejected by the fingerprint and ABC-hash gates in ce-rebind.
const CURRENT_GAMEPLAY_POOL_INDEX: &str = "670";

pub fn is_double_click_launch() -> bool {
    std::env::args_os().len() == 1
}

fn out_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("out")))
        .unwrap_or_else(|| PathBuf::from("out"))
}

/// argv for the default double-click action.
pub fn default_args() -> Vec<OsString> {
    let exe = std::env::args_os()
        .next()
        .unwrap_or_else(|| OsString::from("brawlhalla-dumper"));
    vec![
        exe,
        "ce-rebind".into(),
        "--out-dir".into(),
        out_dir().into_os_string(),
        "--pool-index".into(),
        CURRENT_GAMEPLAY_POOL_INDEX.into(),
        "--max-scan-mib".into(),
        "1024".into(),
        "--pretty".into(),
    ]
}

pub fn print_banner() {
    println!(
        "Brawlhalla Dumper {} (read-only)",
        env!("CARGO_PKG_VERSION")
    );
    println!("Start Brawlhalla and enter Training Room, then let this run.");
    println!("Dumping to {}", out_dir().display());
    println!();
}

pub fn finish(result: &Result<(), Box<dyn std::error::Error>>) {
    println!();
    match result {
        Ok(()) => {
            println!("Done. Snapshot, manifest, OFFSETS.md and table.ct are in:");
            println!("  {}", out_dir().display());
        }
        Err(e) => {
            println!("Dump failed: {e}");
            println!(
                "Make sure Brawlhalla is running and you are in Training Room, then try again."
            );
        }
    }
    if console_owned_by_this_process() {
        print!("\nPress Enter to close...");
        let _ = io::stdout().flush();
        let _ = io::stdin().lock().read_line(&mut String::new());
    }
}

/// True when the console was created for this process (Explorer launch) rather
/// than inherited from a terminal that will stay open on its own.
#[cfg(windows)]
fn console_owned_by_this_process() -> bool {
    use windows_sys::Win32::System::Console::GetConsoleProcessList;
    let mut pids = [0u32; 2];
    // SAFETY: the buffer is valid for `pids.len()` u32 writes.
    let attached = unsafe { GetConsoleProcessList(pids.as_mut_ptr(), pids.len() as u32) };
    attached == 1
}

#[cfg(not(windows))]
fn console_owned_by_this_process() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_args_run_ce_rebind_into_out_next_to_exe() {
        let args = default_args();
        assert_eq!(args[1], "ce-rebind");
        assert_eq!(args[2], "--out-dir");
        assert!(PathBuf::from(&args[3]).ends_with("out"));
        assert_eq!(args[4], "--pool-index");
        assert_eq!(args[5], CURRENT_GAMEPLAY_POOL_INDEX);
        assert!(args.iter().any(|a| a == "--pretty"));
    }

    #[test]
    fn default_args_parse_as_a_valid_cli_invocation() {
        use clap::Parser;
        let cli = crate::cli::Cli::try_parse_from(default_args()).unwrap();
        assert!(matches!(cli.command, crate::cli::Command::CeRebind { .. }));
    }
}
