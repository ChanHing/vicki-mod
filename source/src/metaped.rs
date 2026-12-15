//! Read-only MetaPed diagnostic: what the played ped's look is made of, piece by piece.
//!
//! Same mechanism as Kerosene's `metaped.cpp` (ACDevkit/Kerosene, GPL-3.0-or-later): a ped's
//! look is a list of MetaPed components (one per category: hat, t-shirt, tattoo, makeup...),
//! each holding an item hash. `skin = diagnose` logs the list once per change, so we can see
//! Vicki's tattoo items without touching anything.
//!
//! No hook and no write: it only reads memory with `ReadProcessMemory` and calls the game's
//! MetaPed accessor after checking its first bytes. It is independent of our other hooks and
//! of Kerosene's dress hook — compatible with Kerosene running alongside.
//!
//! Layout (game build 1.0.2.1):
//!   ped + 0x9C -> u32 ECS handle
//!   0x00FE83B0(ecs) -> MetaPed object
//!   +0x160 count, +0x168 blocks: block at +0x168 + (i / 3) * 8, entry (i % 3) * 0x28,
//!   entry + 0 the component's definition, definition + 0x50 item hash, + 0x54 category hash.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use crate::mem;

const META_FN: usize = 0x00FE_83B0;
const ECS_OFF: usize = 0x9C;
const COUNT_OFF: usize = 0x160;
const BLOCKS_OFF: usize = 0x168;
const ENTRY_SIZE: usize = 0x28;
const ITEM_OFF: usize = 0x50;
const CAT_OFF: usize = 0x54;
const MAX_COMPONENTS: u32 = 512;

// First bytes of 0x00FE83B0 in 1.0.2.1 (same check as Kerosene's kMetaSig).
const SIG_META: [u8; 12] = [0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x06, 0x00];

const LOCAL_PED: usize = 0x0AB5_6E38;

type MetaFn = unsafe extern "system" fn(u32) -> u64;

static GAME: AtomicUsize = AtomicUsize::new(0);
static READY: AtomicU64 = AtomicU64::new(0);

fn at(rva: usize) -> usize {
    GAME.load(Relaxed) + rva
}

fn meta_object(ecs: u32) -> usize {
    if ecs == 0 {
        return 0;
    }
    let f: MetaFn = unsafe { std::mem::transmute(at(META_FN)) };
    let m = unsafe { f(ecs) } as usize;
    if m < 0x1_0000 { 0 } else { m }
}

/// The ped's components as (category hash, item hash), read without writing anything.
fn components(ped: usize) -> Option<Vec<(u32, u32)>> {
    let ecs = mem::u32(ped + ECS_OFF)?;
    let meta = meta_object(ecs);
    if meta == 0 {
        return None;
    }
    let count = mem::u32(meta + COUNT_OFF)?;
    if count > MAX_COMPONENTS {
        return None;
    }
    let mut out = Vec::with_capacity(count as usize);
    for i in 0..count {
        let block_at = meta + BLOCKS_OFF + (i as usize / 3) * 8;
        let block = mem::u64(block_at)? as usize;
        if block < 0x1_0000 {
            return None;
        }
        let entry = block + (i as usize % 3) * ENTRY_SIZE;
        let def = mem::u64(entry)? as usize;
        if def < 0x1_0000 {
            return None;
        }
        let item = mem::u32(def + ITEM_OFF)?;
        let cat = mem::u32(def + CAT_OFF)?;
        out.push((cat, item));
    }
    Some(out)
}

/// Bound once after the game image is found. Verifies the accessor's first bytes.
pub fn init(game: usize) {
    GAME.store(game, Relaxed);
    if game == 0 {
        return;
    }
    let mut sig = [0u8; SIG_META.len()];
    if !mem::bytes(at(META_FN), &mut sig) || sig != SIG_META {
        crate::log("metaped: accessor is not 1.0.2.1's (another mod patched it?): diagnose stays off");
        return;
    }
    READY.store(1, Relaxed);
}

/// Called from the main loop. In `skin = diagnose`, logs the local ped's MetaPed components
/// whenever the ped or its component list changes. Read-only.
pub fn tick() {
    if READY.load(Relaxed) == 0 {
        return;
    }
    if crate::settings::skin_mode() != 1 {
        return;
    }
    let ped = mem::u64(at(LOCAL_PED)).unwrap_or(0) as usize;
    if ped < 0x1_0000 {
        return;
    }
    let Some(comps) = components(ped) else { return };
    let line: String = comps
        .iter()
        .map(|(c, i)| format!("{c:08x}:{i:08x}"))
        .collect::<Vec<_>>()
        .join(" ");
    let text = format!("metaped: ped=0x{ped:x} comps={} {}", comps.len(), line);
    if let Ok(mut last) = last().lock() {
        if *last == text {
            return;
        }
        *last = text.clone();
    }
    crate::log(&text);
}

fn last() -> &'static Mutex<String> {
    static L: OnceLock<Mutex<String>> = OnceLock::new();
    L.get_or_init(|| Mutex::new(String::new()))
}
