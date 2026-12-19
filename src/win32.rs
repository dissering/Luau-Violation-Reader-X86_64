// Minimal Win32 bindings used by the reader. Read-only process access only.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use core::ffi::c_void;

pub type Bool = i32;
pub type Dword = u32;
pub type Handle = *mut c_void;
pub type Lpvoid = *mut c_void;
pub type Lpcvoid = *const c_void;

pub const INVALID_HANDLE_VALUE: Handle = -1isize as Handle;

pub const TH32CS_SNAPPROCESS: Dword = 0x0000_0002;
pub const PROCESS_QUERY_INFORMATION: Dword = 0x0000_0400;
pub const PROCESS_VM_READ: Dword = 0x0000_0010;

pub const MEM_COMMIT: Dword = 0x0000_1000;
pub const MEM_IMAGE: Dword = 0x0100_0000;
pub const PAGE_NOACCESS: Dword = 0x01;
pub const PAGE_GUARD: Dword = 0x100;

pub const MAX_PATH: usize = 260;
pub const STD_INPUT_HANDLE: Dword = -10i32 as Dword;

#[link(name = "kernel32")]
extern "system" {
    pub fn GetLastError() -> Dword;
    pub fn GetStdHandle(handle: Dword) -> Handle;
    pub fn GetConsoleMode(console: Handle, mode: *mut Dword) -> Bool;
    pub fn CloseHandle(handle: Handle) -> Bool;
    pub fn OpenProcess(access: Dword, inherit: Bool, pid: Dword) -> Handle;
    pub fn ReadProcessMemory(
        process: Handle,
        address: Lpcvoid,
        buffer: Lpvoid,
        size: usize,
        read: *mut usize,
    ) -> Bool;
    pub fn VirtualQueryEx(
        process: Handle,
        address: Lpcvoid,
        info: *mut MemoryBasicInformation,
        length: usize,
    ) -> usize;
    pub fn CreateToolhelp32Snapshot(flags: Dword, pid: Dword) -> Handle;
    pub fn Process32FirstW(snapshot: Handle, entry: *mut ProcessEntry32W) -> Bool;
    pub fn Process32NextW(snapshot: Handle, entry: *mut ProcessEntry32W) -> Bool;
    pub fn Sleep(milliseconds: Dword);
}

pub fn last_error() -> u32 {
    unsafe { GetLastError() }
}

pub fn sleep_ms(milliseconds: u32) {
    unsafe { Sleep(milliseconds) };
}

pub fn stdin_is_console() -> bool {
    let handle = unsafe { GetStdHandle(STD_INPUT_HANDLE) };
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return false;
    }
    let mut mode = 0;
    unsafe { GetConsoleMode(handle, &mut mode) != 0 }
}

pub struct OwnedHandle(Handle);

impl OwnedHandle {
    pub fn new(raw: Handle) -> Option<Self> {
        if raw.is_null() || raw == INVALID_HANDLE_VALUE {
            None
        } else {
            Some(Self(raw))
        }
    }

    pub fn raw(&self) -> Handle {
        self.0
    }
}

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryBasicInformation {
    pub base_address: usize,
    pub allocation_base: usize,
    pub allocation_protect: u32,
    pub _alignment1: u32,
    pub region_size: usize,
    pub state: u32,
    pub protect: u32,
    pub region_type: u32,
    pub _alignment2: u32,
}

impl MemoryBasicInformation {
    pub fn zeroed() -> Self {
        unsafe { core::mem::zeroed() }
    }
}

const _: () = assert!(core::mem::size_of::<MemoryBasicInformation>() == 48);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessEntry32W {
    pub size: u32,
    pub usage: u32,
    pub process_id: u32,
    pub default_heap_id: usize,
    pub module_id: u32,
    pub thread_count: u32,
    pub parent_process_id: u32,
    pub priority_class_base: i32,
    pub flags: u32,
    pub exe_file: [u16; MAX_PATH],
}

impl ProcessEntry32W {
    pub fn zeroed() -> Self {
        let mut value: Self = unsafe { core::mem::zeroed() };
        value.size = core::mem::size_of::<Self>() as u32;
        value
    }

    pub fn exe_name(&self) -> String {
        let end = self
            .exe_file
            .iter()
            .position(|&unit| unit == 0)
            .unwrap_or(self.exe_file.len());
        String::from_utf16_lossy(&self.exe_file[..end])
    }
}

pub fn find_processes_by_name(wanted: &str) -> Vec<u32> {
    let mut found = Vec::new();
    let Some(snapshot) =
        OwnedHandle::new(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) })
    else {
        return found;
    };

    let mut entry = ProcessEntry32W::zeroed();
    if unsafe { Process32FirstW(snapshot.raw(), &mut entry) } == 0 {
        return found;
    }
    loop {
        if entry.exe_name().eq_ignore_ascii_case(wanted) {
            found.push(entry.process_id);
        }
        if unsafe { Process32NextW(snapshot.raw(), &mut entry) } == 0 {
            break;
        }
    }
    found.sort_unstable();
    found
}
