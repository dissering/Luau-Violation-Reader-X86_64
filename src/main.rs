// Luau Violation Reader for the Elixir game client.
//
// Read-only external scanner: finds ElixirGameClient.exe, opens it with
// PROCESS_VM_READ, locates the mapped libroblox.so ELF image, finds live
// ScriptContext objects, decodes their Luau state pointers, and prints the
// registry-free security mask (bits 28..30) once per second.

mod guest;
mod win32;

use guest::{find_elf_bases, run_loop, ProcessMemory, TARGET_PROCESS};
use win32::{find_processes_by_name, sleep_ms};

fn main() {
    std::process::exit(real_main());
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
