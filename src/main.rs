// Luau Violation Reader for the Elixir game client.
//
// Read-only external scanner: opens ElixirGameClient.exe with PROCESS_VM_READ,
// locates the mapped libroblox.so ELF image, finds live ScriptContext objects,
// decodes their Luau state pointers, and prints the registry-free security mask
// (bits 28..30) once per second.

mod guest;
mod win32;

use guest::{
    find_all_script_contexts, find_elf_bases, print_violations, read_violations, run_loop,
    ProcessMemory, TARGET_PROCESS,
};
use win32::{find_processes_by_name, sleep_ms};

const USAGE: &str = concat!(
    "luau-violation-reader (Elixir)\n",
    "\n",
    "usage: luau-violation-reader [options]\n",
    "\n",
    "  --pid <pid>   attach to a specific ElixirGameClient.exe process\n",
    "  --once        scan and print one sample, then exit\n",
    "  -h, --help    this text\n",
    "\n",
    "Without --pid the first running ElixirGameClient.exe is used."
);

fn usage() {
    println!("{USAGE}");
}

struct Args {
    pid: Option<u32>,
    once: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        pid: None,
        once: false,
    };
    let mut iter = std::env::args().skip(1);
    while let Some(flag) = iter.next() {
        match flag.as_str() {
            "--pid" => {
                let value = iter.next().ok_or("--pid needs a process id")?;
                args.pid = Some(
                    value
                        .parse()
                        .map_err(|_| format!("bad process id {value}"))?,
                );
            }
            "--once" => args.once = true,
            "-h" | "--help" => {
                usage();
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(args)
}

fn run_once(process: &ProcessMemory, elf_bases: &[usize]) -> i32 {
    let contexts = find_all_script_contexts(process, elf_bases);
    if contexts.is_empty() {
        eprintln!("no ScriptContext object found; the game may still be loading");
        return 1;
    }
    let mut any = false;
    let mut worst = 0x8u32;
    let mut worst_global = 0u32;
    let mut worst_actor = 0u32;
    for &script_context in &contexts {
        let Some((value, global_bits, actor_bits)) = read_violations(process, script_context)
        else {
            continue;
        };
        any = true;
        if value < worst {
            worst = value;
            worst_global = global_bits;
            worst_actor = actor_bits;
        }
    }
    if !any {
        eprintln!("failed to read state");
        return 1;
    }
    print_violations(worst, worst_global, worst_actor);
    0
}

fn main() {
    std::process::exit(real_main());
}

fn real_main() -> i32 {
    let args = match parse_args() {
        Ok(args) => args,
        Err(error) => {
            eprintln!("error: {error}");
            usage();
            return 2;
        }
    };

    let pid = match args.pid {
        Some(pid) => pid,
        None => match find_processes_by_name(TARGET_PROCESS).into_iter().next() {
            Some(pid) => pid,
            None => {
                eprintln!("no {TARGET_PROCESS} process is running");
                return 1;
            }
        },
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

    if args.once {
        return run_once(&process, &elf_bases);
    }
    run_loop(&process, &elf_bases)
}
