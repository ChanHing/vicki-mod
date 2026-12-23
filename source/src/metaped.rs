//! The live ped's MetaPed components, through the game's own routines (build 1.0.2.1, as
//! Kerosene's `metaped.cpp` maps them):
//!
//! - every ped holds its ECS handle at `+0x9c`; `game+0x00fe83b0(u32 ecs) -> MetaPed*`;
//! - the MetaPed object holds its component count at `+0x160` and blocks of three entries at
//!   `+0x168 + (i / 3) * 8`; entry `i` is `block + (i % 3) * 0x28`; `entry + 0` is the component's
//!   definition, `definition + 0x50` its item hash, `definition + 0x54` its category hash;
//!   `entry + 8` is the record whose first words hold the piece's 12-byte MetaPed key when valid
//!   (item at key+0, the 0xFF terminator at key+11);
//! - `game+0x01a67930 (u8 key[16] out, u32 item, u32 gender, u32 pack)` builds a piece key
//!   (gender from the ped's model record `+0x264`; key[10] = 0x0F for every LOD);
//! - `game+0x019e4dd0 (key) -> bool` whether the piece is resident; `game+0x007a0e80` asks the
//!   game to load it;
//! - `game+0x019e4e60 DirectEquipItem(ped, key, mode 1, stamp 0, done, failed)` puts one loaded
//!   piece on a ped; `game+0x019e50c0 (ecs, item, 0)` takes one off (`RemoveMetaPedItem`).

use std::ffi::c_void;

use crate::mem;

const META_FROM_ECS: usize = 0x00fe_83b0;
const REMOVE_ITEM: usize = 0x019e_50c0;
const BUILD_KEY: usize = 0x01a6_7930;
const RESIDENT: usize = 0x019e_4dd0;
const REQUEST: usize = 0x007a_0e80;
const DIRECT_EQUIP: usize = 0x019e_4e60;

const ECS_OFF: usize = 0x9c;
const COUNT_OFF: usize = 0x160;
const BLOCKS_OFF: usize = 0x168;
const ENTRY_SIZE: usize = 0x28;
/// One block of three consecutive entries, read in one go.
const BLOCK_BYTES: usize = 3 * ENTRY_SIZE;
const DEF_ITEM_OFF: usize = 0x50;
const DEF_CAT_OFF: usize = 0x54;
const RECORD_OFF: usize = 0x08;
const RECORD_SCAN: usize = 0x20;
const RECORD_KEY_LEN: usize = 12;

const MODEL_INFO_OFF: usize = 0x20;
const GENDER_OFF: usize = 0x264;
const GENDER_OTHER: u32 = 0xf6a7_0676;

const MAX_COMPONENTS: usize = 512;

/// A live MetaPed component of a ped: its category (`definition + 0x54`), its item
/// (`definition + 0x50`), and its 12-byte MetaPed key when the component's record holds one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Comp {
    pub cat: u32,
    pub item: u32,
    pub key: Option<[u8; 12]>,
}

/// The ped's MetaPed object (`MetaPed*`), or 0.
pub fn meta_of(ped: u64) -> Option<u64> {
    if ped < 0x1_0000 {
        return None;
    }
    let ecs = mem::u32(ped as usize + ECS_OFF)?;
    if ecs == 0 {
        return None;
    }
    // SAFETY: the game's MetaPed-from-ECS routine, on the game's own thread, with the ped's
    // own handle read from the ped.
    let meta = unsafe { std::mem::transmute::<usize, unsafe extern "system" fn(u32) -> u64>(crate::wears::at(META_FROM_ECS))(ecs) };
    (meta >= 0x1_0000).then_some(meta)
}

/// Every component of the ped's live MetaPed look, in the game's order. `None` when the ped or
/// its MetaPed object cannot be read (no such ped, not streamed in, or no look).
///
/// 0.10.30: read in blocks of three entries — the block pointers in one read, each block's
/// 0x78 bytes in one read, and a definition's item + category (contiguous at +0x50/+0x54) in
/// one read — instead of a separate `ReadProcessMemory` per pointer and per field.
pub fn live(ped: u64) -> Option<Vec<Comp>> {
    let meta = meta_of(ped)? as usize;
    let count = mem::u32(meta + COUNT_OFF)? as usize;
    if count > MAX_COMPONENTS {
        return None;
    }
    if count == 0 {
        return Some(Vec::new());
    }
    let mut out = Vec::with_capacity(count);
    let blocks = (count + 2) / 3;
    let mut ptrs = vec![0u8; blocks * 8];
    if !mem::bytes(meta + BLOCKS_OFF, &mut ptrs) {
        return None;
    }
    for b in 0..blocks {
        let block = u64::from_le_bytes(ptrs[b * 8..b * 8 + 8].try_into().ok()?) as usize;
        if block < 0x1_0000 {
            return None;
        }
        let mut raw = [0u8; BLOCK_BYTES];
        if !mem::bytes(block, &mut raw) {
            return None;
        }
        for j in 0..3 {
            if b * 3 + j >= count {
                break;
            }
            let e = j * ENTRY_SIZE;
            let def = u64::from_le_bytes(raw[e..e + 8].try_into().ok()?) as usize;
            let rec = u64::from_le_bytes(raw[e + RECORD_OFF..e + RECORD_OFF + 8].try_into().ok()?);
            let mut item_cat = [0u8; 8];
            if !mem::bytes(def + DEF_ITEM_OFF, &mut item_cat) {
                return None;
            }
            // 0.10.30: item (+0x50) and category (+0x54) are contiguous, read as one 8-byte word.
            let item = u32::from_le_bytes(item_cat[..4].try_into().ok()?);
            let cat_at = DEF_CAT_OFF - DEF_ITEM_OFF;
            let cat = u32::from_le_bytes(item_cat[cat_at..cat_at + 4].try_into().ok()?);
            let key = key_in_record(rec as usize, item);
            out.push(Comp { cat, item, key });
        }
    }
    Some(out)
}

/// The 12-byte key in a component's record when its first word is the item and its byte 11 is
/// the 0xFF terminator (Kerosene's check: some story pieces keep no valid key).
fn key_in_record(record: usize, item: u32) -> Option<[u8; 12]> {
    if record < 0x1_0000 || item == 0 {
        return None;
    }
    let mut buf = [0u8; RECORD_SCAN + RECORD_KEY_LEN];
    if !mem::bytes(record, &mut buf) {
        return None;
    }
    (0..=RECORD_SCAN).step_by(4).find_map(|off| {
        let k: [u8; 12] = buf[off..off + 12].try_into().ok()?;
        (u32::from_le_bytes([k[0], k[1], k[2], k[3]]) == item && k[11] == 0xff).then_some(k)
    })
}

/// The gender value the game builds this ped's item keys with: the model record's `+0x264`
/// is neither 0 nor `0xf6a70676`.
pub fn gender_of(ped: u64) -> Option<u32> {
    if ped < 0x1_0000 {
        return None;
    }
    let model = mem::u64(ped as usize + MODEL_INFO_OFF)? as usize;
    let h = mem::u32(model + GENDER_OFF)?;
    Some(u32::from(h != 0 && h != GENDER_OTHER))
}

/// Builds the item key for `item` on this ped's body, from `pack` (0: the default pack). The
/// key is 12 bytes: item at 0, pack at 4, byte 8 `(gender << 4) | 1`, byte 10 all LODs (0x0F).
pub fn build_key(ped: u64, item: u32, pack: u32) -> Option<[u8; 12]> {
    build_key_g(item, pack, gender_of(ped)?)
}

/// Builds an item key with an explicit gender (0 or 1). Used when the ped's own
/// gender read is not trustworthy: a whole-look rebuild (Kerosene 0.13.x's
/// `_REQUEST_OUTFIT_COLLECTION`) can leave the ped's model record reading
/// gender 0, and the game then refuses gender-0 keys on a female body — the
/// gender-1 key is tried as well.
pub fn build_key_g(item: u32, pack: u32, gender: u32) -> Option<[u8; 12]> {
    let pack = if pack == 0x44e2_1c90 { 0 } else { pack };
    let mut out = Key16([0; 16]);
    // SAFETY: the game's key builder, on the game's own thread, with 16 bytes of ours.
    unsafe {
        std::mem::transmute::<usize, unsafe extern "system" fn(*mut u8, u32, u32, u32)>(crate::wears::at(BUILD_KEY))(
            out.0.as_mut_ptr(),
            item,
            gender,
            pack,
        );
    }
    let mut key = [0u8; 12];
    key.copy_from_slice(&out.0[..12]);
    out.0[..12].fill(0);
    // Every LOD, as the game's own piece loader sets it.
    key[10] = 0x0f;
    (u32::from_le_bytes([key[0], key[1], key[2], key[3]]) == item).then_some(key)
}

/// Whether the game has the piece's asset resident.
pub fn resident(key: &[u8; 12]) -> bool {
    // SAFETY: the game's resident check, on the game's own thread, with our 12-byte key.
    let ok = unsafe { std::mem::transmute::<usize, unsafe extern "system" fn(*const u8) -> u8>(crate::wears::at(RESIDENT))(key.as_ptr()) };
    ok != 0
}

/// Asks the game to load the piece's asset (fire-and-forget, empty delegates); `true` when the
/// game took the request.
pub fn request(key: &[u8; 12]) -> bool {
    let mut out = Align16([0; 16]);
    let pos = Align16([0; 16]);
    let none = [0u8; 64]; // two empty 32-byte delegates
    // SAFETY: the game's asset request, on the game's own thread, with buffers of ours.
    let ret = unsafe {
        std::mem::transmute::<usize, unsafe extern "system" fn(*mut u8, *const u8, u32, *const u8, *const u8, *const u8) -> *mut c_void>(
            crate::wears::at(REQUEST),
        )(out.0.as_mut_ptr(), key.as_ptr(), 0, pos.0.as_ptr(), none.as_ptr(), none.as_ptr())
    };
    let _ = ret;
    out.0[..12] == key[..]
}

/// Puts one loaded piece on the ped (`DirectEquipItem` mode 1, stamp 0, empty delegates).
pub fn equip(ped: u64, key: &[u8; 12]) -> bool {
    if ped < 0x1_0000 {
        return false;
    }
    let none = [0u8; 64];
    // SAFETY: the game's DirectEquipItem, on the game's own thread, with our key and delegates.
    let ok = unsafe {
        std::mem::transmute::<usize, unsafe extern "system" fn(u64, *const u8, u8, u64, *const u8, *const u8) -> u8>(
            crate::wears::at(DIRECT_EQUIP),
        )(ped, key.as_ptr(), 1, 0, none.as_ptr(), none.as_ptr())
    };
    ok != 0
}

/// Takes one piece off the ped by its item hash (`RemoveMetaPedItem`).
pub fn remove_item(ped: u64, item: u32) -> bool {
    if ped < 0x1_0000 || item == 0 {
        return false;
    }
    let Some(ecs) = mem::u32(ped as usize + ECS_OFF) else {
        return false;
    };
    // SAFETY: the game's RemoveMetaPedItem, on the game's own thread, with the ped's own ECS
    // handle and the item hash read from its MetaPed definition.
    unsafe {
        std::mem::transmute::<usize, unsafe extern "system" fn(u32, u32, u32)>(crate::wears::at(REMOVE_ITEM))(ecs, item, 0);
    }
    true
}

#[repr(C, align(16))]
struct Key16([u8; 16]);

#[repr(C, align(16))]
struct Align16([u8; 16]);
