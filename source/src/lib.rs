//! Vicki Mod Tequila, a standalone DLL for Tequila v1.0.0 (Native PC renderer, `HUSTLER2`
//! program, the main target since 0.2.0), and also for LarpSandwich Native and Anachronic
//! (Hustler engine):
//! loads from `mods` (or `bin\mods`) before any game code runs, finds the game's image in memory (the
//! original 1.0.2.1 game code inside the host's converted program), places its hooks ("a lead wears", `wears`), reads its
//! settings from `vicki-mod-tequila.ini` (`settings`), and has a menu on Home (`ui`, with `iat`
//! hiding its keys from the host's input and the game while it is open).
//!
//! This is its own build line (branch `tequila`), separate from the VODKA / larp-more-better
//! line (branch `0.10.0`): its version carries `-tequila` and its files are named
//! `vicki-mod-tequila.*`. 0.2.0-tequila renamed the old Native line and dropped the old
//! `vicki-mod-native.*` names; an old `vicki-mod-native.ini` beside the DLL is copied to the
//! new name once on first load.
//!
//! The log is `vicki-mod-tequila.log` beside this DLL.

#![allow(non_snake_case, static_mut_refs, clippy::missing_safety_doc)]

mod exports;
mod hook;
mod iat;
mod mem;
mod metaped;
mod roster;
mod settings;
mod ui;
// 0.10.0: the 0.9.8 dress hooks are back. Kerosene's Wardrobe calls the game's own dress
// path; the hooks let its composed outfits through and `worn_under` merges their garments
// onto Vicki's base skin (direction A), so Kerosene's clothing changes apply to Vicki.
mod wears;

use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering as AtomicOrdering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{CloseHandle, HMODULE, INVALID_HANDLE_VALUE, SYSTEMTIME, TRUE};
use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows_sys::Win32::System::LibraryLoader::{
    DisableThreadLibraryCalls, GetModuleFileNameW, GetModuleHandleExW, GetModuleHandleW,
    GetProcAddress, LoadLibraryW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
    GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
};
use windows_sys::Win32::System::Memory::{
    MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_GUARD, PAGE_NOACCESS, VirtualQuery,
};
use windows_sys::Win32::System::SystemInformation::{
    GetLocalTime, GetSystemDirectoryW, GetSystemInfo, GlobalMemoryStatusEx, MEMORYSTATUSEX,
    SYSTEM_INFO,
};
use windows_sys::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows_sys::Win32::System::Threading::{
    CreateThread, GetCurrentProcess, GetCurrentProcessId, GetCurrentThreadId,
};


const VERSION: &str = "0.2.0-tequila";

/// The Tequila build's own file names beside the DLL (kept apart from the VODKA/lmb line).
pub(crate) const INI_FILE: &str = "vicki-mod-tequila.ini";
pub(crate) const LOG_FILE: &str = "vicki-mod-tequila.log";

/// The old Native-line settings file, read once to seed the Tequila one after the 0.2.0 rename.
pub(crate) const OLD_INI_FILE: &str = "vicki-mod-native.ini";

/// The log grows to at most this much before it is rolled over to `vicki-mod-tequila.log.1`.
const LOG_LIMIT: u64 = 2 << 20;

/// The game this is for: game_scarlett_master.exe of the Xbox version 1.0.2.1, by its PE header.
const GAME_MACHINE: u16 = 0x8664;
const GAME_TIMESTAMP: u32 = 0x6AF7_83D4;
const GAME_SIZE_OF_IMAGE: u32 = 0x0B06_D000;

/// This DLL's own path, and how it came in.
pub(crate) static SELF_PATH: OnceLock<PathBuf> = OnceLock::new();
static mut AS_PROXY: bool = false;

/// The thread that loaded this DLL (the host's first thread, where its window messages run).
/// Kept for Hustler hosts (LarpSandwich Native / Anachronic), whose window procedure reads
/// its hotkeys from window messages.
static HOST_THREAD: AtomicU32 = AtomicU32::new(0);

/// This DLL's module handle (also what Windows hooks made from here need).
pub(crate) fn own_module() -> HMODULE {
    let mut module: HMODULE = std::ptr::null_mut();
    unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            own_module as *const () as *const u16,
            &mut module,
        );
    }
    module
}

/// The thread that loaded this DLL, 0 if not known yet.
pub(crate) fn host_thread() -> u32 {
    HOST_THREAD.load(AtomicOrdering::Relaxed)
}

/// Hustler hosts (LarpSandwich Native / Anachronic): their game image is built from the game's
/// own bytes with extra sections and the original code and places kept, and their input layer
/// (`hustler_game.dll`) reads keys and pads through its own imports rather than the game's.
pub(crate) fn is_hustler() -> bool {
    let name: Vec<u16> = "hustler_game.dll\0".encode_utf16().collect();
    !unsafe { GetModuleHandleW(name.as_ptr()) }.is_null()
}

/// Tequila v1.0.0 in its Native PC renderer mode: the game's program is the generated
/// `native\tequila.exe` (the original 1.0.2.1 bytes with `.pcdata`/`.pctext` added at its end,
/// marked HUSTLER2), and `tequila_native.dll` is the layer it starts through and stays loaded.
/// Its input layer reads the game window's key messages as well as `GetAsyncKeyState`, so the
/// Hustler message shield is used for it too; `tequila_native.dll` is in the process before
/// any mod loads. Classic Tequila runs the console version instead and never gets this far.
pub(crate) fn is_tequila() -> bool {
    let name: Vec<u16> = "tequila_native.dll\0".encode_utf16().collect();
    !unsafe { GetModuleHandleW(name.as_ptr()) }.is_null()
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(module: HMODULE, reason: u32, _reserved: *mut c_void) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        DisableThreadLibraryCalls(module);
        if HOST_THREAD.load(AtomicOrdering::Relaxed) == 0 {
            HOST_THREAD.store(GetCurrentThreadId(), AtomicOrdering::Relaxed);
        }
        let path = module_path(module);
        let as_proxy = path
            .file_name()
            .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("winmm.dll"));
        let _ = SELF_PATH.set(path);
        AS_PROXY = as_proxy;
        if as_proxy {
            // The host calls winmm (timeBeginPeriod) before any thread of ours runs: the real
            // functions must be in place now. Windows' winmm.dll needs nothing unusual to load.
            bind_real();
        }
        // The thread starts once the loader lock is released.
        CreateThread(std::ptr::null(), 0, Some(worker), std::ptr::null(), 0, std::ptr::null_mut());
    }
    TRUE
}

/// Fills `VS_SLOTS` from Windows' own winmm.dll, by full path (so not this DLL again).
unsafe fn bind_real() {
    let mut dir = [0u16; 260];
    let n = GetSystemDirectoryW(dir.as_mut_ptr(), dir.len() as u32) as usize;
    if n == 0 || n >= dir.len() {
        return;
    }
    let mut path: Vec<u16> = dir[..n].to_vec();
    path.extend("\\winmm.dll".encode_utf16());
    path.push(0);
    let real = LoadLibraryW(path.as_ptr());
    if real.is_null() {
        return;
    }
    for (i, (name, ordinal)) in exports::EXPORTS.iter().enumerate() {
        let proc = if name.is_empty() {
            GetProcAddress(real, *ordinal as usize as *const u8)
        } else {
            let mut z = name.as_bytes().to_vec();
            z.push(0);
            GetProcAddress(real, z.as_ptr())
        };
        exports::VS_SLOTS[i] = proc.map_or(0, |f| f as usize);
    }
}

fn module_path(module: HMODULE) -> PathBuf {
    let mut buf = [0u16; 1024];
    let n = unsafe { GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    PathBuf::from(String::from_utf16_lossy(&buf[..n.min(buf.len())]))
}

/// The log (A3): one kept-open file, lines buffered and written in batches, a header with the
/// system's facts on the first open, and a roll-over when the file passes LOG_LIMIT — so a
/// long session never leaves an unbounded vicki-mod.log, and a report always carries its
/// context (as larp's play.log does).
struct LogState {
    file: Option<File>,
    pending: Vec<String>,
    written: u64,
    last_flush: Option<Instant>,
}

static LOG: Mutex<LogState> = Mutex::new(LogState {
    file: None,
    pending: Vec::new(),
    written: 0,
    last_flush: None,
});

/// The facts a fresh log starts with: the mod, its host, and the machine.
fn header(host: &str) -> String {
    let mut sys = SYSTEM_INFO::default();
    unsafe { GetSystemInfo(&mut sys) };
    let mut mem = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..unsafe { std::mem::zeroed() }
    };
    let ok = unsafe { GlobalMemoryStatusEx(&mut mem) } != 0;
    let ram = if ok { format!("; {} GiB of RAM", mem.ullTotalPhys / (1 << 30)) } else { String::new() };
    format!(
        "Vicki Mod Tequila {VERSION}\nhost: {host} (pid {})\nmachine: {} logical{}\n\
         log: lines buffered and written in batches; rolled over at {} bytes\n\n",
        unsafe { GetCurrentProcessId() },
        sys.dwNumberOfProcessors,
        ram,
        LOG_LIMIT
    )
}

/// Opens the log fresh (the old one is rolled to `.log.1` when it is too big) with its header.
fn open_log(path: &std::path::Path, host: &str) -> Option<File> {
    if path.exists() {
        if let Ok(meta) = std::fs::metadata(path) {
            if meta.len() > LOG_LIMIT {
                let old = path.with_extension("log.1");
                let _ = std::fs::remove_file(&old);
                let _ = std::fs::rename(path, &old);
            }
        }
    }
    let mut f = OpenOptions::new().create(true).append(true).open(path).ok()?;
    let fresh = f.metadata().map(|m| m.len() == 0).unwrap_or(true);
    if fresh {
        let _ = f.write_all(header(host).as_bytes());
    }
    Some(f)
}

/// A log partition: one short bracket tag in front of each line, so the log can be read and
/// filtered by the subsystem that wrote it. Adapted from beautyLu's `[Editor]` / `[Wardrobe]`
/// tags, reduced to the subsystems this mod actually has.
#[derive(Clone, Copy)]
pub(crate) enum Part {
    Mod,
    Menu,
    Settings,
    Hook,
    Wear,
    Dress,
    Story,
    Redirect,
    Wait,
    Remote,
    Debug,
}

impl Part {
    pub(crate) const fn tag(self) -> &'static str {
        match self {
            Part::Mod => "mod",
            Part::Menu => "menu",
            Part::Settings => "settings",
            Part::Hook => "hook",
            Part::Wear => "wear",
            Part::Dress => "dress",
            Part::Story => "story",
            Part::Redirect => "redirect",
            Part::Wait => "wait",
            Part::Remote => "remote",
            Part::Debug => "debug",
        }
    }
}

pub(crate) fn log_part(part: Part, line: &str) {
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    let stamped = format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}  [{}] {line}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds, part.tag()
    );
    // Stage 1: queue the line, and decide whether it is time to write.
    let due = {
        let mut state = LOG.lock().unwrap_or_else(|e| e.into_inner());
        state.pending.push(stamped);
        if state.file.is_none() && state.pending.len() > 4096 {
            let drop = state.pending.len() - 4096;
            state.pending.drain(..drop);
        }
        state.pending.len() >= 64
            || state.last_flush.map_or(true, |t| t.elapsed() >= Duration::from_secs(1))
    };
    if due {
        flush_log();
    }
}

/// Writes the queued lines to the log file and rolls it over past LOG_LIMIT.
///
/// 0.10.31: also called every 250 ms by a flusher thread, so lines queued while the worker is
/// busy or waiting (e.g. "game found at ...") reach the file right away instead of sitting in
/// memory until the next log line happens to be written.
fn flush_log() {
    let Some(path) = SELF_PATH.get() else { return };
    // Stage 2: take the queued lines out from under the lock.
    let lines = {
        let mut state = LOG.lock().unwrap_or_else(|e| e.into_inner());
        if state.pending.is_empty() {
            return;
        }
        std::mem::take(&mut state.pending)
    };
    // Stage 3: write them (the file handle is ours now, no lock is held).
    let mut file = {
        let state = LOG.lock().unwrap_or_else(|e| e.into_inner());
        match state.file.as_ref() {
            Some(f) => f.try_clone().ok(),
            None => {
                let host = module_path(std::ptr::null_mut()).display().to_string();
                open_log(&path.with_file_name(LOG_FILE), &host)
            }
        }
    };
    let Some(file) = file.as_mut() else { return };
    let mut grew: u64 = 0;
    for l in &lines {
        let _ = writeln!(file, "{l}");
        grew += l.len() as u64 + 1;
    }
    let _ = file.flush();
    // Stage 4: put the facts back, and roll the file over past the limit.
    {
        let mut state = LOG.lock().unwrap_or_else(|e| e.into_inner());
        state.written += grew;
        state.last_flush = Some(Instant::now());
        if state.written > LOG_LIMIT {
            let log_path = path.with_file_name(LOG_FILE);
            let old = log_path.with_extension("log.1");
            let _ = std::fs::remove_file(&old);
            let _ = std::fs::rename(&log_path, &old);
            let host = module_path(std::ptr::null_mut()).display().to_string();
            state.file = open_log(&log_path, &host);
            state.written = 0;
        }
    }
}

unsafe extern "system" fn worker(_: *mut c_void) -> u32 {
    // 0.10.31: the log's batch buffer is also written from its own thread every 250 ms, so a
    // line queued while the worker waits (e.g. "game found at ...") shows up right away.
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_millis(250));
        flush_log();
    });
    let host = module_path(std::ptr::null_mut());
    let how = if AS_PROXY {
        let bound = exports::VS_SLOTS.iter().filter(|&&s| s != 0).count();
        format!("as winmm.dll ({bound} of {} winmm functions passed on)", exports::COUNT)
    } else {
        "from a mods folder".to_string()
    };
    log_part(Part::Mod, &format!(
        "Vicki Mod Tequila {VERSION} loaded {how}; host {} (pid {})",
        host.display(),
        GetCurrentProcessId()
    ));

    // The game's image: looked for every 0.25 s for up to five minutes (the runtime maps it
    // some time after the start).
    let mut game = 0usize;
    for tries in 0..1200 {
        if let Some(base) = find_game() {
            game = base;
            break;
        }
        if tries == 40 {
            log_part(Part::Mod, "still looking for the game image 10 s after load (module list and memory scan)");
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    if game == 0 {
        log_part(Part::Mod, "game NOT found within five minutes (another game version?): the mod stays off");
        return 0;
    }
    if is_hustler() {
        log_part(Part::Mod, &format!("game found at 0x{game:X} (LarpSandwich Native / Anachronic, Hustler; the game's 1.0.2.1 code and places are kept)"));
    } else if is_tequila() {
        log_part(Part::Mod, &format!("game found at 0x{game:X} (Tequila Native PC renderer; the game's 1.0.2.1 code and places are kept)"));
    } else {
        log_part(Part::Mod, &format!("game found at 0x{game:X} (game_scarlett_master.exe 1.0.2.1)"));
    }
    if let Some(line) = settings::reload() {
        log_part(Part::Settings, &line);
    }
    // The hooks: once the code at every hook's place has been as this build has it for 3 s
    // (the runtime may still be setting the code up right after the image appears).
    let mut steady = 0;
    let mut installed = false;
    for _ in 0..1200 {
        steady = if wears::code_ready(game) { steady + 1 } else { 0 };
        if steady >= 12 {
            match wears::install(game) {
                Ok(()) => installed = true,
                Err(e) => {
                    // write_live rolls back anything already written (see its Err text), so
                    // the game runs unchanged; the menu and every-frame work stay off with it.
                    log_part(Part::Hook, &format!("the hooks were NOT placed, the mod stays off: {e}"));
                    log_part(Part::Mod, "the mod is off: no menu (Home) and no every-frame work was started");
                }
            }
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    if !installed && steady < 12 {
        log_part(Part::Hook, "the game's code never looked as this build has it: the mod stays off");
    }

    // Vicki's outfit data in memory (`datapatch`): off in this release. Searching the game's
    // memory took over a minute and changed only copies the game does not dress her from (seen
    // on 2026-12-05); look 14's plain skin comes as its own look 15, by the game's composer, in
    // a later version.
    // The menu (Home by default), with the menu's keys hidden from the game while it is open.
    // 0.1.3-native: Anachronic maps `hustler_game.dll` only when the title starts, after this
    // first IAT pass. `install()` is idempotent, so the loop below repeats it for a bounded
    // window and logs again only if the set of redirected imports changes.
    let mut iat_last: Option<String> = None;
    if installed {
        let line = iat::install();
        log_part(Part::Mod, &line);
        iat_last = Some(line);
        std::thread::spawn(ui::run);
    }

    // From now on: the settings file, read again every second.
    let mut iat_retries = 0usize;
    loop {
        if let Some(line) = settings::reload() {
            log_part(Part::Settings, &line);
        }
        // A late-loaded Hustler input layer (Anachronic) must not read the menu's keys unhidden.
        if installed && iat_retries < 120 {
            iat_retries += 1;
            if iat_retries % 4 == 0 {
                let line = iat::install();
                if iat_last.as_deref() != Some(line.as_str()) {
                    log_part(Part::Mod, &format!("IAT refresh: {line}"));
                    iat_last = Some(line);
                }
            }
        }
        // Test 22: what "body: theirs" lent to a character's record goes back after a few seconds.
        wears::body_give_back(None, true);
        std::thread::sleep(Duration::from_millis(500));
    }
}
/// The bases of the modules the loader has in this process (Toolhelp snapshot). Under VODKA
/// the game image is a renamed module (`larp-image-<hash>.dll`), so it cannot be asked for by
/// the game's file name; it is still on this list.
pub(crate) unsafe fn module_bases() -> Vec<usize> {
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Module32FirstW, Module32NextW, MODULEENTRY32W,
        TH32CS_SNAPMODULE, TH32CS_SNAPMODULE32,
    };
    let mut bases = Vec::new();
    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, GetCurrentProcessId()) };
    if snap.is_null() || snap == INVALID_HANDLE_VALUE {
        return bases;
    }
    let mut e: MODULEENTRY32W = unsafe { std::mem::zeroed() };
    e.dwSize = std::mem::size_of::<MODULEENTRY32W>() as u32;
    if unsafe { Module32FirstW(snap, &mut e) } != 0 {
        loop {
            let base = e.modBaseAddr as usize;
            if base >= 0x1_0000 {
                bases.push(base);
            }
            if unsafe { Module32NextW(snap, &mut e) } == 0 {
                break;
            }
        }
    }
    unsafe { CloseHandle(snap) };
    bases
}

/// 0.1.4-native: whether Kerosene (always loaded with `ViceHook.dll`) is in this process.
/// Cached for two seconds at a time: a mod loader can map it after this DLL, so a single
/// check at startup is not enough, while scanning on every game frame would be wasteful.
/// 0 = unchecked, 1 = present, 2 = absent.
static KEROSENE: AtomicU8 = AtomicU8::new(0);
static KEROSENE_CHECK: Mutex<Option<Instant>> = Mutex::new(None);

fn module_named(needles: &[&str]) -> bool {
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Module32FirstW, Module32NextW, MODULEENTRY32W,
        TH32CS_SNAPMODULE, TH32CS_SNAPMODULE32,
    };
    let mut found = false;
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, GetCurrentProcessId());
        if !snap.is_null() && snap != INVALID_HANDLE_VALUE {
            let mut e: MODULEENTRY32W = std::mem::zeroed();
            e.dwSize = std::mem::size_of::<MODULEENTRY32W>() as u32;
            if Module32FirstW(snap, &mut e) != 0 {
                loop {
                    let name = format!(
                        "{} {}",
                        String::from_utf16_lossy(&e.szModule),
                        String::from_utf16_lossy(&e.szExePath),
                    ).to_ascii_lowercase();
                    if needles.iter().any(|n| name.contains(n)) {
                        found = true;
                        break;
                    }
                    if Module32NextW(snap, &mut e) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
        }
    }
    found
}

pub(crate) fn kerosene_present() -> bool {
    let now = Instant::now();
    if let Ok(mut at) = KEROSENE_CHECK.lock() {
        if let Some(t) = *at {
            if now.saturating_duration_since(t) < Duration::from_secs(2) {
                return KEROSENE.load(AtomicOrdering::Relaxed) == 1;
            }
        }
        *at = Some(now);
    }
    let found = module_named(&["kerosene", "vicehook"]);
    KEROSENE.store(if found { 1 } else { 2 }, AtomicOrdering::Relaxed);
    found
}

/// 0.1.4-native: whether Modmee Character Editor (`modmee.asi`, a VISE plugin) is loaded.
/// Cached for two seconds like Kerosene. Used only for a one-line coexistence note: Modmee
/// can give the lead another person's whole look, which overlaps this mod's face/body pass;
/// the two should not be used as two Vicki providers at once.
static MODMEE: AtomicU8 = AtomicU8::new(0);
static MODMEE_CHECK: Mutex<Option<Instant>> = Mutex::new(None);

pub(crate) fn modmee_present() -> bool {
    let now = Instant::now();
    if let Ok(mut at) = MODMEE_CHECK.lock() {
        if let Some(t) = *at {
            if now.saturating_duration_since(t) < Duration::from_secs(2) {
                return MODMEE.load(AtomicOrdering::Relaxed) == 1;
            }
        }
        *at = Some(now);
    }
    let found = module_named(&["modmee"]);
    MODMEE.store(if found { 1 } else { 2 }, AtomicOrdering::Relaxed);
    found
}

/// Whether the Kerosene conflict-avoidance rules apply right now.
pub(crate) fn kerosene_coexist() -> bool {
    match settings::kerosene_compat() {
        1 => true,
        2 => false,
        _ => kerosene_present(),
    }
}

/// Walks this process's memory for the start of a mapped image whose PE header is the game's.
/// Headers are read with ReadProcessMemory, so a page that goes away meanwhile is only a failed
/// read.
///
/// 0.10.30: first ask the loader for the game's own module (O(1), no memory scan). The scan is
/// the fallback for a host that maps the image under another name or by hand.
///
/// 0.10.31: then every module on the loader's list, judged by `code_ready` alone (the game's
/// code at the hooks' places): VODKA maps the game as `larp-image-<hash>.dll`, so its name is
/// not `game_scarlett_master.exe` and its PE header need not be the file's. Only if neither
/// finds it does the address-space scan run (which can be very slow in a host with many
/// mappings).
unsafe fn find_game() -> Option<usize> {
    let process = GetCurrentProcess();
    let name: Vec<u16> = "game_scarlett_master.exe\0".encode_utf16().collect();
    let module = unsafe { GetModuleHandleW(name.as_ptr()) };
    if !module.is_null() {
        let base = module as usize;
        if is_game_header(process, base) && wears::code_ready(base) {
            return Some(base);
        }
    }
    for base in unsafe { module_bases() } {
        if wears::code_ready(base) {
            return Some(base);
        }
    }
    let mut addr = 0x10000usize;
    let mut info: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
    while addr < 0x7FFF_FFFF_0000 {
        if VirtualQuery(addr as *const c_void, &mut info, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) == 0 {
            break;
        }
        let base = info.BaseAddress as usize;
        let size = info.RegionSize;
        // Not only allocation starts: a runtime may map the image inside a larger reservation.
        if info.State == MEM_COMMIT
            && info.Protect & (PAGE_NOACCESS | PAGE_GUARD) == 0
            && size >= 0x1000
            && is_game_header(process, base)
            // A copy of the file (Darner keeps one) has the same header: only the mapped image
            // has this build's code at the hooks' places.
            && wears::code_ready(base)
        {
            return Some(base);
        }
        let next = base.saturating_add(size);
        if next <= addr {
            break;
        }
        addr = next;
    }
    None
}

unsafe fn is_game_header(process: *mut c_void, base: usize) -> bool {
    let mut h = [0u8; 0x400];
    let mut read = 0usize;
    if ReadProcessMemory(process, base as *const c_void, h.as_mut_ptr().cast(), h.len(), &mut read) == 0
        || read != h.len()
    {
        return false;
    }
    if &h[..2] != b"MZ" {
        return false;
    }
    let pe = u32::from_le_bytes([h[0x3c], h[0x3d], h[0x3e], h[0x3f]]) as usize;
    if pe + 24 + 60 > h.len() || &h[pe..pe + 4] != b"PE\0\0" {
        return false;
    }
    let u16_at = |o: usize| u16::from_le_bytes([h[o], h[o + 1]]);
    let u32_at = |o: usize| u32::from_le_bytes([h[o], h[o + 1], h[o + 2], h[o + 3]]);
    u16_at(pe + 4) == GAME_MACHINE
        && u32_at(pe + 8) == GAME_TIMESTAMP
        && u32_at(pe + 24 + 56) == GAME_SIZE_OF_IMAGE
}
