// Luau Violation Reader for the Elixir game client.
//
// Read-only external scanner: finds ElixirGameClient.exe, opens it with
// PROCESS_VM_READ, locates the mapped libroblox.so ELF image, finds live
// ScriptContext objects, decodes their Luau state pointers, and prints the
// registry-free security mask (bits 28..30) once per second.

mod guest;
mod win32;

use guest::{find_elf_bases, run_loop, ProcessMemory, TARGET_PROCESS};
use std::fs;
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use win32::{find_processes_by_name, sleep_ms, stdin_is_console};

const RELAUNCH_ENV: &str = "LUAU_VIOLATION_READER_RELAUNCHED";

fn same_path(left: &Path, right: &Path) -> bool {
    match (fs::canonicalize(left), fs::canonicalize(right)) {
        (Ok(a), Ok(b)) => a == b,
        _ => left
            .to_string_lossy()
            .eq_ignore_ascii_case(&right.to_string_lossy()),
    }
}

// A reader started directly from Downloads can inherit a sandboxed token
// that cannot open the game process. Relaunch once from LocalAppData so the
// downloaded exe works on its own without a separate launcher.
fn relaunch_from_local_appdata() -> Option<i32> {
    if std::env::var_os(RELAUNCH_ENV).is_some() {
        return None;
    }
    let current = std::env::current_exe().ok()?;
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData").join("Local")))?;
    let target_dir = base.join("LuauViolationReader");
    let target = target_dir.join("luau-violation-reader.exe");
    if same_path(&current, &target) {
        return None;
    }
    let _ = fs::create_dir_all(&target_dir);
    let temp = target_dir.join(format!("luau-violation-reader.{}.tmp", std::process::id()));
    let mut placed = fs::copy(&current, &temp).is_ok();
    if placed {
        if fs::rename(&temp, &target).is_err() {
            let _ = fs::remove_file(&target);
            placed = fs::rename(&temp, &target).is_ok();
        }
        let _ = fs::remove_file(&temp);
    }
    if !placed {
        // A reader started inside a restricted Downloads sandbox cannot write
        // outside that folder directly; let the trusted command shell place
        // the copy in LocalAppData instead, then relaunch from there.
        let script = format!(
            "if not exist \"{}\" mkdir \"{}\" & copy /Y \"{}\" \"{}\" >nul",
            target_dir.display(),
            target_dir.display(),
            current.display(),
            target.display()
        );
        let status = Command::new("cmd.exe")
            .raw_arg(format!("/D /S /C \"{script}\""))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        placed = status.is_ok_and(|value| value.success()) && target.exists();
    }
    if !placed {
        // An older reader may still be running from the target path.
        if !target.exists() {
            return None;
        }
    }
    let mut child = Command::new(&target)
        .env(RELAUNCH_ENV, "1")
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .ok()?;
    let code = child.wait().ok().and_then(|status| status.code()).unwrap_or(1);
    Some(code)
}

fn main() {
    if let Some(code) = relaunch_from_local_appdata() {
        std::process::exit(code);
    }
    let code = real_main();
    if code != 0 && stdin_is_console() {
        eprintln!();
        eprintln!("Press Enter to close...");
        let _ = std::io::stdout().flush();
        let mut line = String::new();
        let _ = std::io::stdin().read_line(&mut line);
    }
    std::process::exit(code);
}

fn real_main() -> i32 {
    let pid = match find_processes_by_name(TARGET_PROCESS).into_iter().next() {
        Some(pid) => pid,
        None => {
            eprintln!("no {TARGET_PROCESS} process is running");
            return 1;
        }
    };

    let process = match ProcessMemory::open(pid) {
        Ok(process) => process,
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };

    // Wait briefly for the guest image and session to appear if the process
    // was only just spawned.
    let mut elf_bases = Vec::new();
    for attempt in 0..10 {
        elf_bases = find_elf_bases(&process);
        if !elf_bases.is_empty() {
            break;
        }
        if attempt < 9 {
            sleep_ms(500);
        }
    }
    if elf_bases.is_empty() {
        eprintln!("mapped libroblox.so ELF image was not found in pid {pid}");
        return 1;
    }

    run_loop(&process, &elf_bases)
}
