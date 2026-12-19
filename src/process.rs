use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use thiserror::Error;

pub const CANDIDATE_EXES: &[&str] = &["PlantsVsZombies.exe", "popcapgame1.exe"];

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ProcessError {
    #[error("Invalid or unreadable target address 0x{0:08X}")]
    InvalidAddress(u32),
    #[error("Target process exited")]
    ProcessExited,
    #[error("Memory operation failed: {0}")]
    Os(String),
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum AttachError {
    #[error("Game is not running (waiting for PlantsVsZombies.exe or popcapgame1.exe)")]
    NotRunning,
    #[error("Access denied opening process. If the game runs as administrator, run the trainer with the same privilege level.")]
    AccessDenied,
    #[error("Multiple matching game processes found: {0}")]
    MultipleCandidates(String),
    #[error("Process attachment is only supported on Windows")]
    UnsupportedPlatform,
    #[error("Failed to inspect game process: {0}")]
    Os(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub exe_name: String,
    pub exe_path: PathBuf,
    pub exe_size: u64,
    pub exe_sha256: String,
    pub module_base: u32,
    pub module_size: u32,
}

impl ProcessInfo {
    pub fn hash_prefix(&self) -> &str {
        let end = self.exe_sha256.len().min(8);
        &self.exe_sha256[..end]
    }
}

pub trait MemoryBackend {
    fn read(&self, addr: u32, buf: &mut [u8]) -> Result<(), ProcessError>;
    fn write(&mut self, addr: u32, bytes: &[u8]) -> Result<(), ProcessError>;

    fn read_u32(&self, addr: u32) -> Result<u32, ProcessError> {
        let mut buf = [0u8; 4];
        self.read(addr, &mut buf)?;
        Ok(u32::from_le_bytes(buf))
    }

    fn read_i32(&self, addr: u32) -> Result<i32, ProcessError> {
        let mut buf = [0u8; 4];
        self.read(addr, &mut buf)?;
        Ok(i32::from_le_bytes(buf))
    }

    fn write_u32(&mut self, addr: u32, val: u32) -> Result<(), ProcessError> {
        self.write(addr, &val.to_le_bytes())
    }

    fn write_i32(&mut self, addr: u32, val: i32) -> Result<(), ProcessError> {
        self.write(addr, &val.to_le_bytes())
    }
}

pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{b:02x}");
    }
    Ok(hex)
}

pub fn is_candidate_exe(name: &str) -> bool {
    CANDIDATE_EXES
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(name))
}

pub fn is_matching_module_name(module_name: &str, exe_name: &str) -> bool {
    module_name.eq_ignore_ascii_case(exe_name)
}

#[cfg(not(windows))]
pub struct GameProcess {
    info: ProcessInfo,
}

#[cfg(not(windows))]
impl GameProcess {
    pub fn info(&self) -> &ProcessInfo {
        &self.info
    }

    pub fn is_alive(&self) -> bool {
        false
    }

    pub fn is_foreground(&self) -> bool {
        false
    }

    pub fn allocate_code_cave(&mut self, _size: usize) -> Result<u32, ProcessError> {
        Err(ProcessError::Os("Not supported on this platform".to_string()))
    }

    pub fn free_code_cave(&mut self, _addr: u32) -> Result<(), ProcessError> {
        Err(ProcessError::Os("Not supported on this platform".to_string()))
    }
}

#[cfg(not(windows))]
impl MemoryBackend for GameProcess {
    fn read(&self, _addr: u32, _buf: &mut [u8]) -> Result<(), ProcessError> {
        Err(ProcessError::Os("Not supported on this platform".to_string()))
    }

    fn write(&mut self, _addr: u32, _bytes: &[u8]) -> Result<(), ProcessError> {
        Err(ProcessError::Os("Not supported on this platform".to_string()))
    }
}

#[cfg(not(windows))]
pub fn attach() -> Result<GameProcess, AttachError> {
    Err(AttachError::UnsupportedPlatform)
}

#[derive(Default)]
pub struct HotkeyPoller {
    prev_page_up: bool,
    prev_page_down: bool,
}

impl HotkeyPoller {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn step_from_raw_states(&mut self, game_focused: bool, up_state: u16, dn_state: u16) -> i8 {
        if !game_focused {
            self.prev_page_up = false;
            self.prev_page_down = false;
            return 0;
        }
        let up_down = (up_state & 0x8000) != 0;
        let up_latched = (up_state & 0x0001) != 0;
        let dn_down = (dn_state & 0x8000) != 0;
        let dn_latched = (dn_state & 0x0001) != 0;

        let mut delta = 0i8;
        if (up_down && !self.prev_page_up) || (!up_down && up_latched) {
            delta += 1;
        }
        if (dn_down && !self.prev_page_down) || (!dn_down && dn_latched) {
            delta -= 1;
        }
        self.prev_page_up = up_down;
        self.prev_page_down = dn_down;
        delta
    }

    #[cfg(not(windows))]
    pub fn poll_step(&mut self, _game_focused: bool) -> i8 {
        0
    }

    #[cfg(windows)]
    pub fn poll_step(&mut self, game_focused: bool) -> i8 {
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_NEXT, VK_PRIOR};
        // Always call GetAsyncKeyState even while unfocused to drain latched 0x0001 bits.
        let up_state = unsafe { GetAsyncKeyState(VK_PRIOR.0 as i32) } as u16;
        let dn_state = unsafe { GetAsyncKeyState(VK_NEXT.0 as i32) } as u16;
        self.step_from_raw_states(game_focused, up_state, dn_state)
    }
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::ffi::c_void;
    use std::mem::size_of;
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED, HANDLE, STILL_ACTIVE};
    use windows::Win32::System::Diagnostics::Debug::{
        FlushInstructionCache, ReadProcessMemory, WriteProcessMemory,
    };
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Module32FirstW, Module32NextW, Process32FirstW, Process32NextW,
        MODULEENTRY32W, PROCESSENTRY32W, TH32CS_SNAPMODULE, TH32CS_SNAPMODULE32,
        TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::Memory::{
        VirtualAllocEx, VirtualFreeEx, VirtualProtectEx, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE,
        PAGE_EXECUTE_READWRITE, PAGE_PROTECTION_FLAGS,
    };
    use windows::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE,
    };

    struct HandleGuard(HANDLE);

    impl Drop for HandleGuard {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }

    pub struct GameProcess {
        raw_handle: isize,
        info: ProcessInfo,
    }

    impl GameProcess {
        fn handle(&self) -> HANDLE {
            HANDLE(self.raw_handle as *mut c_void)
        }

        pub fn info(&self) -> &ProcessInfo {
            &self.info
        }

        pub fn is_alive(&self) -> bool {
            let mut code = 0u32;
            let ok = unsafe { GetExitCodeProcess(self.handle(), &mut code) }.is_ok();
            ok && code == STILL_ACTIVE.0 as u32
        }

        pub fn is_foreground(&self) -> bool {
            use windows::Win32::UI::WindowsAndMessaging::{
                GetForegroundWindow, GetWindowThreadProcessId,
            };
            let hwnd = unsafe { GetForegroundWindow() };
            if hwnd.0.is_null() {
                return false;
            }
            let mut fg_pid = 0u32;
            unsafe {
                let _ = GetWindowThreadProcessId(hwnd, Some(&mut fg_pid));
            }
            fg_pid == self.info.pid
        }

        pub fn allocate_code_cave(&mut self, size: usize) -> Result<u32, ProcessError> {
            let ptr = unsafe {
                VirtualAllocEx(
                    self.handle(),
                    None,
                    size,
                    MEM_COMMIT | MEM_RESERVE,
                    PAGE_EXECUTE_READWRITE,
                )
            };
            if ptr.is_null() {
                return Err(ProcessError::Os("VirtualAllocEx returned null".to_string()));
            }
            let addr = ptr as usize;
            match u32::try_from(addr) {
                Ok(addr32) => Ok(addr32),
                Err(_) => {
                    unsafe {
                        let _ = VirtualFreeEx(self.handle(), ptr, 0, MEM_RELEASE);
                    }
                    Err(ProcessError::Os(format!(
                        "Allocated address 0x{addr:X} exceeds 32-bit range; allocation freed"
                    )))
                }
            }
        }

        pub fn free_code_cave(&mut self, addr: u32) -> Result<(), ProcessError> {
            unsafe {
                VirtualFreeEx(self.handle(), addr as usize as *mut c_void, 0, MEM_RELEASE)
                    .map_err(|e| ProcessError::Os(format!("VirtualFreeEx failed: {e}")))
            }
        }
    }

    impl Drop for GameProcess {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseHandle(self.handle());
            }
        }
    }

    impl MemoryBackend for GameProcess {
        fn read(&self, addr: u32, buf: &mut [u8]) -> Result<(), ProcessError> {
            if !self.is_alive() {
                return Err(ProcessError::ProcessExited);
            }
            let mut read = 0usize;
            unsafe {
                ReadProcessMemory(
                    self.handle(),
                    addr as usize as *const c_void,
                    buf.as_mut_ptr() as *mut c_void,
                    buf.len(),
                    Some(&mut read),
                )
                .map_err(|e| ProcessError::Os(format!("ReadProcessMemory(0x{addr:08X}) failed: {e}")))?;
            }
            if read != buf.len() {
                return Err(ProcessError::InvalidAddress(addr));
            }
            Ok(())
        }

        fn write(&mut self, addr: u32, bytes: &[u8]) -> Result<(), ProcessError> {
            if !self.is_alive() {
                return Err(ProcessError::ProcessExited);
            }
            let target = addr as usize as *mut c_void;
            let mut old_protect = PAGE_PROTECTION_FLAGS(0);
            unsafe {
                VirtualProtectEx(
                    self.handle(),
                    target,
                    bytes.len(),
                    PAGE_EXECUTE_READWRITE,
                    &mut old_protect,
                )
                .map_err(|e| ProcessError::Os(format!("VirtualProtectEx(0x{addr:08X}) failed: {e}")))?;
            }
            let mut written = 0usize;
            let write_res = unsafe {
                WriteProcessMemory(
                    self.handle(),
                    target,
                    bytes.as_ptr() as *const c_void,
                    bytes.len(),
                    Some(&mut written),
                )
            };
            unsafe {
                let mut ignored = PAGE_PROTECTION_FLAGS(0);
                let _ = VirtualProtectEx(self.handle(), target, bytes.len(), old_protect, &mut ignored);
                let _ = FlushInstructionCache(self.handle(), Some(target), bytes.len());
            }
            write_res.map_err(|e| {
                ProcessError::Os(format!("WriteProcessMemory(0x{addr:08X}) failed: {e}"))
            })?;
            if written != bytes.len() {
                return Err(ProcessError::InvalidAddress(addr));
            }
            Ok(())
        }
    }

    fn utf16_z_to_string(buf: &[u16]) -> String {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..len])
    }

    fn find_candidates() -> Result<Vec<(u32, String)>, AttachError> {
        let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }
            .map_err(|e| AttachError::Os(format!("CreateToolhelp32Snapshot failed: {e}")))?;
        let _guard = HandleGuard(snap);

        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut found = Vec::new();
        if unsafe { Process32FirstW(snap, &mut entry) }.is_err() {
            return Ok(found);
        }
        loop {
            let name = utf16_z_to_string(&entry.szExeFile);
            if is_candidate_exe(&name) {
                found.push((entry.th32ProcessID, name));
            }
            if unsafe { Process32NextW(snap, &mut entry) }.is_err() {
                break;
            }
        }
        Ok(found)
    }

    fn query_main_module(pid: u32, exe_name: &str) -> Result<(u32, u32), AttachError> {
        let snap = unsafe {
            CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid)
        }
        .map_err(|e| AttachError::Os(format!("Module snapshot failed: {e}")))?;
        let _guard = HandleGuard(snap);

        let mut entry = MODULEENTRY32W {
            dwSize: size_of::<MODULEENTRY32W>() as u32,
            ..Default::default()
        };
        unsafe { Module32FirstW(snap, &mut entry) }
            .map_err(|e| AttachError::Os(format!("Module32FirstW failed: {e}")))?;
        loop {
            let mod_name = utf16_z_to_string(&entry.szModule);
            if is_matching_module_name(&mod_name, exe_name) {
                let base = u32::try_from(entry.modBaseAddr as usize).map_err(|_| {
                    AttachError::Os("Main module base exceeds 32-bit range".to_string())
                })?;
                return Ok((base, entry.modBaseSize));
            }
            if unsafe { Module32NextW(snap, &mut entry) }.is_err() {
                break;
            }
        }
        Err(AttachError::Os(format!(
            "Main module '{exe_name}' not found in process {pid}"
        )))
    }

    fn query_exe_path(handle: HANDLE) -> Result<PathBuf, AttachError> {
        let mut buf = vec![0u16; 1024];
        let mut size = buf.len() as u32;
        unsafe {
            QueryFullProcessImageNameW(
                handle,
                PROCESS_NAME_WIN32,
                PWSTR(buf.as_mut_ptr()),
                &mut size,
            )
        }
        .map_err(|e| AttachError::Os(format!("QueryFullProcessImageNameW failed: {e}")))?;
        Ok(PathBuf::from(String::from_utf16_lossy(&buf[..size as usize])))
    }

    pub fn attach() -> Result<GameProcess, AttachError> {
        let candidates = find_candidates()?;
        if candidates.is_empty() {
            return Err(AttachError::NotRunning);
        }
        if candidates.len() > 1 {
            let summary = candidates
                .iter()
                .map(|(pid, name)| format!("{name} ({pid})"))
                .collect::<Vec<_>>()
                .join(", ");
            return Err(AttachError::MultipleCandidates(summary));
        }

        let (pid, exe_name) = candidates.into_iter().next().unwrap();
        let access = PROCESS_QUERY_INFORMATION
            | PROCESS_VM_READ
            | PROCESS_VM_WRITE
            | PROCESS_VM_OPERATION;
        let handle = unsafe { OpenProcess(access, false, pid) }.map_err(|e| {
            if e.code() == ERROR_ACCESS_DENIED.to_hresult() {
                AttachError::AccessDenied
            } else {
                AttachError::Os(format!("OpenProcess({pid}) failed: {e}"))
            }
        })?;
        let raw_handle = handle.0 as isize;
        let exe_path = match query_exe_path(handle) {
            Ok(p) => p,
            Err(e) => {
                unsafe {
                    let _ = CloseHandle(handle);
                }
                return Err(e);
            }
        };
        let (module_base, module_size) = match query_main_module(pid, &exe_name) {
            Ok(m) => m,
            Err(e) => {
                unsafe {
                    let _ = CloseHandle(handle);
                }
                return Err(e);
            }
        };
        let exe_size = std::fs::metadata(&exe_path)
            .map(|m| m.len())
            .map_err(|e| {
                unsafe {
                    let _ = CloseHandle(handle);
                }
                AttachError::Os(format!("Failed to stat {}: {e}", exe_path.display()))
            })?;
        let exe_sha256 = sha256_file(&exe_path).map_err(|e| {
            unsafe {
                let _ = CloseHandle(handle);
            }
            AttachError::Os(format!("Failed to hash {}: {e}", exe_path.display()))
        })?;

        Ok(GameProcess {
            raw_handle,
            info: ProcessInfo {
                pid,
                exe_name,
                exe_path,
                exe_size,
                exe_sha256,
                module_base,
                module_size,
            },
        })
    }
}

#[cfg(windows)]
pub use win::{attach, GameProcess};
