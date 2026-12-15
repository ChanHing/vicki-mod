//! Skin hooks, ported from the Mandy LARP adaptation layer (GPL-3.0-or-later).
//!
//! Two independent hook points:
//! 1. compose_skin (game+0x27bf6c0) — composes the base skin from overlay sets and native layers.
//! 2. collect_decals (game+0x37437d0) — collects decorative overlays (tattoos, makeup, scars)
//!    applied on top of the skin. This is where tattoos actually live, NOT in compose_skin.
//!
//! The game calls collect_decals with a list of decal keys it wants; the native collector fills
//! a result buffer. Our hook can filter the request (drop tattoo keys) so the native collector
//! never gathers them — the tattoo simply never appears.
//!
//! Four independent modes, set from the F5 menu / ini (`skin = ...`):
//!   0 off       - hooks are placed (harmless) but change nothing.
//!   1 diagnose  - log each distinct (model, layer keys) and (decal tags) once.
//!   2 mandy     - route A: swap in Mandy's nine tattoo-free skin layers.
//!   3 filter    - route B: drop the layers/keys listed in `tattoo_keys` from the ini.
//!   4 auto      - discover Vicki's decal keys on the fly, write them to `tattoo_keys` in the
//!                 ini, and filter with them: no hand-collected hashes needed.
//!
//! Default is diagnose: a first run writes the data needed to finish route B precisely.

use std::ffi::c_void;
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

use windows_sys::Win32::System::Memory::{
    VirtualQuery, MEMORY_BASIC_INFORMATION, MEM_COMMIT,
};

// Every page protection that permits a data read (Windows PAGE_* bits).
const PAGE_READABLE: u32 = 0x0002 | 0x0004 | 0x0008 // readonly, readwrite, writecopy
    | 0x0020 | 0x0040 | 0x0080 // execute_read, execute_readwrite, execute_writecopy
    | 0x1000 | 0x2000; // graphics readonly, graphics readwrite

use crate::hook::{self, Patch, Regs};

/// The skin composer's RVA and its first 12 bytes on game build 1.0.2.1 (the build Mandy's
/// adaptation layer targets, PE timestamp 1794606036). If these bytes differ the hook is not
/// placed — the rest of the mod runs untouched.
const COMPOSE_SKIN: usize = 0x27bf_6c0;
const COMPOSE_SKIN_PROLOGUE: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53,
];

/// The decal collector's RVA (tattoos, makeup, scars — everything applied on top of the skin,
/// separate from compose_skin). Mandy hooks this at game+0x37437d0. Same prologue.
const COLLECT_DECALS: usize = 0x3743_7d0;
const COLLECT_DECALS_PROLOGUE: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53,
];

/// The decoration applier's RVA (game+0x3745230). Mandy hooks this to know WHICH ped is being
/// decorated; collect_decals itself doesn't receive the ped. We use it to tag decals as
/// Vicki's (when the ped is the local player) so diagnose/filter only touch her.
const APPLY_DECOR: usize = 0x3745_230;
// 1.0.2.1 in the field (log 2026-12-15) starts this routine with an extra
// `push rbp` before the six pushes, so the seven-push prologue is checked as is.
const APPLY_DECOR_PROLOGUE: &[u8] = &[
    0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53,
];

/// `{capacity, count, data}` as the game passes it to the composer; `data` points to `count`
/// `u32` keys. Matches Mandy's `LayerValues`.
#[repr(C)]
#[derive(Clone, Copy)]
struct LayerValues {
    capacity: u32,
    count: u32,
    data: *const u32,
}
// The `data` pointers only ever reference read-only statics (Mandy's key tables) or this
// thread's own scratch arrays, which outlive the native call inside the hook.
unsafe impl Sync for LayerValues {}

/// Mandy's nine overlay keys and their opacities (`skin_layers.h` in the adaptation layer). These
/// are the "cs_mandy" variation: nine individual overlays, no base overlay sets — her skin has no
/// tattoos. Route A hands these to the native composer instead of the character's own overlays.
const MANDY_LAYERS: [u32; 9] = [
    0x98e8_cd3b, 0x187e_3975, 0x3f4a_10c6, 0xe563_72e8, 0xb36c_4263,
    0xf2b0_0c3c, 0x08d0_f54b, 0x954d_48de, 0xb726_a702,
];
const MANDY_OPACITY: [u32; 9] = [35, 16, 40, 40, 40, 70, 12, 12, 12];

static BASE: AtomicUsize = AtomicUsize::new(0);
/// Mirrors `settings::skin_mode()`; kept here so the hot hook never takes a settings lock.
static MODE: AtomicU8 = AtomicU8::new(1);
/// The keys to drop in filter mode (from `tattoo_keys` in the ini).
static TATTOO: Mutex<Vec<u32>> = Mutex::new(Vec::new());
/// If non-zero, route A/B only touch skins whose composer `model` equals this hash. The diagnose
/// log prints each model hash; set `skin_model` in the ini to keep a route off other characters.
static ONLY_MODEL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Diagnostics already logged, as a hash of (model, keys). Bounded below.
static SEEN: Mutex<Vec<u64>> = Mutex::new(Vec::new());
const SEEN_LIMIT: usize = 400;
/// Route A/B success lines are important but must not repeat every frame.
static APPLIED_A: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static APPLIED_B: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static APPLIED_DECALS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Mode 4 ("auto"): every decal key seen on Vicki's peds, for discovery. Written to
/// `tattoo_keys` in the ini (see `settings::save_tattoo_keys`) and used as the filter, so a
/// first run needs no hand-collected hashes.
static DISCOVERED: Mutex<Vec<u32>> = Mutex::new(Vec::new());
/// Whether the "auto discovered N keys" line was said for the current set (re-said when the
/// count changes, so a growing set is still visible in the log).
static DISCOVER_COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Said once when the decoration hook never identified Vicki, so auto cannot discover.
static DISCOVER_WARNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn announced(flag: &std::sync::atomic::AtomicBool, line: &str) {
    if !flag.swap(true, Relaxed) {
        crate::log(line);
    }
}

pub fn set_mode(mode: u8) {
    MODE.store(mode.clamp(0, 4), Relaxed);
}

pub fn set_tattoo_keys(keys: Vec<u32>) {
    if let Ok(mut t) = TATTOO.lock() {
        *t = keys;
    }
}

pub fn set_only_model(model: u64) {
    ONLY_MODEL.store(model, Relaxed);
}

/// Whether the bytes at the skin composer's entry are as this game build has them. The dress
/// hooks' own bytes are checked in `wears::code_ready`; the decal and decoration hooks are
/// tried in `install` and only logged when they do not match.
pub fn code_ready(base: usize) -> bool {
    let mut b = vec![0u8; COMPOSE_SKIN_PROLOGUE.len()];
    crate::mem::bytes(base + COMPOSE_SKIN, &mut b) && b == COMPOSE_SKIN_PROLOGUE
}

/// Install all three hooks (compose_skin + collect_decals + apply_decor). Returns patches for the caller's write_live batch.
pub fn install(base: usize, patches: &mut Vec<Patch>) {
    BASE.store(base, Relaxed);
    match hook::hook_entry(
        base + COMPOSE_SKIN,
        COMPOSE_SKIN_PROLOGUE,
        compose_entered,
        "skin composer hook",
    ) {
        Ok(patch) => {
            patches.push(patch);
            crate::log("skin: composer hook placed (off by default; F5 > Skin)");
        }
        Err(why) => crate::log(&format!("skin: composer hook NOT placed: {why}")),
    }
    match hook::hook_entry(
        base + COLLECT_DECALS,
        COLLECT_DECALS_PROLOGUE,
        decals_entered,
        "skin decals hook",
    ) {
        Ok(patch) => {
            patches.push(patch);
            crate::log("skin: decals hook placed (tattoos/makeup/scars; F5 > Skin)");
        }
        Err(why) => crate::log(&format!("skin: decals hook NOT placed: {why}")),
    }
    match hook::hook_entry(
        base + APPLY_DECOR,
        APPLY_DECOR_PROLOGUE,
        apply_decor_entered,
        "skin apply_decor hook",
    ) {
        Ok(patch) => {
            patches.push(patch);
            crate::log("skin: apply_decor hook placed (tracks whose decals; F5 > Skin)");
        }
        Err(why) => crate::log(&format!("skin: apply_decor hook NOT placed: {why}")),
    }
}

/// Whether `ptr` is a readable, committed page for `len` bytes. The composer's pointers come from
/// the game, but a bad pointer must never take the process down inside our callback.
fn readable(ptr: *const u8, len: usize) -> bool {
    if ptr.is_null() {
        return false;
    }
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    let n = unsafe {
        VirtualQuery(
            ptr as *const c_void,
            &mut info,
            std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    };
        n != 0
        && info.State == MEM_COMMIT
        && (info.Protect & PAGE_READABLE) != 0
        && (info.Protect & 0x0100) == 0 // PAGE_GUARD
        && (ptr as usize) >= info.BaseAddress as usize
        && (ptr as usize)
            .checked_add(len)
            .map(|end| end <= info.BaseAddress as usize + info.RegionSize)
            .unwrap_or(false)
}

/// Copy up to `MAX` keys of a layer set; returns an empty slice if the descriptor is unusable.
fn keys<'a>(set: *const LayerValues, out: &'a mut [u32; 256]) -> &'a [u32] {
    if set.is_null() {
        return &[];
    }
    let s = unsafe { &*set };
    let n = (s.count as usize).min(out.len());
    if n == 0 || s.data.is_null() || !readable(s.data as *const u8, n * 4) {
        return &[];
    }
    let src = unsafe { std::slice::from_raw_parts(s.data, n) };
    out[..n].copy_from_slice(src);
    &out[..n]
}

/// FNV-1a over a model hash and one or more key lists, for diagnostic de-duplication.
fn signature(model: u64, lists: &[&[u32]]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in model.to_le_bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
    }
    for list in lists {
        for &k in *list {
            for b in k.to_le_bytes() {
                h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
            }
        }
        h = (h ^ 0xff).wrapping_mul(0x100_0000_01b3);
    }
    h
}

// Per-thread scratch for route B: the filtered key/value arrays and the four rewritten
// descriptors must stay alive until the native composer returns, which is inside this call.
thread_local! {
    static ROUTE_B: std::cell::RefCell<RouteB> = std::cell::RefCell::new(RouteB::new());
}

struct RouteB {
    sets_l: [u32; 256],
    sets_v: [u32; 256],
    native_l: [u32; 256],
    native_v: [u32; 256],
    set_desc: LayerValues,
    str_desc: LayerValues,
    nat_desc: LayerValues,
    opa_desc: LayerValues,
}

impl RouteB {
    fn new() -> Self {
        let empty = LayerValues { capacity: 0, count: 0, data: std::ptr::null() };
        Self {
            sets_l: [0; 256],
            sets_v: [0; 256],
            native_l: [0; 256],
            native_v: [0; 256],
            set_desc: empty,
            str_desc: empty,
            nat_desc: empty,
            opa_desc: empty,
        }
    }
}

/// Rebuild one (layers, values) pair without the banned keys. Values are kept aligned with their
/// layer, so opacities/strengths still match the layer they belong to.
fn keep(set: *const LayerValues, values: *const LayerValues, banned: &[u32], layers: &mut [u32; 256], vals: &mut [u32; 256]) -> (usize, usize) {
    let mut src_l = [0u32; 256];
    let ls = keys(set, &mut src_l);
    let mut src_v = [0u32; 256];
    let vs = keys(values, &mut src_v);
    let mut n = 0usize;
    for (i, &key) in ls.iter().enumerate() {
        if banned.contains(&key) {
            continue;
        }
        layers[n] = key;
        vals[n] = if i < vs.len() { vs[i] } else { 0 };
        n += 1;
    }
    (ls.len(), n)
}

/// The `before` callback: sees the composer's arguments in the saved registers. The four
/// descriptors are RCX/RDX/R8/R9; banks/model/result are the 5th/6th/7th stack arguments, at
/// +0x28/+0x30/+0x38 from the return address saved in `Regs::ret`.
unsafe extern "C" fn compose_entered(regs: *mut Regs) {
    let r = &mut *regs;
    let mode = MODE.load(Relaxed);
    let stack = &r.ret as *const u64;
    let model = *stack.add(6);
    // The decal collector gets no model, so remember the last composer's: decorations are
    // applied right after a skin is composed, so this lets a decal line be read next to the
    // character it belongs to when the decoration hook cannot say whose ped it is. Recorded
    // even with the mode off: the compose hook is placed either way and it costs one store.
    LAST_COMPOSE.store(model, Relaxed);
    if mode == 0 {
        return;
    }

    let sets = r.rcx as *const LayerValues;
    let strengths = r.rdx as *const LayerValues;
    let native = r.r8 as *const LayerValues;
    let opacity = r.r9 as *const LayerValues;
    // Diagnose records every model (that is how the target hash is found). Routes only touch the
    // target when one is set, so they cannot repaint other characters.
    let only = ONLY_MODEL.load(Relaxed);
    if mode != 1 && only != 0 && model != only {
        return;
    }

    if mode == 2 {
        // Route A: Mandy's nine tattoo-free overlays, game's own bank list and result buffer.
        // Only touch the four descriptors; banks/model/result are left exactly as the game made
        // them, so the native composer still writes into the caller's buffer.
        static MANDY_SET: LayerValues = LayerValues {
            capacity: 9,
            count: 9,
            data: MANDY_LAYERS.as_ptr(),
        };
        static MANDY_LEVEL: LayerValues = LayerValues {
            capacity: 9,
            count: 9,
            data: MANDY_OPACITY.as_ptr(),
        };
        r.rcx = 0; // sets: none
        r.rdx = 0; // strengths: none
        r.r8 = &MANDY_SET as *const LayerValues as u64; // native layers
        r.r9 = &MANDY_LEVEL as *const LayerValues as u64; // their opacities
        announced(&APPLIED_A, &format!("skin: route A applied (model {model:#x})"));
        return;
    }

    if mode == 3 || mode == 4 {
        let banned = TATTOO.lock().map(|t| t.clone()).unwrap_or_default();
        if banned.is_empty() {
            return;
        }
        ROUTE_B.with(|cell| {
            let mut borrow = cell.borrow_mut();
            let b = &mut *borrow;
            let (sl, sn) = keep(sets, strengths, &banned, &mut b.sets_l, &mut b.sets_v);
            let (nl, nn) = keep(native, opacity, &banned, &mut b.native_l, &mut b.native_v);
            if sn == sl && nn == nl {
                return; // nothing was removed
            }
            b.set_desc = LayerValues { capacity: 256, count: sn as u32, data: b.sets_l.as_ptr() };
            b.str_desc = LayerValues { capacity: 256, count: sn as u32, data: b.sets_v.as_ptr() };
            b.nat_desc = LayerValues { capacity: 256, count: nn as u32, data: b.native_l.as_ptr() };
            b.opa_desc = LayerValues { capacity: 256, count: nn as u32, data: b.native_v.as_ptr() };
            r.rcx = &b.set_desc as *const LayerValues as u64;
            r.rdx = &b.str_desc as *const LayerValues as u64;
            r.r8 = &b.nat_desc as *const LayerValues as u64;
            r.r9 = &b.opa_desc as *const LayerValues as u64;
            announced(
                &APPLIED_B,
                &format!("skin: route B dropped {} layer(s) (model {model:#x})", (sl - sn) + (nl - nn)),
            );
        });
        return;
    }

    // mode == 1: diagnose. Record each distinct set once; both the "sets" overlays and the
    // "native" layers matter, because a tattoo can live in either. Mode 4 (auto) skips this:
    // its discovery is decal-based, and the compose log would only add noise.
    if mode != 1 {
        return;
    }
    let mut a = [0u32; 256];
    let mut b = [0u32; 256];
    let sa = keys(sets, &mut a);
    let sb = keys(native, &mut b);
    if sa.is_empty() && sb.is_empty() {
        return;
    }
    let sig = signature(model, &[sa, sb]);
    let fresh = SEEN.lock().map(|mut seen| {
        if seen.contains(&sig) {
            false
        } else {
            if seen.len() < SEEN_LIMIT {
                seen.push(sig);
            }
            true
        }
    }).unwrap_or(false);
    if !fresh {
        return;
    }
    let hex = |xs: &[u32]| -> String {
        xs.iter().take(24).map(|k| format!("{k:08x}")).collect::<Vec<_>>().join(",")
    };
    let base = BASE.load(Relaxed);
    crate::log(&format!(
        "skin: layers base={base:#x} model={model:#x} sets[{}]={} native[{}]={}",
        sa.len(), hex(sa), sb.len(), hex(sb)
    ));
}

/// Decals tag structure: `{count: u32, keys: *const u32}` (count at +4, keys at +8, per Mandy's
/// FIELD macros). The game requests a set of decal keys; the native collector fills the result.
#[repr(C)]
struct DecalTags {
    _pad: u32,
    count: u32,
    keys: *const u32,
}
unsafe impl Sync for DecalTags {}

// Per-thread scratch for decals filter mode: filtered keys + rewritten tags descriptor.
thread_local! {
    static DECALS_B: std::cell::RefCell<DecalsB> = std::cell::RefCell::new(DecalsB::new());
}

// True while the decoration applier is working on the local player's ped (Vicki). Set by
// apply_decor_entered, read by decals_entered so diagnose/filter only touch Vicki's decals.
thread_local! {
    static DECORATING_VICKI: std::cell::Cell<bool> = std::cell::Cell::new(false);
}

/// How many times the decoration hook has run at all. Zero means it was never placed (or never
/// called), and then the "whose decals are these" question cannot be answered — see
/// `decals_entered`, which falls back to touching every ped rather than silently doing nothing.
static DECOR_SEEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The model hash of the last skin the composer built. Decoration calls carry no model, so the
/// diagnose log prints this next to their keys to say which character they came after.
static LAST_COMPOSE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

struct DecalsB {
    keys_l: [u32; 256],
    tags_desc: DecalTags,
}

impl DecalsB {
    fn new() -> Self {
        Self {
            keys_l: [0; 256],
            tags_desc: DecalTags { _pad: 0, count: 0, keys: std::ptr::null() },
        }
    }
}

/// The decals collector's `before` callback: RCX=tags, RDX=weights, R8=result, R9=bank.
/// Diagnose logs the requested decal keys; filter drops tattoo keys from the request so the
/// native collector never gathers them.
unsafe extern "C" fn decals_entered(regs: *mut Regs) {
    let r = &mut *regs;
    let mode = MODE.load(Relaxed);
    if mode == 0 {
        return;
    }

    let tags = r.rcx as *const DecalTags;
    if tags.is_null() {
        return;
    }
    let t = unsafe { &*tags };
    let n = t.count as usize;
    if n == 0 || t.keys.is_null() || !readable(t.keys as *const u8, n * 4) {
        return;
    }
    let src = unsafe { std::slice::from_raw_parts(t.keys, n) };
    let watching = DECOR_SEEN.load(Relaxed) > 0;
    let is_vicki = DECORATING_VICKI.with(|c| c.get());

    if mode == 1 {
        // Diagnose: log each distinct set of decal keys once, tagged as Vicki's or not.
        let sig = {
            let mut h: u64 = 0xcbf2_9ce4_8422_2325;
            for &k in src {
                for b in k.to_le_bytes() {
                    h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
                }
            }
            if is_vicki { h ^ 0xdead_beef_1234_5678 } else { h }
        };
        let fresh = SEEN.lock().map(|mut seen| {
            if seen.contains(&sig) {
                false
            } else {
                if seen.len() < SEEN_LIMIT {
                    seen.push(sig);
                }
                true
            }
        }).unwrap_or(false);
        if !fresh {
            return;
        }
        let hex = |xs: &[u32]| -> String {
            xs.iter().take(24).map(|k| format!("{k:08x}")).collect::<Vec<_>>().join(",")
        };
        // "unwatched": the decoration hook never ran, so nothing can say whose these are.
        let who = if !watching {
            "unwatched"
        } else if is_vicki {
            "Vicki"
        } else {
            "other"
        };
        crate::log(&format!(
            "skin: decals [{who}] after model={:#x} tags[{}]={}",
            LAST_COMPOSE.load(Relaxed),
            src.len(),
            hex(src)
        ));
        return;
    }

    if mode == 4 {
        // Auto: discover Vicki's decal keys and filter with them. Only keys from calls the
        // decoration hook tagged as Vicki's are collected — an NPC's decals must not end up in
        // the filter. If the hook never ran (or never matched her ped), fall back to plain
        // filter behaviour with whatever the ini holds, and say so once.
        if watching && is_vicki {
            let grew = DISCOVERED.lock().map(|mut d| {
                let before = d.len();
                for &key in src {
                    if !d.contains(&key) {
                        d.push(key);
                    }
                }
                d.len() != before
            }).unwrap_or(false);
            if grew {
                let d = DISCOVERED.lock().map(|d| d.clone()).unwrap_or_default();
                if !d.is_empty() {
                    crate::settings::save_tattoo_keys(&d);
                    set_tattoo_keys(d.clone());
                    let count = d.len();
                    if DISCOVER_COUNT.swap(count, Relaxed) != count {
                        crate::log(&format!(
                            "skin: auto discovered {count} decal key(s) on Vicki, written to tattoo_keys in the ini; skin=filter drops them now"
                        ));
                    }
                }
            }
        } else if !watching && !DISCOVER_WARNED.swap(true, Relaxed) {
            crate::log("skin: auto: the decoration hook never identified Vicki, so no keys were discovered; filter falls back to the ini's tattoo_keys");
        }
    }

    if mode == 3 || mode == 4 {
        // Filter: only drop tattoo keys from Vicki's decals (not NPCs'). If the decoration hook
        // has never run we cannot tell whose decals these are; the keys are specific enough that
        // an NPC almost never shares one, so the route still works on every ped rather than
        // silently doing nothing (reported 2026-12-15: "all tattoo routes do nothing").
        if watching && !is_vicki && mode == 3 {
            return;
        }
        let banned = TATTOO.lock().map(|t| t.clone()).unwrap_or_default();
        if banned.is_empty() {
            return;
        }
        let mut kept = 0usize;
        for &key in src {
            if !banned.contains(&key) {
                kept += 1;
            }
        }
        if kept == src.len() {
            return; // nothing to remove
        }
        DECALS_B.with(|cell| {
            let mut borrow = cell.borrow_mut();
            let b = &mut *borrow;
            let mut n = 0usize;
            for &key in src {
                if banned.contains(&key) {
                    continue;
                }
                b.keys_l[n] = key;
                n += 1;
            }
            b.tags_desc = DecalTags {
                _pad: 0,
                count: n as u32,
                keys: b.keys_l.as_ptr(),
            };
            r.rcx = &b.tags_desc as *const DecalTags as u64;
            announced(
                &APPLIED_DECALS,
                &format!("skin: decals filter dropped {} tattoo key(s)", src.len() - n),
            );
        });
    }
}

/// The decoration applier's `before` callback: RCX=ped, RDX=view, R8=flags. Sets a thread-local
/// flag when the ped is the local player (Vicki) so decals_entered knows whose decals these are.
unsafe extern "C" fn apply_decor_entered(regs: *mut Regs) {
    let r = &mut *regs;
    let ped = r.rcx as usize;
    let local = crate::mem::u64(BASE.load(Relaxed) + 0x0AB5_6E38).unwrap_or(0) as usize;
    // The first calls tell whether the first argument really is the ped and whether the
    // local-player pointer we hold is the same object. Seen 2026-12-15: every decal logged
    // [other], so this comparison never matched — either the hook is not placed or `rcx` is
    // not the ped on this build.
    let n = DECOR_SEEN.fetch_add(1, Relaxed);
    if n < 8 {
        crate::log(&format!(
            "skin: apply_decor call {n}: ped={ped:#x} local={local:#x} same={}",
            ped >= 0x1_0000 && ped == local
        ));
    }
    if ped < 0x1_0000 {
        DECORATING_VICKI.with(|c| c.set(false));
        return;
    }
    DECORATING_VICKI.with(|c| c.set(ped == local && local >= 0x1_0000));
}
