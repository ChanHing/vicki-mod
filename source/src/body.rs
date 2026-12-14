//! Body Shape: make the played character slimmer through the game's OWN body-control store.
//!
//! Ported from Kerosene's `src/bodyshape.cpp` (GPL-3.0-or-later) — the body-control store chain,
//! the setter and the base-relative slider maths. That code is built on the research and data of
//! KLVS and Z-ROX (GPL-3.0-or-later) and Modmee Character Editor (GPL-3.0-or-later, used with
//! permission); control names come from SixNG by holdmysocks. See docs/body-shape-research.md.
//!
//! Scope (user's decision, 2026-12-14): shape only, NO skeleton hook. We write a handful of
//! "fat" controls with the game's own setter, so the game rebuilds the skeleton and fits the
//! clothes itself. Height is untouched, so this cannot reproduce the cutscene misalignment of
//! the 0.9.1 global-scale experiment. Face shape, bounce, clothes fit, size and standing-straight
//! are deliberately out of scope.
//!
//! Everything is off while the slider is 0: no read of the store and no write at all. A wrong
//! game build or an address another mod changed stops the module before any write.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use crate::mem;

// RVAs (from the image base) for game build 1.0.2.1 only.
const ENTITY_FROM_ID: usize = 0x04D9_FA40;
const SET_PARAM: usize = 0x04F9_5310;
const TYPE3: usize = 0x0ABC_3B18;
const TYPE1: usize = 0x099A_9FE8;
const TYPE2: usize = 0x0A95_DF30;
const LOCAL_PED: usize = 0x0AB5_6E38;
const BODY_DOF: u32 = 0x2DEE_FADD;

// First instructions of the two routines, verified against 1.0.2.1 before any call is made.
const SIG_ENTITY: [u8; 16] = [
    0x48, 0x83, 0xEC, 0x28, 0xE8, 0x17, 0x00, 0x00, 0x00, 0x48, 0x85, 0xC0, 0x74, 0x09, 0x48, 0x8B,
];
const SIG_SET: [u8; 16] = [
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x58,
];

const CTL_MIN: f32 = -0.5;
const CTL_MAX: f32 = 1.5;

/// One slider target: the game control ids for "more" fat and "less" fat.
struct SlimControl {
    more: u32,
    less: u32,
}
const SLIM_CONTROLS: &[SlimControl] = &[
    SlimControl { more: 0xEFC8_58C0, less: 0x74A5_940E }, // belly fat
    SlimControl { more: 0x0978_BF99, less: 0x596B_89F1 }, // hip fat
    SlimControl { more: 0xFBC1_8785, less: 0x4716_4EB7 }, // chest fat
    SlimControl { more: 0xB0C8_1E7F, less: 0x9FFE_C641 }, // love handles
    SlimControl { more: 0x4C92_B04A, less: 0xB392_5C52 }, // calf fat
    SlimControl { more: 0x6D82_64CA, less: 0xFB03_9566 }, // shoulder fat
    SlimControl { more: 0xC8A4_1369, less: 0x5A70_29E5 }, // upper arm fat
    SlimControl { more: 0x7E5F_130B, less: 0x49C5_AC98 }, // forearm fat
];

/// The thigh + butt pair, driven by its own slider (F5 > Thigh), separate from the general slim.
const THIGH: SlimControl = SlimControl { more: 0x525A_6395, less: 0x7636_CA63 }; // thigh fat
const BUTT: SlimControl = SlimControl { more: 0xB65F_7951, less: 0x1D70_BFC2 }; // butt fat

type EntityFromId = unsafe extern "C" fn(u32) -> usize;
type SetParam = unsafe extern "C" fn(usize, u32, f32);

static GAME: AtomicUsize = AtomicUsize::new(0);
static READY: AtomicBool = AtomicBool::new(false);
static STOPPED: AtomicBool = AtomicBool::new(false);
/// The master slim slider, percent 0..20. Atomic so the menu sets it without a lock.
/// Starts at the same value as `settings`' (13%) so the first frame before the ini is read
/// already matches the F5 menu.
static SLIM: AtomicI32 = AtomicI32::new(13);

/// All mutable state about the ped we last wrote, behind one lock.
#[derive(Default)]
struct State {
    ped: usize,
    /// This character's own control values, read before anything of ours was written.
    base: HashMap<u32, f32>,
    /// The controls we wrote and the values we wrote, so they can be restored.
    written: HashMap<u32, f32>,
}
fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| {
        Mutex::new(State { ped: 0, base: HashMap::new(), written: HashMap::new() })
    })
}

fn at(rva: usize) -> usize {
    GAME.load(Relaxed) + rva
}

fn entity_from_id(ecs: u32) -> usize {
    let f: EntityFromId = unsafe { std::mem::transmute(at(ENTITY_FROM_ID)) };
    unsafe { f(ecs) }
}

fn set_param(store: usize, id: u32, value: f32) {
    let f: SetParam = unsafe { std::mem::transmute(at(SET_PARAM)) };
    unsafe { f(store, id, value) }
}

/// Bound once from the worker after the game image and settings are ready. Verifies the two
/// routines before allowing any call; logs why if it cannot.
pub fn init(game: usize) {
    GAME.store(game, Relaxed);
    if game == 0 {
        crate::log("body shape: no game image, stays off");
        return;
    }
    let mut sig = [0u8; 16];
    if !mem::bytes(at(ENTITY_FROM_ID), &mut sig) || sig != SIG_ENTITY {
        crate::log("body shape: entity routine is not 1.0.2.1's (another mod hooked it?): off");
        return;
    }
    if !mem::bytes(at(SET_PARAM), &mut sig) || sig != SIG_SET {
        crate::log("body shape: setter routine is not 1.0.2.1's (another mod hooked it?): off");
        return;
    }
    READY.store(true, Relaxed);
    crate::log(&format!(
        "body shape: bound at {game:#x}, {} fat controls + thigh/butt, slim {}%, thigh {}%",
        SLIM_CONTROLS.len(),
        slim(),
        thigh()
    ));
}

pub fn slim() -> i32 {
    SLIM.load(Relaxed)
}

pub fn set_slim(percent: i32) {
    SLIM.store(percent.clamp(0, 20), Relaxed);
}

/// The thigh-only slider, percent 0..20, driven by F5 > Thigh. Independent of the general slim.
/// Starts at `settings`' default (17%) for the same reason as [`SLIM`].
static THIGH_SLIM: AtomicI32 = AtomicI32::new(17);

pub fn thigh() -> i32 {
    THIGH_SLIM.load(Relaxed)
}

pub fn set_thigh(percent: i32) {
    THIGH_SLIM.store(percent.clamp(0, 20), Relaxed);
}

/// A component of an object by its type: six candidate slots at +0x18 + type*6 (0x1E = none),
/// the component pointer at +0xA0 + slot*8. Mirrors Kerosene's `component`.
fn component(obj: usize, ty: u8) -> usize {
    for k in 0..6 {
        let s = match mem::u8(obj + 0x18 + ty as usize * 6 + k) {
            Some(v) => v,
            None => return 0,
        };
        if s != 0x1E {
            return mem::u64(obj + 0xA0 + s as usize * 8).unwrap_or(0) as usize;
        }
    }
    0
}

/// The ped's body-control store. Mirrors Kerosene's `storeOf`.
fn store_of(ped: usize) -> usize {
    let ecs = match mem::u32(ped + 0x9C) {
        Some(v) if v != 0 => v,
        _ => return 0,
    };
    let (t3, t1, t2) = match (mem::u8(at(TYPE3)), mem::u8(at(TYPE1)), mem::u8(at(TYPE2))) {
        (Some(a), Some(b), Some(c)) => (a, b, c),
        _ => return 0,
    };
    let entity = entity_from_id(ecs);
    if entity < 0x1_0000 {
        return 0;
    }
    let x = component(entity, t3);
    if x < 0x1_0000 {
        return 0;
    }
    let obj = match mem::u64(x + 8) {
        Some(v) if v >= 0x1_0000 => v as usize,
        _ => return 0,
    };
    let a = component(obj, t1);
    if a < 0x1_0000 {
        return 0;
    }
    let c = match mem::u64(a + 0x18) {
        Some(v) if v >= 0x1_0000 => v as usize,
        _ => return 0,
    };
    let i = match mem::u8(c + 0xC0 + t2 as usize) {
        Some(0xFF) | None => return 0,
        Some(v) => v,
    };
    mem::u64(c + 0x10 + i as usize * 8).unwrap_or(0) as usize
}

/// Body-control values currently in the store, for the ids we care about. Mirrors `dofsOf`.
fn controls(store: usize, ids: &[u32]) -> Vec<(u32, f32)> {
    let mut out = Vec::new();
    let list = match mem::u64(store + 0x20) {
        Some(v) if v >= 0x1_0000 => v as usize,
        _ => return out,
    };
    let n = match mem::u32(store + 0x50) {
        Some(v) if v > 0 && v <= 50_000 => v,
        _ => return out,
    };
    let frame = mem::u64(store + 0x68).unwrap_or(0) as usize;
    for k in 0..n {
        let off = k as usize * 12;
        let id = match mem::u32(list + off) {
            Some(v) => v,
            None => break,
        };
        if mem::u32(list + off + 4) != Some(BODY_DOF) || !ids.contains(&id) {
            continue;
        }
        let slot = match mem::u16(list + off + 0xA) {
            Some(v) => v,
            None => break,
        };
        if frame >= 0x1_0000 {
            if let Some(bits) = mem::u32(frame + slot as usize * 4) {
                out.push((id, f32::from_bits(bits)));
            }
        }
    }
    out
}

/// Put every control we wrote back to the character's own value.
fn restore(store: usize, st: &mut State) {
    for (id, _) in &st.written {
        if let Some(v) = st.base.get(id) {
            set_param(store, *id, *v);
        }
    }
    st.written.clear();
}

/// Called from the worker once a second. Reads the played ped, keeps the character's own values
/// as the base, writes the slimmer values, and restores them when the slider is 0 or the ped
/// changes. Does nothing when the slider is 0 and nothing was written.
pub fn tick() {
    if !READY.load(Relaxed) || STOPPED.load(Relaxed) {
        return;
    }
    let percent = slim();
    let thigh_pct = thigh();
    let ped = mem::u64(at(LOCAL_PED)).unwrap_or(0) as usize;

    // With both sliders off and nothing to undo, don't even touch the game.
    if percent == 0 && thigh_pct == 0 {
        let has_written = state().lock().map_or(false, |s| !s.written.is_empty());
        if !has_written {
            return;
        }
    }
    if ped < 0x1_0000 {
        return;
    }
    let store = store_of(ped);
    if store < 0x1_0000 {
        return;
    }

    let ids: Vec<u32> = SLIM_CONTROLS.iter().flat_map(|c| [c.more, c.less]).collect();
    let ids_thigh = [THIGH.more, THIGH.less, BUTT.more, BUTT.less];
    let mut all_ids = ids.clone();
    all_ids.extend_from_slice(&ids_thigh);
    let now = controls(store, &all_ids);
    let Ok(mut st) = state().lock() else { return };

    // A different ped (load, character switch, cutscene): restore the old one before touching this one.
    if st.ped != ped {
        if st.ped >= 0x1_0000 {
            let old_store = store_of(st.ped);
            if old_store >= 0x1_0000 {
                restore(old_store, &mut st);
            }
        }
        st.base.clear();
        st.ped = ped;
        crate::log(&format!(
            "body shape: ped changed to 0x{:x} (slim {}%, thigh {}%)",
            ped, percent, thigh_pct
        ));
    }

    if percent == 0 && thigh_pct == 0 {
        restore(store, &mut st);
        return;
    }

    // Read the character's own values once, before anything of ours is written.
    if st.base.is_empty() {
        for (id, v) in &now {
            st.base.entry(*id).or_insert(v.clamp(CTL_MIN, CTL_MAX));
        }
        crate::log(&format!("body shape: read {} own control values as the base", st.base.len()));
    }

    let s = percent as f32 / 100.0;
    for c in SLIM_CONTROLS {
        let more_has = now.iter().any(|(id, _)| *id == c.more);
        if !more_has {
            continue;
        }
        let pair = now.iter().any(|(id, _)| *id == c.less);
        let bmore = st.base.get(&c.more).copied().unwrap_or(0.0);
        // Slimmer: DECREASE the "more fat" control (less belly/hip/butt/chest fat).
        let want_more = (bmore - s).clamp(CTL_MIN, CTL_MAX);
        if st.written.get(&c.more).map_or(true, |v| (*v - want_more).abs() > 1e-4) {
            set_param(store, c.more, want_more);
            st.written.insert(c.more, want_more);
        }
        if pair {
            let bless = st.base.get(&c.less).copied().unwrap_or(0.0);
            // Slimmer: INCREASE the "less fat" control (game reads it as "less fat in this area").
            let want_less = (bless + s).clamp(CTL_MIN, CTL_MAX);
            if st.written.get(&c.less).map_or(true, |v| (*v - want_less).abs() > 1e-4) {
                set_param(store, c.less, want_less);
                st.written.insert(c.less, want_less);
            }
        }
    }

    // Thigh + butt: their own slider, applied on top of (independently from) the general slim.
    let ts = thigh_pct as f32 / 100.0;
    for c in [THIGH, BUTT] {
        let more_has = now.iter().any(|(id, _)| *id == c.more);
        if !more_has {
            continue;
        }
        let pair = now.iter().any(|(id, _)| *id == c.less);
        let bmore = st.base.get(&c.more).copied().unwrap_or(0.0);
        let want_more = (bmore - ts).clamp(CTL_MIN, CTL_MAX);
        if st.written.get(&c.more).map_or(true, |v| (*v - want_more).abs() > 1e-4) {
            set_param(store, c.more, want_more);
            st.written.insert(c.more, want_more);
        }
        if pair {
            let bless = st.base.get(&c.less).copied().unwrap_or(0.0);
            let want_less = (bless + ts).clamp(CTL_MIN, CTL_MAX);
            if st.written.get(&c.less).map_or(true, |v| (*v - want_less).abs() > 1e-4) {
                set_param(store, c.less, want_less);
                st.written.insert(c.less, want_less);
            }
        }
    }
}

/// Best effort: put the character's own body back when the mod unloads.
#[allow(dead_code)] // Kept for an unload path that is not wired up yet.
pub fn off() {
    if !READY.load(Relaxed) {
        return;
    }
    let Ok(mut st) = state().lock() else { return };
    if st.ped >= 0x1_0000 {
        let store = store_of(st.ped);
        if store >= 0x1_0000 {
            restore(store, &mut st);
        }
    }
    STOPPED.store(true, Relaxed);
}
