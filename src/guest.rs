// Elixir guest layout and the read-only scanners built on it.
//
// Build pinned: Roblox Android x86-64 2.750.0.2046 (version code 25104),
// mapped in-memory as libroblox.so inside ElixirGameClient.exe.
//
// The layout mirrors the offsets used by the executor's elixir-guest crate:
//   - ScriptContext is located by its vtable RVA inside the mapped ELF image.
//   - The two encoded lua_State pointers sit at ScriptContext+0x470 and +0x790
//     (global state and actor state facets, stride 0x320).
//   - Each slot decodes by subtracting its own low 32-bit address from both
//     32-bit halves.
//   - lua_State+0x18 is global_State*; global_State+0x630 holds the 32-bit
//     registry-free flags whose bits 28..30 are the Luau security violation
//     mask (set = clean, cleared = a violated check).

use crate::win32::{
    last_error, sleep_ms, MemoryBasicInformation, OwnedHandle, Dword, Handle, MEM_COMMIT,
    MEM_IMAGE, PAGE_GUARD, PAGE_NOACCESS, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ,
};

pub const TARGET_PROCESS: &str = "ElixirGameClient.exe";

pub const ELF_MACHINE_X86_64: u16 = 62;
pub const ELF_TYPE_DYN: u16 = 3;

pub const RVA_SCRIPT_CONTEXT_VTABLE: usize = 0x6FE_1028;
pub const RVA_DESCRIBED_SCRIPT_CONTEXT_VTABLE: usize = 0x704_3D70;

pub const SCRIPT_CONTEXT_GLOBAL_STATE: usize = 0x470;
pub const SCRIPT_CONTEXT_ACTOR_STATE: usize = 0x790;
pub const LUA_STATE_GLOBAL: usize = 0x18;
pub const GLOBAL_STATE_REGISTRY_FREE: usize = 0x630;

pub const USER_MIN_ADDRESS: usize = 0x0000_0000_0001_0000;
pub const USER_MAX_ADDRESS: usize = 0x0000_7FFF_FFFF_FFFF;
pub const MEM_PRIVATE_SCAN_CHUNK: usize = 4 << 20;

pub fn looks_like_ptr(value: usize) -> bool {
    value >= USER_MIN_ADDRESS && value < USER_MAX_ADDRESS
}

pub struct ProcessMemory {
    handle: OwnedHandle,
}

impl ProcessMemory {
    pub fn open(pid: u32) -> Result<Self, String> {
        let raw = unsafe {
            crate::win32::OpenProcess(PROCESS_VM_READ | PROCESS_QUERY_INFORMATION, 0, pid)
        };
        let handle = OwnedHandle::new(raw)
            .ok_or_else(|| format!("OpenProcess({pid}) failed ({})", last_error()))?;
        Ok(Self { handle })
    }

    fn raw(&self) -> Handle {
        self.handle.raw()
    }

    pub fn read_exact(&self, address: usize, out: &mut [u8]) -> bool {
        if address == 0 || out.is_empty() {
            return false;
        }
        let mut done: usize = 0;
        let ok = unsafe {
            crate::win32::ReadProcessMemory(
                self.raw(),
                address as *const core::ffi::c_void,
                out.as_mut_ptr() as *mut core::ffi::c_void,
                out.len(),
                &mut done,
            )
        };
        ok != 0 && done == out.len()
    }

    pub fn read_u32(&self, address: usize) -> Option<u32> {
        let mut bytes = [0u8; 4];
        self.read_exact(address, &mut bytes)
            .then(|| u32::from_le_bytes(bytes))
    }

    pub fn read_u64(&self, address: usize) -> Option<u64> {
        let mut bytes = [0u8; 8];
        self.read_exact(address, &mut bytes)
            .then(|| u64::from_le_bytes(bytes))
    }

    pub fn query_region(&self, address: usize) -> Option<MemoryBasicInformation> {
        let mut info = MemoryBasicInformation::zeroed();
        let written = unsafe {
            crate::win32::VirtualQueryEx(
                self.raw(),
                address as *const core::ffi::c_void,
                &mut info,
                core::mem::size_of::<MemoryBasicInformation>(),
            )
        };
        (written != 0).then_some(info)
    }
}

fn region_readable(info: &MemoryBasicInformation) -> bool {
    info.state == MEM_COMMIT
        && info.protect & PAGE_NOACCESS == 0
        && info.protect & PAGE_GUARD == 0
}

fn readable_protect(protect: Dword) -> bool {
    let base = protect & 0xFF;
    matches!(
        base,
        0x02 // PAGE_READONLY
            | 0x04 // PAGE_READWRITE
            | 0x08 // PAGE_WRITECOPY
            | 0x20 // PAGE_EXECUTE_READ
            | 0x40 // PAGE_EXECUTE_READWRITE
            | 0x80 // PAGE_EXECUTE_WRITECOPY
    )
}

/// Find mapped 64-bit x86-64 ELF shared images (Elixir maps libroblox.so by hand).
pub fn find_elf_bases(process: &ProcessMemory) -> Vec<usize> {
    let mut bases = Vec::new();
    let mut address = USER_MIN_ADDRESS;
    while address < USER_MAX_ADDRESS {
        let Some(info) = process.query_region(address) else {
            break;
        };
        let base = info.base_address;
        let size = info.region_size;
        if size == 0 {
            break;
        }
        let next = match base.checked_add(size) {
            Some(value) => value,
            None => break,
        };

        if region_readable(&info) && size >= 0x10_0000 {
            let mut header = [0u8; 64];
            if process.read_exact(base, &mut header)
                && header[0] == 0x7F
                && header[1] == b'E'
                && header[2] == b'L'
                && header[3] == b'F'
                && header[4] == 2 // ELFCLASS64
                && header[5] == 1 // ELFDATA2LSB
            {
                let kind = u16::from_le_bytes([header[16], header[17]]);
                let machine = u16::from_le_bytes([header[18], header[19]]);
                if machine == ELF_MACHINE_X86_64 && kind == ELF_TYPE_DYN {
                    bases.push(base);
                }
            }
        }

        if next <= address {
            break;
        }
        address = next;
    }
    bases
}

enum DecodedState {
    Empty,
    Pointer(usize),
    Invalid,
}

/// Decode an encoded lua_State slot: both halves have the slot's low 32-bit
/// address subtracted during encoding.
fn decode_state(process: &ProcessMemory, slot: usize) -> DecodedState {
    let Some(raw) = process.read_u64(slot) else {
        return DecodedState::Invalid;
    };
    let low = raw as u32;
    let high = (raw >> 32) as u32;
    if low == 0 && high == 0 {
        return DecodedState::Empty;
    }
    let key = slot as u32;
    let value = u64::from(low.wrapping_sub(key))
        | (u64::from(high.wrapping_sub(key)) << 32);
    let value = value as usize;
    if looks_like_ptr(value) {
        DecodedState::Pointer(value)
    } else {
        DecodedState::Invalid
    }
}

fn lua_state_global(process: &ProcessMemory, lua_state: usize) -> Option<usize> {
    let global = process.read_u64(lua_state + LUA_STATE_GLOBAL)? as usize;
    looks_like_ptr(global).then_some(global)
}

fn is_valid_lua_state(process: &ProcessMemory, lua_state: usize) -> bool {
    if !looks_like_ptr(lua_state) {
        return false;
    }
    let Some(global) = lua_state_global(process, lua_state) else {
        return false;
    };
    process
        .read_u32(global + GLOBAL_STATE_REGISTRY_FREE)
        .is_some()
}

fn is_script_context(process: &ProcessMemory, candidate: usize) -> bool {
    match decode_state(process, candidate + SCRIPT_CONTEXT_GLOBAL_STATE) {
        DecodedState::Pointer(lua_state) => is_valid_lua_state(process, lua_state),
        _ => false,
    }
}

/// Find every live ScriptContext object belonging to the supplied guest image(s).
pub fn find_all_script_contexts(process: &ProcessMemory, elf_bases: &[usize]) -> Vec<usize> {
    let mut wanted: Vec<usize> = Vec::new();
    for &base in elf_bases {
        for rva in [RVA_SCRIPT_CONTEXT_VTABLE, RVA_DESCRIBED_SCRIPT_CONTEXT_VTABLE] {
            let address = base.wrapping_add(rva);
            if !wanted.contains(&address) {
                wanted.push(address);
            }
        }
    }
    if wanted.is_empty() {
        return Vec::new();
    }

    let mut found: Vec<usize> = Vec::new();
    let mut address = USER_MIN_ADDRESS;
    while address < USER_MAX_ADDRESS {
        let Some(info) = process.query_region(address) else {
            break;
        };
        let base = info.base_address;
        let size = info.region_size;
        if size == 0 {
            break;
        }
        let next = match base.checked_add(size) {
            Some(value) => value,
            None => break,
        };

        // Mirror the original reader's skip_image pass: ScriptContext lives on
        // the heap, not inside a mapped module image.
        let readable = region_readable(&info)
            && readable_protect(info.protect)
            && info.region_type != MEM_IMAGE;
        if readable {
            let mut buffer = vec![0u8; MEM_PRIVATE_SCAN_CHUNK];
            let mut offset = 0usize;
            while offset < size {
                let length = MEM_PRIVATE_SCAN_CHUNK.min(size - offset);
                let chunk = &mut buffer[..length];
                if process.read_exact(base + offset, chunk) {
                    let mut cursor = 0usize;
                    while cursor + 8 <= length {
                        let value = u64::from_le_bytes(
                            chunk[cursor..cursor + 8].try_into().expect("8-byte window"),
                        ) as usize;
                        if wanted.contains(&value) {
                            let candidate = base + offset + cursor;
                            if is_script_context(process, candidate)
                                && !found.contains(&candidate)
                            {
                                found.push(candidate);
                            }
                        }
                        cursor += 8;
                    }
                }
                offset += length;
            }
        }

        if next <= address {
            break;
        }
        address = next;
    }
    found
}

/// Read the security mask from one encoded state slot.
/// Returns None when the slot cannot be decoded or its global flags are unreadable.
fn state_bits(process: &ProcessMemory, slot: usize) -> Option<u32> {
    match decode_state(process, slot) {
        DecodedState::Empty => Some(0x7),
        DecodedState::Invalid => None,
        DecodedState::Pointer(lua_state) => {
            if !is_valid_lua_state(process, lua_state) {
                return None;
            }
            let global = lua_state_global(process, lua_state)?;
            let flags = process.read_u32(global + GLOBAL_STATE_REGISTRY_FREE)?;
            Some((flags >> 28) & 0x7)
        }
    }
}

/// Combine the global-state and actor-state masks for one ScriptContext.
/// Mirrors the original: global state is authoritative; actor state narrows it
/// when readable.
pub fn read_violations(process: &ProcessMemory, script_context: usize) -> Option<(u32, u32, u32)> {
    let global_bits = state_bits(process, script_context + SCRIPT_CONTEXT_GLOBAL_STATE)?;
    let (combined, actor_bits) = match state_bits(process, script_context + SCRIPT_CONTEXT_ACTOR_STATE) {
        Some(actor) => (global_bits & actor, actor),
        None => (global_bits, 0x7),
    };
    Some((combined, global_bits, actor_bits))
}

pub fn bit_tag(bit: u32) -> &'static str {
    match bit {
        28 => "vm-operand",
        29 => "gc-object",
        30 => "bytecode-sig",
        _ => "?",
    }
}

pub fn print_violations(value: u32, global_bits: u32, actor_bits: u32) {
    use std::io::Write;
    let mut stdout = std::io::stdout().lock();
    let _ = write!(
        stdout,
        "violations: 0x{value:x} {} g=0x{global_bits:x} a=0x{actor_bits:x}",
        if value == 0x7 { "(clean)" } else { "(detected)" }
    );
    let cleared = (!value) & 0x7;
    if cleared != 0 {
        let _ = write!(stdout, " cleared=");
        let mut first = true;
        for index in 0..3u32 {
            if cleared & (1u32 << index) != 0 {
                if !first {
                    let _ = write!(stdout, ",");
                }
                let bit = 28 + index;
                let _ = write!(stdout, "{}({})", bit_tag(bit), bit);
                first = false;
            }
        }
    }
    let _ = writeln!(stdout);
    let _ = stdout.flush();
}

/// Original reader loop: cache found ScriptContexts, report the worst mask,
/// and rescan when the cached objects stop reading.
pub fn run_loop(process: &ProcessMemory, elf_bases: &[usize]) -> ! {
    let mut contexts: Vec<usize> = Vec::new();
    let mut rescan = true;
    loop {
        if rescan {
            contexts = find_all_script_contexts(process, elf_bases);
            rescan = false;
        }
        if contexts.is_empty() {
            sleep_ms(500);
            rescan = true;
            continue;
        }

        let mut any = false;
        let mut worst = 0x8u32;
        let mut worst_global = 0u32;
        let mut worst_actor = 0u32;
        for &script_context in &contexts {
            let Some((value, global_bits, actor_bits)) =
                read_violations(process, script_context)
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
            println!("failed to read state");
        } else {
            print_violations(worst, worst_global, worst_actor);
        }
        sleep_ms(1000);
    }
}
