//! "A lead wears": a lead (Lucia or Jason) stays who they are (model, animations, phone, story
//! state) and is dressed in another character's look. Ported from the Vicky mod's
//! `playermodel.rs` (alpha 3.2), the part the released mod uses, and widened from "Lucia wears
//! cs_vicki" to either lead and any character of `settings::roster`. Game build 1.0.2.1;
//! addresses are offsets from the image's base (RVAs from the preferred base 0x140000000).
//!
//! Wherever a ped of a lead's model is dressed (`+0x2778520` dresses one that exists,
//! `+0xdc3fb0` builds one dressed), the appearance handed over is replaced by the other
//! character's look. The look's files are asked for with `+0x5bafa20`, again in every session.
//! A change of the character, of the look, or of the mod on/off asks the game to dress the
//! player at once through `+0x19e4e60`; that happens on the game's own thread, in the
//! every-frame hook.
//!
//! The wardrobe switch of each lead lets the game's own composed outfits through, but never
//! one with no body in it (the guard in `worn`). Lucia's only, as in the Vicky mod: AUTO (an
//! outfit with her own body is replaced), and the way back when the mod is off (a composed
//! outfit that holds none of her own body is replaced by her own default look). For Jason
//! nothing is done when he wears no character.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};

use vicki_logic as logic;
use vicki_logic::{Live, PersonPiece, BASE_SKIN_OFF, LUCIA_BODY};

use crate::hook::{self, Patch, Regs};
use crate::mem;
use crate::settings::{self, Wardrobe};
use crate::Part;

fn say(text: std::fmt::Arguments) {
    let line = text.to_string();
    // 0.10.6 partitions: the message's established prefix decides its subsystem tag, so the
    // existing report patterns (`story garments:`, `wears:`, ...) stay valid.
    let part = if line.contains("story garments:") || line.contains("person pass:") {
        Part::Story
    } else if line.starts_with("  ") || line.starts_with("the game was asked to dress") {
        Part::Dress
    } else if line.starts_with("the every-frame hook runs") || line.contains("hooks placed") {
        Part::Hook
    } else {
        Part::Wear
    };
    crate::log_part(part, &line);
}

fn say_wait(text: std::fmt::Arguments) {
    crate::log_part(Part::Wait, &text.to_string());
}

fn say_redirect(text: std::fmt::Arguments) {
    crate::log_part(Part::Redirect, &text.to_string());
}

/// Where the game keeps its models: a key-to-number map and the models' records.
const MAP_COUNT: usize = 0x076d_5cd4;
const MAP_BUCKETS: usize = 0x076d_5cd8;
const IN_USE: usize = 0x076d_5cc0;
const RECORDS: usize = 0x076d_5c98;
const STRIDE: usize = 0x076d_5ca0;
const BUCKET: usize = 0x58;
const NO_MODEL: u32 = 0x3f_ffff;

const LOCAL_PLAYER: usize = 0x0ab5_6e38;
/// The make-the-player routine: `push rsi; push rdi; push rbx; sub rsp, 0x1c0`.
const CREATE_PLAYER: usize = 0x0267_38d0;
const CREATE_PLAYER_PROLOGUE: [u8; 10] = [0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xC0, 0x01, 0x00, 0x00];
const APPLY_OUTFIT: usize = 0x0277_8520;
const APPLY_OUTFIT_PROLOGUE: [u8; 19] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x08, 0x01, 0x00, 0x00];
const BUILD_PED: usize = 0x00dc_3fb0;
const BUILD_PED_PROLOGUE: [u8; 14] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x60];
/// The game's every-frame removal of peds: `call +0xc4ce10` at `+0x21f1fe4`.
const EVERY_FRAME_SITE: usize = 0x021f_1fe4;
const EVERY_FRAME_TARGET: usize = 0x00c4_ce10;
const DEFAULT_LOOK: usize = 0x05b5_6080;
const LOAD_LOOK: usize = 0x05ba_fa20;
const OUTFIT_RECORD_OF: usize = 0x0277_8940;
const DRESS: usize = 0x019e_4e60;
/// Where a model record keeps the hash its outfits are filed under.
const RECORD_WARDROBE: usize = 0x21c;
/// A character has at most this many looks, as far as is looked.
const MOST_LOOKS: usize = 128;

/// Vicki, and her base skin: one look more than the game gives her (number 15, after her 0 to
/// 14), made of her last look without its clothes and without her lipstick layer. The Vicky
/// mod's Darner builds had it in the place of look 14 by a rule on her outfit file as it was
/// read (alpha 1 to 3.2); a DLL cannot sit there, and the user wants look 14 left as the game
/// has it. So the look is put together by the game's own composer, as its wardrobe makes one.
/// The four: the bottoms `5981b546` and `54451fcd`, the mesh shrug `11a1bdcf`, the heels
/// `b9871841`. NOT `4ddc4266`: the Darner builds' rule switched it off too ("her lipstick
/// layer", for a pale patch on the upper lip), and test 1 of 2026-12-06 left it out: the
/// colour on her nipples and between her legs was gone with it (the user; look 14 with the
/// piece, on the same CNF 1.2.0, has the colour and clean lips). It is the colour layer of
/// those places as well as of the lips, as the first reading of 2026-12-02 had it ("the
/// chest's surface"), and the version the user chose then (test E) kept it.
const VICKI_KEY: u64 = 0x6307_3d1e_e4a0_783a;

const LUCIA_KEY: u64 = 0x6b13_b6b4_3f95_9856;
const JASON_KEY: u64 = 0xfbf1_dae4_1545_b75d;

static BASE: AtomicUsize = AtomicUsize::new(0);
static WEARS_SAID: AtomicU64 = AtomicU64::new(0);
/// A look's pieces: {component, wardrobe} pairs.
type Pieces = Vec<(u32, u32)>;
/// The pieces of the looks read this session, by look id and filed hash. Emptied when a
/// session starts.
/// The pieces of every look read this session, kept by look id and filed hash. 0.10.4: an LRU
/// (the front the most recently read, the back the oldest) of [`PIECES_SEEN_MAX`] entries: a
/// session with many different looks (driving past NPCs, cutscene doubles) used to fill the
/// old fixed list and then read every look anew on the game's own composer lock.
static PIECES_SEEN: Mutex<Vec<((u32, u32), Option<Pieces>)>> = Mutex::new(Vec::new());
/// 0.10.4: how many looks' pieces are kept (the old list stopped inserting at 4096 and then
/// never read a look again without a composer round trip on the game's lock).
const PIECES_SEEN_MAX: usize = 8192;
/// Every look's files of the character a lead wears, pre-loaded once in `take()`, so a later
/// outfit switch is a pointer swap, not a `load_look()` disk read on the game's main thread.
/// Populated in `take()` (once, when a character is taken); cleared and refilled on the next
/// character change.
static PRELOADED: Mutex<Vec<Vec<usize>>> = Mutex::new(Vec::new());
/// The game's outfits the guard has replaced this session (id, filed), each said once.
static GUARDED: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());
/// Set while our own code runs on the game's thread in the every-frame hook.
static IN_TICK: AtomicBool = AtomicBool::new(false);
static TICKS: AtomicU64 = AtomicU64::new(0);

/// One of Vicki's person pieces as her live ped actually wears it: its MetaPed category, its
/// item, and its 12-byte MetaPed key (barber-chosen hair, brows, ... included).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KeptPiece {
    pub cat: u32,
    pub item: u32,
    pub key: [u8; 12],
}

/// A single piece the game (barber, Kerosene's catalog, a wardrobe piece) put on. A non-head
/// piece is kept into Vicki's snapshot by the next pass; head-worn pieces (hair, colour, layers,
/// headwear) are the player's / game's and never adopted.
#[derive(Clone, Copy, Debug)]
struct Choice {
    item: u32,
}

/// One ped's pending person pass (0.10.10): the game dressed it in an outfit of its own
/// (story costume, wardrobe, shop), and the every-frame hook compares the ped's live MetaPed
/// categories with Vicki's person pieces and swaps only the mismatched ones.
struct Reconcile {
    /// The ped addressed, or 0: the local player, resolved when the task runs.
    ped: u64,
    id: u32,
    filed: u32,
    kind: u8,
    /// When the request was made (the game's own outfit application gets 250 ms to land).
    started: std::time::Instant,
    /// When the task next runs.
    next: std::time::Instant,
    /// 0 waiting for the game's outfit; 1 applying/verifying.
    stage: u8,
    tries: u32,
    /// Last asset request sent (rate limit).
    asked: std::time::Instant,
}

/// 0.10.26: a person piece the game will not take onto a ped (`DirectEquipItem` succeeds but
/// the piece never shows up on that ped's live list - seen for the lipstick on stand-in and
/// rapidly re-dressed peds). After three failed attempts a piece is left off on that ped for
/// a while instead of being re-queued on every pass, and the pass converges instead of
/// giving up after 25 s.
struct Unlandable {
    ped: u64,
    cat: u32,
    item: u32,
    fails: u32,
    /// When the piece may be tried on this ped again.
    until: std::time::Instant,
}

/// Person-pass log lines a session at most.
static PERSON_SAID: AtomicU64 = AtomicU64::new(0);

/// How it stands with the character a lead is to wear, for the menu.
pub const NOT_YET: usize = 0;
pub const READY: usize = 1;
pub const NO_LOOKS: usize = 2;
pub const NOT_FOUND: usize = 3;

/// 0.10.6: how often a pending bounded wait is polled on the game's every-frame hook.
const WAIT_POLL: std::time::Duration = std::time::Duration::from_millis(250);

/// 0.10.32: how long a ped seen by the dress hook is kept as the fallback for a stale
/// `local_player()` pointer when the hook has not seen it again (it is refreshed on every
/// dress event and on every matching `local_player()` read, and cleared when a session starts).
const PED_CACHE_FOR: std::time::Duration = std::time::Duration::from_secs(120);

/// 0.10.6: what a bounded wait waits for. Adapted from beautyLu's explicit model wait/timeout:
/// the game streams its models in after a load, and a character or ped that is not there yet
/// must not be given up for good at the first look.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Waiting {
    /// The lead's own model or the configured character's model is not in the model map yet.
    Model,
    /// The ped to dress (the local player, or a story ped / own restore after a revoke) is not
    /// a ped of the lead's model yet.
    Ped,
    /// The redirect was revoked before the lead's own model was known: restore the lead's own
    /// default look once the model streams in.
    OwnModel,
}

/// 0.10.6: one bounded wait of a lead, owned by the current redirect rule generation.
#[derive(Clone)]
struct Wait {
    what: Waiting,
    started: std::time::Instant,
    deadline: std::time::Instant,
    next: std::time::Instant,
    tries: u32,
    look: usize,
    ped: u64,
    rule: u64,
    why: String,
}

/// One of the two leads, and what is known of the character they wear.
pub struct Lead {
    index: usize,
    name: &'static str,
    key: u64,
    /// The lead's own model: its record and number, and its own default look (16 bytes of
    /// ours); 0 until the game's model map has it.
    record: AtomicUsize,
    number: AtomicUsize,
    own_look: AtomicUsize,
    /// The 16 bytes of ours that hold the other character's look, handed to the game.
    look: AtomicUsize,
    /// The character those bytes are of (its model key; 0: none taken yet), the hash its looks
    /// are filed under, how many looks it has, and how it stands ([`READY`], ...).
    other: AtomicU64,
    /// That character's own model (number and record), for "swap places": peds of it are
    /// dressed as the lead. `NO_MODEL` and 0 while no character is taken.
    other_number: AtomicUsize,
    other_record: AtomicUsize,
    /// Cleared when a session starts: the lead's own look's files are then asked for again
    /// for the character's model.
    stand_in_asked: AtomicBool,
    /// Cleared when a session starts: "body: theirs" then asks for the look's files again.
    body_asked: AtomicBool,
    filed: AtomicUsize,
    looks: AtomicUsize,
    status: AtomicUsize,
    busy: AtomicBool,
    /// Cleared when a session starts: the look's files are then asked for again.
    loaded: AtomicBool,
    /// The pieces of the look the lead wears now (the other character's body and clothes), for
    /// the guard against outfits with no body. Empty: not known.
    wearing_pieces: Mutex<Pieces>,
    /// The base skin (see [`BASE_SKIN_OFF`]): the composer's state the look lives in (0: none
    /// yet), the 16 bytes of ours that hold the character's last look (its files are the base
    /// skin's), whether the base skin is what the lead wears now, whether it has been made in
    /// this session, whether the state is of a session before, and whether the player is still
    /// to be dressed in it.
    skin_state: AtomicUsize,
    skin_files: AtomicUsize,
    skin_worn: AtomicBool,
    skin_made: AtomicBool,
    skin_stale: AtomicBool,
    skin_retry: AtomicUsize,
    /// What the every-frame hook last acted on: the character's key, the look, whether off.
    seen: Mutex<Option<(u64, usize, bool)>>,
    /// Vicki's current person pieces (category, item, key), captured from her live ped while
    /// it is in her own state (her face layers in place): the expected look of the person
    /// pass. `None` until captured; a pass with no snapshot seeds from `vicki_logic::VICKI_PERSON`.
    person: Mutex<Option<Vec<KeptPiece>>>,
    /// 0.10.10: single pieces the player chose (a look of kind 1 the game/Kerosene/barber
    /// put on: its item hash), kept into `person` by the next person pass instead of being
    /// reverted to Vicki's old piece.
    person_choices: Mutex<Vec<Choice>>,
    /// Until when a single-piece choice (kind 1) may still be landing on the ped: the person
    /// pass waits before reverting a category the player may have just chosen.
    choices_deadline: Mutex<Option<std::time::Instant>>,
    /// The live MetaPed list the last "live pieces changed" log compared against.
    last_live: Mutex<Option<Vec<Live>>>,
    /// 0.1.4-native: the live body-shape piece (category `1e047664`) of the followed ped: the
    /// game's fitness / physique appearance. Captured from live, never forced from the person
    /// snapshot; when an outfit re-application resets it to a stock default while a fit
    /// (non-default) shape is held, the held piece is put back (`equip`). A new non-default
    /// piece from the game (a workout rebuild) replaces it.
    shape: Mutex<Option<KeptPiece>>,
    /// When the held shape was last put back (rate limit for that equip).
    shape_retry: Mutex<Option<std::time::Instant>>,
    /// When the held shape was last mentioned in the log (rate limit for the message).
    shape_said: Mutex<Option<std::time::Instant>>,
    /// 0.2.1-tequila: when a Kerosene whole-look rebuild (>= 8 categories in one burst) hit a ped
    /// that was already wearing Vicki's face. Once the ped is quiet the pass puts Vicki's 28
    /// face/body pieces back from the snapshot even when every item already matches: Kerosene's
    /// own composition can leave the right items with another key or stale textures, which showed
    /// as a mosaic skin until a save reload rebuilt the ped.
    kero_rebuild_at: Mutex<Option<std::time::Instant>>,
    /// 0.2.1-tequila: rate limit for the log of the key-mismatch repair.
    key_fix_said: Mutex<Option<std::time::Instant>>,
    /// When the live MetaPed list last changed: a composed look is applied piece by piece, and
    /// the person pass waits for a quiet moment before it puts Vicki's pieces back.
    last_change: Mutex<Option<std::time::Instant>>,
    /// 0.10.15: when the read-only person-pass self-test last ran (throttled by `selftest_ms`).
    last_selftest: Mutex<Option<std::time::Instant>>,
    /// 0.10.20: person pieces handed to `DirectEquipItem` that have not landed on the live ped
    /// yet (cat, item, when). The game applies them asynchronously, so a piece is not handed
    /// again until it shows up or `pass_hand_ms` has passed.
    handed: Mutex<Vec<(u32, u32, std::time::Instant)>>,
    /// The pending person pass (see [`Reconcile`]): at most one per lead.
    reconcile: Mutex<Option<Reconcile>>,
    /// 0.10.26: pieces the game will not take onto a ped (see [`Unlandable`]).
    unlandable: Mutex<Vec<Unlandable>>,
    /// 0.10.26: the pieces this pass added (cat, item, when), checked against the next read.
    last_adds: Mutex<Vec<(u32, u32, std::time::Instant)>>,
    /// 0.10.32: the last ped of this lead's model the dress hook saw (ped, when). When the
    /// game's cached local-player pointer (`local_player`) lags behind and names a ped of
    /// another model, `player_ped()` falls back to this one instead of giving up.
    last_ped: Mutex<Option<(u64, std::time::Instant)>>,
    /// 0.1.2-native: the last ped of this lead's model the dress hook saw, kept apart from
    /// `last_ped` (which `player_ped()` refills from the game's cached pointer on every
    /// matching read). After the game rebuilds the player ped (a new game), the cached pointer
    /// can keep naming the old ped (whose memory still reads as a ped of the lead's model, with
    /// Vicki's face); the dress hook saw the new ped. The person pass, self-test and self-heal
    /// follow this ped while it is fresh and readable.
    hook_ped: Mutex<Option<(u64, std::time::Instant)>>,
    /// 0.1.2-native: when the build hook last built a ped of this lead's model. The dress of
    /// that newly built ped may take over `hook_ped` even while the old ped still reads as one
    /// of the model and the cached local-player pointer still names it.
    build_pending: Mutex<Option<std::time::Instant>>,
    /// 0.10.32: when the fallback to `last_ped` was last logged (at most once per 10 s).
    ped_fallback_said: Mutex<Option<std::time::Instant>>,
    /// 0.10.25: the last self-heal pass (ped, when): the queue-empty path queues a pass for a
    /// ped that lost Vicki's face only once per 5 s per ped, so a look the game keeps re-applying
    /// is never fought pass against pass.
    self_heal: Mutex<Option<(u64, std::time::Instant)>>,
    /// 0.1.4-native: the last MetaPed change that was not this mod's own equip/remove.
    /// Used as the settle clock when Kerosene is present, so our own 28-piece batch does not
    /// hold back the next pass while an outside writer is still rebuilding the ped.
    last_external_change: Mutex<Option<std::time::Instant>>,
    /// Until when MetaPed changes are treated as this mod's own (right after a successful
    /// equip/remove), so a Kerosene rebuild is not mistaken for our own write in the same tick.
    own_write_until: Mutex<Option<std::time::Instant>>,
    /// Until when the person pass yields after a large external whole-look rebuild (Kerosene's
    /// Restore Character / Repair Automatically / Wear Their Look).
    kero_yield_until: Mutex<Option<std::time::Instant>>,
    /// 0.10.6: the redirect rule generation. Bumped whenever the target changes, a session
    /// starts or the redirect is revoked; a pending wait carries the generation it was made
    /// under, so it can never dress a rule that was revoked since ("revocable redirect").
    rule: AtomicU64,
    /// Whether a bounded wait may be pending (keeps the every-frame hook lock-free otherwise).
    has_wait: AtomicBool,
    /// The one bounded wait of this lead (model / ped / own restore streaming wait).
    wait: Mutex<Option<Wait>>,
}

impl Lead {
    const fn new(index: usize, name: &'static str, key: u64) -> Lead {
        Lead {
            index,
            name,
            key,
            record: AtomicUsize::new(0),
            number: AtomicUsize::new(NO_MODEL as usize),
            own_look: AtomicUsize::new(0),
            look: AtomicUsize::new(0),
            other: AtomicU64::new(0),
            other_number: AtomicUsize::new(NO_MODEL as usize),
            other_record: AtomicUsize::new(0),
            stand_in_asked: AtomicBool::new(false),
            body_asked: AtomicBool::new(false),
            filed: AtomicUsize::new(0),
            looks: AtomicUsize::new(0),
            status: AtomicUsize::new(NOT_YET),
            busy: AtomicBool::new(false),
            loaded: AtomicBool::new(true),
            wearing_pieces: Mutex::new(Vec::new()),
            skin_state: AtomicUsize::new(0),
            skin_files: AtomicUsize::new(0),
            skin_worn: AtomicBool::new(false),
            skin_made: AtomicBool::new(false),
            skin_stale: AtomicBool::new(false),
            skin_retry: AtomicUsize::new(0),
            seen: Mutex::new(None),
            person: Mutex::new(None),
            person_choices: Mutex::new(Vec::new()),
            choices_deadline: Mutex::new(None),
            last_live: Mutex::new(None),
            shape: Mutex::new(None),
            shape_retry: Mutex::new(None),
            shape_said: Mutex::new(None),
            kero_rebuild_at: Mutex::new(None),
            key_fix_said: Mutex::new(None),
            last_change: Mutex::new(None),
            last_selftest: Mutex::new(None),
            handed: Mutex::new(Vec::new()),
            reconcile: Mutex::new(None),
            unlandable: Mutex::new(Vec::new()),
            last_adds: Mutex::new(Vec::new()),
            self_heal: Mutex::new(None),
            last_external_change: Mutex::new(None),
            own_write_until: Mutex::new(None),
            kero_yield_until: Mutex::new(None),
            last_ped: Mutex::new(None),
            hook_ped: Mutex::new(None),
            build_pending: Mutex::new(None),
            ped_fallback_said: Mutex::new(None),
            rule: AtomicU64::new(1),
            has_wait: AtomicBool::new(false),
            wait: Mutex::new(None),
        }
    }
}

static LEADS: [Lead; settings::LEADS] = [Lead::new(0, "Lucia", LUCIA_KEY), Lead::new(1, "Jason", JASON_KEY)];

/// For the menu: how many looks the character a lead wears has (0: not known yet).
pub fn looks(lead: usize) -> usize {
    let l = &LEADS[lead];
    if l.other.load(Relaxed) == settings::character(lead).key { l.looks.load(Relaxed) } else { 0 }
}

/// How many looks the mod adds to those of the character a lead is to wear: Vicki's base skin.
pub fn extra_looks(lead: usize) -> usize {
    usize::from(settings::character(lead).key == VICKI_KEY)
}

/// For the menu: how it stands with the character a lead is to wear.
pub fn status(lead: usize) -> usize {
    let l = &LEADS[lead];
    if l.other.load(Relaxed) == settings::character(lead).key { l.status.load(Relaxed) } else { NOT_YET }
}

pub(crate) fn at(rva: usize) -> usize {
    BASE.load(Relaxed) + rva
}

#[derive(Clone, Copy)]
struct Model {
    number: u32,
    record: usize,
}

fn record_of(number: u32) -> Option<usize> {
    if number == NO_MODEL {
        return None;
    }
    let in_use = mem::u64(at(IN_USE))? as usize;
    if mem::u8(in_use + (number >> 3) as usize)? >> (number & 7) & 1 == 0 {
        return None;
    }
    let records = mem::u64(at(RECORDS))? as usize;
    let stride = mem::u32(at(STRIDE))? as usize;
    if records == 0 {
        return None;
    }
    let record = mem::u64(records + number as usize * stride)? as usize;
    (record != 0).then_some(record)
}

/// The model of `key`, the way the game's own lookup goes through its map.
fn lookup(key: u64) -> Option<Model> {
    let buckets = u64::from(mem::u32(at(MAP_COUNT))?);
    if key == 0 || buckets == 0 {
        return None;
    }
    let bucket = at(MAP_BUCKETS) + (key % buckets) as usize * BUCKET;
    let entries = (mem::u32(bucket + 4)? as usize).min(1 << 20);
    let (keys, numbers) = (mem::u64(bucket + 8)? as usize, mem::u64(bucket + 0x18)? as usize);
    let i = (0..entries).find(|&i| mem::u64(keys + i * 8) == Some(key))?;
    let number = mem::u32(numbers + i * 4)? & NO_MODEL;
    Some(Model { number, record: record_of(number)? })
}

fn local_player() -> u64 {
    mem::u64(at(LOCAL_PLAYER)).unwrap_or(0)
}

type DefaultLook = unsafe extern "C" fn(*mut u8, u32, u32);
type LoadLook = unsafe extern "C" fn(*mut u8, u32, *const u8, u8);
type OutfitRecordOf = unsafe extern "C" fn(*const u8) -> u64;
type Dress = unsafe extern "C" fn(u64, *const u8, u8, u64, *const u8, *const u8) -> u8;

/// The game's routines this calls, on its own threads, with the arguments its own code gives them.
fn default_look() -> DefaultLook {
    unsafe { std::mem::transmute(at(DEFAULT_LOOK)) }
}
fn load_look() -> LoadLook {
    unsafe { std::mem::transmute(at(LOAD_LOOK)) }
}

/// A model's look of that number, as the game's routine fills it (12 bytes of the 16), and the
/// hash it is filed under.
fn look_of(number: u32, index: usize) -> ([u8; 16], u32) {
    let mut look = [0u8; 16];
    // SAFETY: the game's routine that fills a model's default appearance, 16 bytes of ours.
    unsafe { default_look()(look.as_mut_ptr(), number, index as u32) };
    (look, u32::from_le_bytes([look[4], look[5], look[6], look[7]]))
}

/// Has the game load a look's files for a model, as its make-the-player routine does.
fn ask_files(number: u32, look: usize) {
    let out: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
    // SAFETY: the game's loader with the arguments its make-the-player routine gives it.
    unsafe { load_look()(out.as_mut_ptr(), number, look as *const u8, 1) };
}

impl Lead {
    /// Asks the game to load every look of a character once, here on the character change, so
    /// an outfit switch in `put_on()` is only a pointer swap and never a `load_look()` disk read
    /// on the game's main thread. Replaces the set kept for this lead on every `take()`.
    fn preload(&self, number: u32, count: usize) {
        let mut pre = PRELOADED.lock().unwrap_or_else(|e| e.into_inner());
        pre.resize(self.index + 1, Vec::new());
        pre[self.index].clear();
        for i in 0..count {
            let (bytes, _) = look_of(number, i);
            let leaked: &'static mut [u8; 16] = Box::leak(Box::new(bytes));
            ask_files(number, leaked.as_ptr() as usize);
            pre[self.index].push(leaked.as_ptr() as usize);
        }
        drop(pre);
        say(format_args!("{} wears: all {count} looks pre-loaded (switching is instant)", self.name));
    }
}

impl Lead {
    /// 0.10.6: starts or refreshes a bounded wait on the game's frame hook. `ms` comes from
    /// `model_wait_ms` (0: no wait). With the same kind and rule already pending only the
    /// target look, ped and reason are refreshed (the poll interval is not reset).
    fn wait_for(&self, what: Waiting, look: usize, ped: u64, why: String) -> bool {
        let ms = settings::model_wait_ms();
        if ms == 0 {
            return false;
        }
        let now = std::time::Instant::now();
        let rule = self.rule.load(Relaxed);
        let Ok(mut hold) = self.wait.lock() else {
            return false;
        };
        if let Some(w) = hold.as_mut().filter(|w| w.rule == rule && w.what == what && w.ped == ped) {
            if look != 0 {
                w.look = look;
            }
            if ped != 0 {
                w.ped = ped;
            }
            w.why = why;
            return true;
        }
        *hold = Some(Wait {
            what,
            started: now,
            deadline: now + std::time::Duration::from_millis(ms),
            next: now,
            tries: 0,
            look,
            ped,
            rule,
            why: why.clone(),
        });
        self.has_wait.store(true, Relaxed);
        drop(hold);
        say_wait(format_args!(
            "{} wears: waiting up to {ms} ms for {why} (rule #{rule}; polled on the every-frame hook)",
            self.name
        ));
        true
    }

    fn clear_wait(&self, rule: u64, what: Waiting) {
        if let Ok(mut hold) = self.wait.lock() {
            if hold.as_ref().is_some_and(|w| w.rule == rule && w.what == what) {
                *hold = None;
                self.has_wait.store(false, Relaxed);
            }
        }
    }

    fn cancel_wait(&self) {
        if let Ok(mut hold) = self.wait.lock() {
            *hold = None;
            self.has_wait.store(false, Relaxed);
        }
    }

    /// The local player ped if it is a ped of this lead's model (the lead's own, or the
    /// character's when "body: theirs" is on).
    ///
    /// 0.10.32: the game's cached local-player pointer (`local_player`) can lag behind after a
    /// save transfer / Kerosene rebuild and name a ped that is not of this lead's model (or an
    /// abandoned ped). The dress hook still sees the live ped of this lead's model; the last
    /// such ped seen is remembered (`last_ped`) and used while the cached pointer disagrees,
    /// as long as it still is a ped of this lead's model. Never a ped of another model: the
    /// same `of_lead_model` check as the direct path.
    fn player_ped(&self) -> Option<u64> {
        let player = local_player();
        if self.of_lead_model(player) {
            self.note_ped(player);
            return Some(player);
        }
        let cached = match self.last_ped.lock() {
            Ok(mut slot) => match *slot {
                Some((ped, when)) if when.elapsed() <= PED_CACHE_FOR && self.of_lead_model(ped) => Some(ped),
                Some(_) => {
                    *slot = None;
                    None
                }
                None => None,
            },
            Err(_) => None,
        };
        if let Some(ped) = cached {
            let due = match self.ped_fallback_said.lock() {
                Ok(mut at) => match *at {
                    Some(t) if t.elapsed() < std::time::Duration::from_secs(10) => false,
                    _ => {
                        *at = Some(std::time::Instant::now());
                        true
                    }
                },
                Err(_) => false,
            };
            if due {
                say(format_args!(
                    "  {}: the game's local-player pointer names {player:#x}, not a ped of {}'s model; following the ped 0x{ped:x} the dress hook last saw",
                    self.name, self.name
                ));
            }
            return Some(ped);
        }
        None
    }

    /// 0.10.32: remembers `ped` if it is a ped of this lead's model (called by the dress hook,
    /// which sees the ped the game really dresses, and by `player_ped` on a fresh match).
    fn note_ped(&self, ped: u64) {
        if ped < 0x1_0000 || !self.of_lead_model(ped) {
            return;
        }
        if let Ok(mut slot) = self.last_ped.lock() {
            *slot = Some((ped, std::time::Instant::now()));
        }
    }

    /// 0.1.2-native: remembers the ped the dress hook dressed as this lead (only the dress
    /// hook writes this; `player_ped()` does not overwrite it with the game's cached pointer).
    /// A dress of another ped of the same model does not take over a fresh, readable player ped
    /// (the game also dresses abandoned older peds of the player's model); only the first dress
    /// after a build of this lead's model, or a dress of the cached local player, does.
    fn note_hook_ped(&self, ped: u64) {
        if ped < 0x1_0000 || !self.of_lead_model(ped) {
            return;
        }
        let now = std::time::Instant::now();
        let built = match self.build_pending.lock() {
            Ok(slot) => slot.is_some_and(|at| now.saturating_duration_since(at) <= std::time::Duration::from_secs(3)),
            Err(_) => false,
        };
        if !built && ped != local_player() {
            if let Ok(slot) = self.hook_ped.lock() {
                if let Some((old, when)) = *slot {
                    if old != ped && when.elapsed() <= PED_CACHE_FOR && self.of_lead_model(old) {
                        return;
                    }
                }
            }
        }
        if let Ok(mut slot) = self.build_pending.lock() {
            slot.take();
        }
        if let Ok(mut slot) = self.hook_ped.lock() {
            *slot = Some((ped, now));
        }
    }

    /// Whether `ped` is still a ped of this lead's model.
    fn of_lead_model(&self, ped: u64) -> bool {
        if ped < 0x1_0000 {
            return false;
        }
        let model = mem::u64(ped as usize + 0x20);
        let theirs = self.body_theirs() && model == Some(self.other_record.load(Relaxed) as u64);
        model == Some(self.record.load(Relaxed) as u64) || theirs
    }

    /// 0.10.6: polls the one bounded wait. Called from the game's every-frame hook only while
    /// `has_wait` is set, at most every [`WAIT_POLL`]; no lock is held while a game routine
    /// runs (the dress call re-enters the hooks).
    fn poll_wait(&self) {
        if !self.has_wait.load(Relaxed) {
            return;
        }
        let now = std::time::Instant::now();
        let rule = self.rule.load(Relaxed);
        let due = {
            let Ok(mut hold) = self.wait.lock() else {
                self.has_wait.store(false, Relaxed);
                return;
            };
            let Some(w) = hold.as_mut() else {
                self.has_wait.store(false, Relaxed);
                return;
            };
            if w.rule != rule {
                *hold = None;
                self.has_wait.store(false, Relaxed);
                return;
            }
            if now < w.next {
                return;
            }
            if now >= w.deadline {
                let w = hold.take().expect("the wait was just seen");
                self.has_wait.store(false, Relaxed);
                let ms = settings::model_wait_ms();
                let text = format!(
                    "{} wears: gave up after {ms} ms waiting for {} ({} retries in {:.2} s): the game's own look stays until the next request",
                    self.name,
                    w.why,
                    w.tries,
                    now.duration_since(w.started).as_secs_f32()
                );
                drop(hold);
                say_wait(format_args!("{text}"));
                if w.what == Waiting::Model {
                    // The rule's character could not be worn in time: fall back to the lead's
                    // own default look, as the tick used to do at once.
                    self.take_off();
                }
                return;
            }
            w.next = now + WAIT_POLL;
            w.tries += 1;
            w.clone()
        };
        match due.what {
            Waiting::Model => {
                let key = settings::character(self.index).key;
                if key == 0 || settings::restore() {
                    self.clear_wait(due.rule, due.what);
                    return;
                }
                if self.wearing() {
                    self.clear_wait(due.rule, due.what);
                    say_wait(format_args!(
                        "{} wears: {}'s model is in after {:.2} s ({} tries); applying the look",
                        self.name,
                        settings::character(self.index).name,
                        now.duration_since(due.started).as_secs_f32(),
                        due.tries
                    ));
                    self.put_on();
                } else if self.other.load(Relaxed) == key && matches!(self.status.load(Relaxed), NO_LOOKS | NOT_FOUND) {
                    self.clear_wait(due.rule, due.what);
                    say_wait(format_args!(
                        "{} wears: {} cannot be worn; wait ended after {:.2} s and the lead's own look is restored",
                        self.name,
                        settings::character(self.index).name,
                        now.duration_since(due.started).as_secs_f32()
                    ));
                    self.take_off();
                }
            }
            Waiting::Ped => {
                let target = if self.of_lead_model(due.ped) {
                    Some(due.ped)
                } else {
                    self.player_ped()
                };
                let look = self
                    .wait
                    .lock()
                    .ok()
                    .and_then(|w| w.as_ref().filter(|w| w.rule == due.rule).map(|w| w.look))
                    .unwrap_or(due.look);
                if let Some(ped) = target {
                    self.clear_wait(due.rule, due.what);
                    let done = self.dress_ped(ped, look, "the look, once the ped was ready");
                    say_wait(format_args!(
                        "{} wears: the ped 0x{ped:x} was ready after {:.2} s ({} tries): the look {}",
                        self.name,
                        now.duration_since(due.started).as_secs_f32(),
                        due.tries,
                        if done { "was asked for" } else { "was refused" }
                    ));
                }
            }
            Waiting::OwnModel => {
                if self.known() && self.own_look.load(Relaxed) != 0 {
                    self.clear_wait(due.rule, due.what);
                    say_wait(format_args!(
                        "{} wears: their own model is in after {:.2} s ({} tries); restoring their own default look",
                        self.name,
                        now.duration_since(due.started).as_secs_f32(),
                        due.tries
                    ));
                    self.take_off();
                }
            }
        }
    }

    /// 0.10.6: ends one redirect rule and starts the next generation: cancels a pending wait
    /// (so a retry of the rule before can never dress the lead later), clears the story-made
    /// look when `clear_story` is set (the made look belongs to the rule that made it), and
    /// logs the change under [redirect]. The next wait captures the new generation.
    fn reroute(&self, why: &str, clear_story: bool) -> u64 {
        self.cancel_wait();
        let old = self.rule.load(Relaxed);
        let new = self.rule.fetch_add(1, Relaxed).wrapping_add(1);
        if clear_story {
            self.skin_made.store(false, Relaxed);
            self.skin_stale.store(true, Relaxed);
            self.skin_retry.store(0, Relaxed);
            if let Ok(mut w) = self.wearing_pieces.lock() {
                w.clear();
            }
        }
        say_redirect(format_args!(
            "{} wears: redirect rule #{old} -> #{new} ({why}): pending waits dropped{}",
            self.name,
            if clear_story { "; story-made look cleared" } else { "" }
        ));
        new
    }

    /// The lead's own model, once the game's model map has it: its record, its number, and
    /// its own default look.
    fn known(&self) -> bool {
        if self.record.load(Relaxed) != 0 {
            return true;
        }
        let Some(own) = lookup(self.key) else {
            return false;
        };
        if self.busy.swap(true, Relaxed) {
            return false;
        }
        if self.record.load(Relaxed) == 0 {
            let look: &'static mut [u8; 16] = Box::leak(Box::new(look_of(own.number, 0).0));
            self.own_look.store(look.as_ptr() as usize, Relaxed);
            self.number.store(own.number as usize, Relaxed);
            self.record.store(own.record, Relaxed);
        }
        self.busy.store(false, Relaxed);
        true
    }

    /// Whether the lead is to wear another character now, and that character's look is taken.
    fn wearing(&self) -> bool {
        let key = settings::character(self.index).key;
        if key == 0 || settings::restore() {
            return false;
        }
        if !self.known() {
            // The lead's own model streams in some time after the image appears: wait for a
            // bounded time instead of treating the character as unwearable for good.
            self.wait_for(Waiting::Model, 0, 0, format!("{}'s own model (key {:#x}) to stream in", self.name, self.key));
            return false;
        }
        if self.other.load(Relaxed) == key {
            return self.status.load(Relaxed) == READY;
        }
        if lookup(key).is_none() {
            self.wait_for(Waiting::Model, 0, 0, format!("{}'s model to be in the game's map", settings::character(self.index).name));
            return false;
        }
        if self.busy.swap(true, Relaxed) {
            return false;
        }
        let taken = self.take(key);
        self.busy.store(false, Relaxed);
        taken
    }

    /// Takes the character of `key`: counts its looks, takes the one asked for into our 16
    /// bytes, and has the game load that look's files for the lead's model.
    fn take(&self, key: u64) -> bool {
        let who = settings::character(self.index).name;
        self.other_number.store(NO_MODEL as usize, Relaxed);
        self.other_record.store(0, Relaxed);
        let Some(other) = lookup(key) else {
            // Not in the model map yet (still streaming in): never cache NOT_FOUND here; the
            // bounded wait retries and the next request tries again.
            self.wait_for(Waiting::Model, 0, 0, format!("{who}'s model to be in the game's map"));
            return false;
        };
        let filed = mem::u32(other.record + RECORD_WARDROBE).unwrap_or(0);
        // The character's looks: numbers from 0 for as long as the look is filed under the
        // character's own hash and is not the first one again.
        let mut count = 0;
        let mut first = 0u32;
        while filed != 0 && count < MOST_LOOKS {
            let (look, under) = look_of(other.number, count);
            let id = u32::from_le_bytes([look[0], look[1], look[2], look[3]]);
            if under != filed || (count > 0 && id == first) {
                break;
            }
            if count == 0 {
                first = id;
            }
            count += 1;
        }
        if count == 0 {
            self.looks.store(0, Relaxed);
            self.status.store(NO_LOOKS, Relaxed);
            self.other.store(key, Relaxed);
            say(format_args!(
                "{} wears: {who} (model {}) has no looks of its own (filed under {filed:#010x}): cannot be worn, left as the game has them",
                self.name, other.number
            ));
            return false;
        }
        // The look asked for: one of the character's own, or the one the mod adds after them
        // (Vicki's base skin); if that cannot be made, her last look.
        let asked = settings::look(self.index).min(count - 1 + extra_looks(self.index));
        let skin = if asked == count { self.base_skin(other.number, count, filed) } else { None };
        let index = if skin.is_some() { count } else { asked.min(count - 1) };
        let new = skin.unwrap_or_else(|| look_of(other.number, index).0);
        let look = match self.look.load(Relaxed) {
            0 => {
                let fresh: &'static mut [u8; 16] = Box::leak(Box::new([0u8; 16]));
                self.look.store(fresh.as_ptr() as usize, Relaxed);
                fresh.as_ptr() as usize
            }
            there => there,
        };
        // SAFETY: the 16 bytes of ours for this lead's look, written on the game's own thread.
        unsafe { std::ptr::copy_nonoverlapping(new.as_ptr(), look as *mut u8, 12) };
        self.skin_worn.store(skin.is_some(), Relaxed);
        if skin.is_none() {
            // Pre-load every look's files once here, so a later outfit switch is a pointer
            // swap, not a load_look() disk read on the game's main thread.
            self.preload(other.number, count);
            self.note_pieces(look, who);
        }
        self.filed.store(filed as usize, Relaxed);
        self.looks.store(count, Relaxed);
        // `loaded` is left as it is: the files are asked for again when the lead's ped is
        // built this session, as the built-in mod and alpha 4.0 did.
        self.other_number.store(other.number as usize, Relaxed);
        self.other_record.store(other.record, Relaxed);
        self.stand_in_asked.store(false, Relaxed);
        self.status.store(READY, Relaxed);
        self.other.store(key, Relaxed);
        say(format_args!(
            "{} wears: peds of {}'s model {} (record {:#x}) are dressed as {who} in {:02x?} (model {}, look {index} of {count}); its files were asked for",
            self.name,
            self.name,
            self.number.load(Relaxed),
            self.record.load(Relaxed),
            &new[..12],
            other.number
        ));
        true
    }

    /// Asks the game to dress the player (if a ped of this lead's model) in `look` at once.
    /// With a bounded wait configured, a player ped that is not ready yet is waited for on the
    /// every-frame hook (`Waiting::Ped`) and dressed when it is; returns true (handled).
    fn dress_player(&self, look: usize, what: &str) -> bool {
        if let Some(player) = self.player_ped() {
            return self.dress_ped(player, look, what);
        }
        let player = local_player();
        let why = if player < 0x1_0000 {
            "the local player ped to exist".to_string()
        } else {
            format!("the local player ped to be one of {}'s model", self.name)
        };
        if !self.wait_for(Waiting::Ped, look, 0, why) {
            say(format_args!("  the player is not {} now: it shows when the game next dresses them", self.name));
        }
        true
    }

    /// Lays `what` on `player` through the game's own wrapper. `player` is a ped of the
    /// lead's model: the local player, or the ped the game last dressed in the made story
    /// look (which in a story scene is not the pointer `local_player()` holds).
    fn dress_ped(&self, player: u64, look: usize, what: &str) -> bool {
        // SAFETY: two of the game's routines with the arguments its own code gives them.
        let (record_of, dress): (OutfitRecordOf, Dress) = unsafe { (std::mem::transmute(at(OUTFIT_RECORD_OF)), std::mem::transmute(at(DRESS))) };
        // SAFETY: as above, on the game's own thread.
        let record = unsafe { record_of(look as *const u8) } as usize;
        let Some(token) = mem::u64(record + 0x3d8).filter(|_| record >= 0x1_0000) else {
            say(format_args!("  the outfit record of {what} was not found: it shows when the game next dresses them"));
            return false;
        };
        let blocks = [[0u8; 32]; 2];
        // SAFETY: as above; the blocks are ours and empty.
        let done = unsafe { dress(player, look as *const u8, 2, token, blocks[0].as_ptr(), blocks[1].as_ptr()) };
        say(format_args!("  the game was asked to dress the ped at {player:#x} in {what}: {}", if done != 0 { "taken" } else { "refused" }));
        done != 0
    }

    /// After a change of the character or of the look, or the mod turned on: the look asked
    /// for is taken into the same 16 bytes, its files asked for, and the player dressed in it.
    fn put_on(&self) {
        if !self.wearing() {
            return;
        }
        let Some(other) = lookup(self.other.load(Relaxed)) else {
            return;
        };
        let count = self.looks.load(Relaxed).max(1);
        let asked = settings::look(self.index).min(count - 1 + extra_looks(self.index));
        let skin = if asked == count { self.base_skin(other.number, count, self.filed.load(Relaxed) as u32) } else { None };
        let index = if skin.is_some() { count } else { asked.min(count - 1) };
        let new = match skin {
            Some(made) => made,
            None => {
                let (new, under) = look_of(other.number, index);
                if under as usize != self.filed.load(Relaxed) {
                    say(format_args!("{} wears: {} has no look {index}: the look stays as it is", self.name, settings::character(self.index).name));
                    return;
                }
                new
            }
        };
        let look = self.look.load(Relaxed);
        // SAFETY: the 16 bytes of ours for this lead's look, written on the game's own thread.
        unsafe { std::ptr::copy_nonoverlapping(new.as_ptr(), look as *mut u8, 12) };
        self.skin_worn.store(skin.is_some(), Relaxed);
        // The look whose files this switch uses: the pre-loaded one if there is one
        // (take() loaded every look's files), else the lead's own buffer loaded now.
        let pre = if skin.is_some() {
            None
        } else {
            PRELOADED
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(self.index)
                .and_then(|v| v.get(index).copied())
                .filter(|&p| p != 0)
        };
        if skin.is_none() {
            match pre {
                Some(ptr) => self.note_pieces(ptr, settings::character(self.index).name),
                None => {
                    ask_files(self.number.load(Relaxed) as u32, look);
                    self.note_pieces(look, settings::character(self.index).name);
                }
            }
        }
        say(format_args!(
            "{} wears: the look is now {:02x?} ({}, look {index}{})",
            self.name,
            &new[..12],
            settings::character(self.index).name,
            if skin.is_some() { ", the base skin" } else { "" }
        ));
        // A look just made is at times not taken in the same frame: asked again for a while.
        let dressed = self.dress_player(look, if skin.is_some() { "the base skin" } else { "the other look" });
        self.skin_retry.store(if skin.is_some() && !dressed { 60 } else { 0 }, Relaxed);
    }

    /// The look whose files the worn look needs: itself, or for the base skin the character's
    /// last look (the base skin is that look with pieces left out).
    fn files_look(&self) -> usize {
        if self.skin_worn.load(Relaxed) { self.skin_files.load(Relaxed) } else { self.look.load(Relaxed) }
    }

    /// Vicki's base skin (see [`BASE_SKIN_OFF`]): her last look's pieces without the five, put
    /// together by the game's composer in a state of ours, which the look lives in until it is
    /// made again. `None`: it could not be made now.
    fn base_skin(&self, number: u32, count: usize, filed: u32) -> Option<[u8; 16]> {
        let who = settings::character(self.index).name;
        let (last, _) = look_of(number, count - 1);
        let files = match self.skin_files.load(Relaxed) {
            0 => {
                let fresh: &'static mut [u8; 16] = Box::leak(Box::new([0u8; 16]));
                self.skin_files.store(fresh.as_ptr() as usize, Relaxed);
                fresh.as_ptr() as usize
            }
            there => there,
        };
        // SAFETY: 16 bytes of ours, written on the game's own thread.
        unsafe { std::ptr::copy_nonoverlapping(last.as_ptr(), files as *mut u8, 12) };
        ask_files(self.number.load(Relaxed) as u32, files);
        let Some(whole) = look_pieces(files as u64).filter(|p| !p.is_empty()) else {
            say(format_args!("{} wears: {who}'s base skin: the pieces of look {} could not be read: not made", self.name, count - 1));
            return None;
        };
        let pieces: Pieces = whole.iter().filter(|p| !BASE_SKIN_OFF.contains(&p.0)).copied().collect();
        let c = composer();
        let mut out = Sixteen([0; 16]);
        let (place, blocks) = (Sixteen([0; 16]), [[0u8; 32]; 2]);
        let stale = self.skin_stale.swap(false, Relaxed);
        let mut made = false;
        // SAFETY: on the game's own thread, under the game's lock for its composer, with a state
        // that is ours; the routines get the arguments the game's own composer gives them (as
        // the test builds 0.5.3 to 0.5.6 did).
        unsafe {
            (c.lock)(c.the_lock);
            let mut state = self.skin_state.load(Relaxed) as u32;
            if state != 0 && stale {
                // The state of the session before is given back first.
                (c.clear)(state);
                (c.release)(state);
                state = 0;
            }
            if state == 0 {
                let (mut fresh, mut reused) = (0u32, 0u8);
                (c.alloc)(&mut fresh, &mut reused, 1);
                if fresh != 0 && fresh != u32::MAX {
                    state = fresh;
                }
                self.skin_state.store(state as usize, Relaxed);
            }
            if state != 0 {
                (c.clear)(state);
                for piece in &pieces {
                    let pair = [piece.0, piece.1];
                    (c.add)(pair.as_ptr(), state, 0, 0);
                }
                let entry = (c.entry_of)(state) as usize;
                if entry >= 0x1_0000 && mem::u32(entry + 4).is_some() {
                    if mem::u32(entry + 4) == Some(0) {
                        ((entry + 4) as *mut u32).write_unaligned(filed ^ 0x5a5a_0015);
                    }
                    (c.recompute)(entry as u64);
                    (c.make)(out.0.as_mut_ptr(), entry as u64, 1, place.0.as_ptr(), blocks[0].as_ptr(), blocks[1].as_ptr());
                    made = out.0[..8] != [0u8; 8];
                }
            }
            (c.unlock)(c.the_lock);
        }
        say(format_args!(
            "{} wears: {who}'s base skin: look {} has {} pieces, {} left out, {} put together: {}",
            self.name,
            count - 1,
            whole.len(),
            whole.len() - pieces.len(),
            pieces.len(),
            if made { format!("the look made is {:02x?}", &out.0[..12]) } else { "no look came of it".to_string() }
        ));
        if !made {
            return None;
        }
        if let Ok(mut held) = self.wearing_pieces.lock() {
            *held = pieces;
        }
        self.skin_made.store(true, Relaxed);
        Some(out.0)
    }

    /// In a new session the base skin's look is gone with the session before: made again at
    /// the first request to dress or build a ped, into the same 16 bytes.
    fn skin_again(&self) {
        if !self.skin_worn.load(Relaxed) || self.skin_made.load(Relaxed) {
            return;
        }
        let key = settings::character(self.index).key;
        if key == 0 || settings::restore() || self.other.load(Relaxed) != key || self.status.load(Relaxed) != READY {
            return;
        }
        let (Some(other), look) = (lookup(key), self.look.load(Relaxed)) else {
            return;
        };
        // Tried once a session: if it cannot be made, the look of the session before stays in
        // the 16 bytes and the guard decides.
        self.skin_made.store(true, Relaxed);
        if let Some(made) = self.base_skin(other.number, self.looks.load(Relaxed).max(1), self.filed.load(Relaxed) as u32) {
            // SAFETY: the 16 bytes of ours for this lead's look, written on the game's own thread.
            unsafe { std::ptr::copy_nonoverlapping(made.as_ptr(), look as *mut u8, 12) };
        }
    }

    /// The lead as the game has them again, at once: dressed in their own default look.
    /// 0.10.6: if their own model has not streamed in yet, wait for it (`Waiting::OwnModel`)
    /// and restore the look when it has; if the player ped is not ready, `dress_player`
    /// waits for it. So revoking a redirect never leaves the lead in the other character's
    /// look because a ped was missing at the instant of the revoke.
    fn take_off(&self) {
        if !self.known() || self.own_look.load(Relaxed) == 0 {
            self.wait_for(Waiting::OwnModel, 0, 0, format!("{}'s own model to stream in (to restore their own default look)", self.name));
            return;
        }
        let own = self.own_look.load(Relaxed);
        ask_files(self.number.load(Relaxed) as u32, own);
        self.dress_player(own, "their own default look");
    }

    /// Has the game load the look's files for the lead's model if this session has not yet.
    fn files_this_session(&self, look: u64) {
        if self.loaded.swap(true, Relaxed) || look == 0 {
            return;
        }
        let files = if look as usize == self.look.load(Relaxed) { self.files_look() } else { look as usize };
        ask_files(self.number.load(Relaxed) as u32, files);
        say(format_args!("{} wears: a new session: the look's files were asked for again", self.name));
    }

    /// The look to put on in place of `appearance`, if any. `ped` is the ped being dressed.
    fn worn(&self, appearance: u64, ped: u64) -> Option<u64> {
        self.worn_under(appearance, settings::wardrobe(self.index), ped)
    }

    /// `worn` for a ped being built: the story garments are merged there too (0.10.3: the
    /// story's costume arrives at a build before the ped is dressed; without the merge the ped
    /// was built in the look picked in F5 and the cutscene showed the old clothes).
    fn worn_built(&self, appearance: u64) -> Option<u64> {
        self.worn_under(appearance, settings::wardrobe(self.index), 0)
    }

    /// `worn` with the wardrobe as `mode`, for what `asked` says; `ped` is the ped being
    /// dressed (0 at a build).
    ///
    /// 0.10.10: while the lead wears Vicki, the game's own outfit is let through as it is
    /// (`None`) and the person pass fixes Vicki's person categories on the live ped afterwards.
    /// Only the wardrobe OFF still puts the look picked in F5 in its place (as before), and
    /// the way back keeps its rule for outfits with no body of Lucia's.
    fn worn_under(&self, appearance: u64, mode: Wardrobe, _ped: u64) -> Option<u64> {
        if appearance < 0x1_0000 {
            return None;
        }
        let filed = mem::u32(appearance as usize + 4)?;
        let composed = mem::u8(appearance as usize + 8).is_some_and(|k| k & 0xf == 3);
        if !self.wearing() {
            // The way back. Lucia's: a composed outfit that holds none of her own body (made
            // while she wore another character) is replaced by her own default look.
            //
            // Only once the lead has played as someone else (`settings::swapped`). Until then
            // nothing is read and nothing replaced: the game also makes outfits of Lucia's own
            // with only her head in them (20 of the 39 pieces of the whole one in the report of
            // 2026-12-06), and those hold none of the body parts either. And never one whose
            // pieces are all part of an outfit of hers seen this session with her body in it.
            //
            // Jason's (since alpha 1.4): he had none, and a save made while he played as Raul,
            // loaded with Jason as himself, showed him invisible (2026-12-06: the outfit on
            // record no longer fits him). There is no list of his body parts, so the outfit is
            // weighed against his own default look.
            let own = self.own_look.load(Relaxed) as u64;
            if !composed || own == 0 || !settings::swapped(self.index) {
                return None;
            }
            let pieces = look_pieces(appearance)?;
            if self.index == 0 {
                if lucias_body(&pieces) || part_of_hers(&pieces) {
                    return None;
                }
                return Some(own);
            }
            // Seen 2026-12-06 on the save itself: the outfit the game puts together for Jason
            // as himself after he played as Raul holds 13 pieces, 7 of the 37 of his own default
            // look: his hair and clothes with no body under them. The same guard as for a worn
            // look: under two thirds of his own look's pieces, and his own default look is put
            // on in its place.
            let whole = look_pieces(own)?;
            let held = whole.iter().filter(|p| pieces.contains(p)).count();
            let bodiless = !whole.is_empty() && held * 3 < whole.len() * 2;
            let id = mem::u32(appearance as usize).unwrap_or(0);
            if let Ok(mut said) = GUARDED.lock() {
                if !said.contains(&(id, filed)) && said.len() < 4096 {
                    said.push((id, filed));
                    say(format_args!(
                        "{} wears: the game's outfit id {id:#010x} filed {filed:#010x} ({} pieces) holds {held} of his own default look's {}: {}",
                        self.name,
                        pieces.len(),
                        whole.len(),
                        if bodiless { "no body in it, his own default look is put on in its place" } else { "left as it is" }
                    ));
                }
            }
            return bodiless.then_some(own);
        }
        // The worn look itself, asked for again (the game copies a ped's look to another ped,
        // and the base skin is a composed look of our own): never replaced.
        let ours = self.look.load(Relaxed);
        if ours != 0 && mem::u64(appearance as usize).is_some() && mem::u64(appearance as usize) == mem::u64(ours) {
            return None;
        }
        // A look of kind 1 is one piece the game adds on top of what the ped wears, not an
        // outfit: its id and filed hash are the piece's component and variant. It is left to
        // the game.
        if mem::u8(appearance as usize + 8).is_some_and(|k| k & 0xf == 1) {
            let id = mem::u32(appearance as usize).unwrap_or(0);
            if let Ok(mut said) = GUARDED.lock() {
                if !said.contains(&(id, filed)) && said.len() < 4096 {
                    said.push((id, filed));
                    say(format_args!("{} wears: a piece the game adds by itself ({id:08x}:{filed:08x}, a look of kind 1) is left to the game", self.name));
                }
            }
            return None;
        }
        // 0.10.10: every other outfit of the game's goes on as it is; the person pass queued
        // by the dress/build hooks fixes Vicki's person categories on the ped afterwards.
        // Only the wardrobe OFF still puts the look picked in F5 in its place.
        if mode == Wardrobe::Off {
            return (filed as usize != self.filed.load(Relaxed)).then(|| self.look.load(Relaxed) as u64);
        }
        None
    }

    /// 0.10.10: queues the person pass for the ped the game just dressed in an outfit of its
    /// own (`ped` its address, or 0: the local player, resolved when the pass runs).
    fn queue_person(&self, ped: u64, appearance: u64, from: u64) {
        if !settings::story_garments() || settings::character(self.index).key != VICKI_KEY || settings::restore() {
            return;
        }
        let (id, filed) = (mem::u32(appearance as usize).unwrap_or(0), mem::u32(appearance as usize + 4).unwrap_or(0));
        let kind = mem::u8(appearance as usize + 8).unwrap_or(0) & 0xf;
        let now = std::time::Instant::now();
        if kind == 1 && id != 0 {
            // 0.10.13: the pass's own `DirectEquipItem` comes back through the dress hook as a
            // kind-1 request from outside the game. It is not a player choice: treating it as
            // one used to reset the choice deadline and, worse, adopt the hair we had just
            // re-added as if the player had chosen it.
            if from >= 0x1000_0000 {
                return;
            }
            // A single piece the game put on (barber, Kerosene's catalog, a wardrobe piece):
            // the player's choice, adopted by the pass. Kept with the time of the request so a
            // choice the game failed to land can be put on by the pass itself.
            if let Ok(mut q) = self.person_choices.lock() {
                if q.len() >= 32 {
                    q.remove(0);
                }
                if !q.iter().any(|c| c.item == id) {
                    q.push(Choice { item: id });
                }
            }
            if let Ok(mut d) = self.choices_deadline.lock() {
                *d = Some(now + std::time::Duration::from_millis(2500));
            }
        } else {
            // A composed look the game applies piece by piece (kind 3): pending single-piece
            // choices are the game's own look application, not the player's.
            if let Ok(mut q) = self.person_choices.lock() {
                q.clear();
            }
        }
        let Ok(mut slot) = self.reconcile.lock() else { return };
        if let Some(old) = slot.as_ref() {
            if old.id == id && old.filed == filed && old.ped == ped && now.saturating_duration_since(old.started) < std::time::Duration::from_millis(200) {
                return;
            }
        }
        *slot = Some(Reconcile {
            ped,
            id,
            filed,
            kind,
            started: now,
            // A composed look (kind 3) is applied piece by piece. The pass waits for a
            // quiet moment in the ped's live list (see `last_change`) before it touches
            // the ped: adding Vicki's hair in the middle of that burst is what left a
            // half-applied hairstyle on the ped.
            next: now + std::time::Duration::from_millis(if kind == 3 { 150 } else { 350 }),
            stage: 0,
            tries: 0,
            asked: now.checked_sub(std::time::Duration::from_millis(500)).unwrap_or(now),
        });
        drop(slot);
        if PERSON_SAID.fetch_add(1, Relaxed) < 4000 {
            say(format_args!(
                "{} wears: person pass: outfit id {id:#010x} filed {filed:#010x} kind {kind} queued for ped {}",
                self.name,
                if ped >= 0x1_0000 { format!("{ped:#x}") } else { "the local player".to_string() }
            ));
        }
    }


    /// character's own model, skeleton and all, where otherwise the lead keeps their own model
    /// and wears the character's look. Asked for the other kind (a man for Lucia, a woman for
    /// Jason): on the lead's own skeleton such a look has stretched hands (2026-12-07). What it
    /// costs is not known yet; expected: the game's wardrobe does not fit (every outfit it
    /// puts together is replaced by the look picked), and what the game does by the lead's
    /// model may not happen. Takes effect when the ped is next built (a load). No side effects.
    fn body_theirs(&self) -> bool {
        let key = settings::character(self.index).key;
        settings::body_theirs(self.index)
            && key != 0
            // Never the other lead's model: a ped of it is that lead's.
            && !settings::LEAD_KEYS.contains(&key)
            && !settings::restore()
            && self.other.load(Relaxed) == key
            && self.status.load(Relaxed) == READY
            && self.other_number.load(Relaxed) != NO_MODEL as usize
    }

    /// "Body: theirs": the look to put on a ped of the character's model in place of
    /// `appearance`: the look picked, unless what is asked for is that look, one of the
    /// character's own ordinary looks (the game's own ped of that character keeps its looks),
    /// or a single piece the game adds.
    fn body_worn(&self, appearance: u64) -> Option<u64> {
        let look = self.look.load(Relaxed) as u64;
        if look == 0 || appearance < 0x1_0000 {
            return None;
        }
        if mem::u64(appearance as usize) == mem::u64(look as usize) {
            return None;
        }
        let kind = mem::u8(appearance as usize + 8)? & 0xf;
        let filed = mem::u32(appearance as usize + 4)?;
        if kind == 1 || (kind == 4 && filed as usize == self.filed.load(Relaxed)) {
            return None;
        }
        // Test 26 (2026-12-09): a story script that re-dresses the lead over and over (the pendant
        // loop) made the lead flicker with Body: Theirs, with the wardrobe on or off: this path
        // replaced every outfit. Now as on the lead's own body: with the wardrobe on, the game's
        // composed outfits go on; with it off, an outfit the game composed that already is the
        // picked look piece for piece (what test 18's fit at the merge makes of it) is left alone.
        // Test 29: the wardrobe setting is not followed here any more: the game's own wardrobe
        // outfits are made of the lead's clothing, which does not fit another model (the user saw
        // Jason on Raul's body invisible with the wardrobe on, 2026-12-09). On a character's own
        // body the lead always wears the character's outfits; only the no-flicker rule stays.
        if kind == 3 {
            if let Some(pieces) = look_pieces(appearance) {
                let (held, of) = self.of_worn(&pieces);
                if of > 0 && held == of && pieces.len() == of {
                    return None;
                }
            }
        }
        Some(look)
    }

    /// "Body: theirs": has the game load the look's files for the character's own model, once
    /// a session.
    fn body_files(&self) {
        if self.body_asked.swap(true, Relaxed) {
            return;
        }
        ask_files(self.other_number.load(Relaxed) as u32, self.files_look());
        say(format_args!(
            "{} wears: body: theirs (experimental): the look's files were asked for, for {}'s own model {}",
            self.name,
            settings::character(self.index).name,
            self.other_number.load(Relaxed)
        ));
    }
    /// "Swap places" (alpha 1.3): whether peds of the character this lead plays as are to be
    /// shown as the lead. No side effects: the character is taken elsewhere. Seen working on
    /// 2026-12-06 for Vicki (chapter 2) and Mandy (chapter 1), also while Jason was played:
    /// the game built and dressed the character's ped in one of its ordinary looks, and with
    /// the lead's own default look in its place the ped showed as Lucia.
    fn played(&self) -> bool {
        let key = settings::character(self.index).key;
        settings::swap_places() && !settings::body_theirs(self.index) && key != 0 && !settings::restore() && self.other.load(Relaxed) == key && self.status.load(Relaxed) == READY
    }

    /// "Swap places": the look to put on a ped of the character this lead plays as, in place of
    /// `appearance`: the lead's own default look. Only one of a model's ordinary looks (kind 4)
    /// is replaced, and never the lead's own look again; an outfit the game composed (kind 3)
    /// and a single piece it adds (kind 1) are left as they are.
    fn stand_in(&self, appearance: u64) -> Option<u64> {
        let own = self.own_look.load(Relaxed) as u64;
        if own == 0 || appearance < 0x1_0000 {
            return None;
        }
        if mem::u8(appearance as usize + 8)? & 0xf != 4 || mem::u32(appearance as usize + 4)? == mem::u32(own as usize + 4)? {
            return None;
        }
        Some(own)
    }

    /// "Swap places": has the game load the lead's own look's files for the character's model,
    /// once a session.
    fn stand_in_files(&self) {
        let (number, own) = (self.other_number.load(Relaxed), self.own_look.load(Relaxed));
        if number == NO_MODEL as usize || own == 0 || self.stand_in_asked.swap(true, Relaxed) {
            return;
        }
        ask_files(number as u32, own);
        say(format_args!(
            "swap places: {}'s own look's files were asked for, for {}'s model {number}",
            self.name,
            settings::character(self.index).name
        ));
    }

    /// How many pieces of the look the lead wears `pieces` holds, and how many that look has.
    fn of_worn(&self, pieces: &[(u32, u32)]) -> (usize, usize) {
        match self.wearing_pieces.lock() {
            Ok(worn) => (worn.iter().filter(|p| pieces.contains(p)).count(), worn.len()),
            Err(_) => (0, 0),
        }
    }

    /// Reads the pieces of the look the lead now wears, for the guard, and writes them down.
    fn note_pieces(&self, look: usize, _who: &str) {
        let pieces = look_pieces(look as u64).unwrap_or_default();
        if let Ok(mut held) = self.wearing_pieces.lock() {
            *held = pieces;
        }
    }
}
/// The lead whose model record is `record`, if the game's map has that lead yet.
fn lead_of_record(record: u64) -> Option<&'static Lead> {
    LEADS.iter().find(|l| l.known() && l.record.load(Relaxed) as u64 == record)
}

static PLACES_SAID: AtomicU64 = AtomicU64::new(0);

/// "Swap places": a ped of the character a lead plays as is dressed (`ped` its address) or built
/// (`ped` 0): the appearance in `rdx` is replaced by the lead's own default look where
/// [`Lead::stand_in`] says so. Every request is written down, the first 3000 of a run.
fn swap_in(lead: &Lead, regs: &mut Regs, what: &str, ped: u64) {
    let appearance = regs.rdx;
    let stand_in = lead.stand_in(appearance);
    if stand_in.is_some() {
        lead.stand_in_files();
    }
    if PLACES_SAID.fetch_add(1, Relaxed) < 3000 {
        let who = settings::character(lead.index).name;
        if appearance < 0x1_0000 {
            say(format_args!("swap places: a ped of {who}'s model is {what} with no look given: left as it is (ped {ped:#x})"));
        } else {
            say(format_args!(
                "swap places: a ped of {who}'s model is {what} {} (look id {:#010x} filed {:#010x} kind {:#010x}; ped {ped:#x}; asked from game+{:#x})",
                if stand_in.is_some() { format!("as {}, in {}'s own default look", lead.name, lead.name) } else { "in a look left as it is".to_string() },
                mem::u32(appearance as usize).unwrap_or(0),
                mem::u32(appearance as usize + 4).unwrap_or(0),
                mem::u32(appearance as usize + 8).unwrap_or(0),
                regs.ret.wrapping_sub(BASE.load(Relaxed) as u64)
            ));
        }
    }
    if let Some(own) = stand_in {
        regs.rdx = own;
    }
}

/// Whether `pieces` hold one of Lucia's own body parts.
fn lucias_body(pieces: &[(u32, u32)]) -> bool {
    pieces.iter().any(|(component, _)| LUCIA_BODY.contains(component))
}

/// Whether every one of `pieces` is in a look read recently that holds Lucia's own body:
/// a part of her own outfit (her head alone, for one), not an outfit made as someone else.
fn part_of_hers(pieces: &[(u32, u32)]) -> bool {
    let Ok(seen) = PIECES_SEEN.lock() else {
        return false;
    };
    seen.iter().any(|(_, whole)| whole.as_ref().is_some_and(|w| lucias_body(w) && pieces.iter().all(|p| w.contains(p))))
}

/// A look's pieces as text for the log: `component:wardrobe` in hex.
fn shown(pieces: &[(u32, u32)]) -> String {
    pieces.iter().map(|(c, w)| format!("{c:08x}:{w:08x}")).collect::<Vec<_>>().join(" ")
}

/// The pieces of the look at `asked` ({component, wardrobe} pairs), opened with the game's own
/// composer under its lock: a state of our own, emptied, the look added, its entry read (the
/// count at `+0x4c`, the pairs behind `+0x50`), the state emptied and given back. Kept for the
/// session by look id and filed hash, and written to the log the first time. `None`: the look
/// could not be read.
fn look_pieces(asked: u64) -> Option<Pieces> {
    let (Some(id), Some(filed)) = (mem::u32(asked as usize), mem::u32(asked as usize + 4)) else {
        return None;
    };
    if let Ok(mut seen) = PIECES_SEEN.lock() {
        if let Some(pos) = seen.iter().position(|s| s.0 == (id, filed)) {
            // Read again: to the front (the most recently read), so the oldest falls out first.
            let entry = seen.swap_remove(pos);
            let pieces = entry.1.clone();
            seen.insert(0, entry);
            return pieces;
        }
    }
    type Alloc = unsafe extern "C" fn(*mut u32, *mut u8, u8);
    type OnState = unsafe extern "C" fn(u32);
    type AddLook = unsafe extern "C" fn(u32, *const u8, u8, u32) -> u8;
    type Get = unsafe extern "C" fn(u32) -> u64;
    type Lock = unsafe extern "C" fn(usize);
    // SAFETY: the game's routines (see playermodel.rs), with the arguments read for them.
    let (alloc, release, clear, add_look, get, lock, unlock): (Alloc, OnState, OnState, AddLook, Get, Lock, Lock) = unsafe {
        (
            std::mem::transmute(at(0x01ad_8d40)),
            std::mem::transmute(at(0x01ad_8a70)),
            std::mem::transmute(at(0x0277_50b0)),
            std::mem::transmute(at(0x0277_5560)),
            std::mem::transmute(at(0x0277_2490)),
            std::mem::transmute(at(0x0000_4b40)),
            std::mem::transmute(at(0x04d9_dab0)),
        )
    };
    let the_lock = at(0x0789_5ab8);
    let (mut state, mut reused) = (0u32, 0u8);
    let mut pieces: Option<Pieces> = None;
    // SAFETY: on the game's own thread, at a request to dress a lead; the lock is taken and
    // left as the game's composing routine does, and the state is ours until given back.
    unsafe {
        lock(the_lock);
        alloc(&mut state, &mut reused, 1);
        if state != 0 && state != u32::MAX {
            clear(state);
            add_look(state, asked as *const u8, 0, 0);
            let entry = get(state) as usize;
            if entry >= 0x1_0000 {
                if let (Some(count), Some(pairs)) = (mem::u32(entry + 0x4c).filter(|n| *n <= 128), mem::u64(entry + 0x50)) {
                    pieces = (0..count as usize)
                        .map(|i| Some((mem::u32(pairs as usize + i * 8)?, mem::u32(pairs as usize + i * 8 + 4)?)))
                        .collect();
                }
            }
            clear(state);
            release(state);
        }
        unlock(the_lock);
    }
    say(format_args!(
        "pieces of look id {id:#010x} filed {filed:#010x} kind {:#010x}: {}",
        mem::u32(asked as usize + 8).unwrap_or(0),
        match &pieces {
            Some(p) => format!("{} (Lucia's own body among them: {}): {}", p.len(), lucias_body(p), shown(p)),
            None => "could not be read".to_string(),
        }
    ));
    if let Ok(mut seen) = PIECES_SEEN.lock() {
        if seen.len() >= PIECES_SEEN_MAX {
            seen.pop();
        }
        seen.insert(0, ((id, filed), pieces.clone()));
    }
    pieces
}
/// The game's composer, as the base skin calls it (addresses read on 2026-12-02 and 03; the
/// test builds 0.5.3 to 0.5.6 made looks with it): a state is given (`alloc`) and given back
/// (`release`), emptied (`clear`), has one piece added (`add`); its entry (`entry_of`: the
/// look's 12 bytes at `+0`, the count of pieces at `+0x4c`, the pairs behind `+0x50`) is
/// recomputed (`recompute`) and made into a look (`make`). All under the game's lock for it.
struct Composer {
    alloc: unsafe extern "C" fn(*mut u32, *mut u8, u8),
    release: unsafe extern "C" fn(u32),
    clear: unsafe extern "C" fn(u32),
    add: unsafe extern "C" fn(*const u32, u32, u8, u8) -> u8,
    entry_of: unsafe extern "C" fn(u32) -> u64,
    recompute: unsafe extern "C" fn(u64),
    make: unsafe extern "C" fn(*mut u8, u64, u8, *const u8, *const u8, *const u8),
    lock: unsafe extern "C" fn(usize),
    unlock: unsafe extern "C" fn(usize),
    the_lock: usize,
}

fn composer() -> Composer {
    // SAFETY: the game's routines named above, each with the signature read for it.
    unsafe {
        Composer {
            alloc: std::mem::transmute(at(0x01ad_8d40)),
            release: std::mem::transmute(at(0x01ad_8a70)),
            clear: std::mem::transmute(at(0x0277_50b0)),
            add: std::mem::transmute(at(0x01d8_e120)),
            entry_of: std::mem::transmute(at(0x0277_2490)),
            recompute: std::mem::transmute(at(0x0277_43b0)),
            make: std::mem::transmute(at(0x007a_0e80)),
            lock: std::mem::transmute(at(0x0000_4b40)),
            unlock: std::mem::transmute(at(0x04d9_dab0)),
            the_lock: at(0x0789_5ab8),
        }
    }
}

#[repr(C, align(16))]
struct Sixteen([u8; 16]);

fn wears_said(lead: &Lead, what: &str, appearance: u64, ped: u64, asker: u64) {
    let n = WEARS_SAID.fetch_add(1, Relaxed);
    if n >= 20_000 {
        return;
    }
    say(format_args!(
        "{} wears: {what} (look id {:#010x} filed {:#010x} kind {:#010x}; ped {ped:#x}; asked from game+{:#x}; time {})",
        lead.name,
        mem::u32(appearance as usize).unwrap_or(0),
        mem::u32(appearance as usize + 4).unwrap_or(0),
        mem::u32(appearance as usize + 8).unwrap_or(0),
        asker.wrapping_sub(BASE.load(Relaxed) as u64),
        n + 1
    ));
}

/// The characters the leads wear are taken, and their looks' files asked for, at the first
/// request to dress or build ANY ped, not only one of a lead's own model. The built-in mod and
/// alpha 4.0 did so (their `wears_ready` ran before the ped was looked at); 0.5.0 to alpha 1.0
/// took a character when the lead's own ped was first built, and the game then put the save's
/// outfit together half a second later from a look not loaded yet: 13, then 20 of Vicki's 35
/// pieces, no body, the wardrobe's things lost (own tests of 2026-12-05: the same save gave 37
/// pieces under the built-in mod and alpha 4.0, 22 under alpha 1.0).
fn ready_early() {
    if settings::restore() {
        return;
    }
    for lead in &LEADS {
        let key = settings::character(lead.index).key;
        if key != 0 && lead.other.load(Relaxed) != key {
            if lead.known() && lookup(key).is_some() {
                let _ = lead.wearing();
            } else {
                // 0.10.6: bounded wait instead of giving the character up for good.
                let what = if !lead.known() {
                    format!("{}'s own model to stream in", lead.name)
                } else {
                    format!("{}'s model to be in the game's map", settings::character(lead.index).name)
                };
                lead.wait_for(Waiting::Model, 0, 0, what);
            }
        }
        lead.skin_again();
    }
}

/// Entry of the routine that dresses a ped that exists: `rcx` the ped, `rdx` the appearance.
unsafe extern "C" fn outfit_entered(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    if regs.rcx < 0x1_0000 {
        return;
    }
    ready_early();
    let record = mem::u64(regs.rcx as usize + 0x20);
    let Some(lead) = record.and_then(lead_of_record) else {
        // "Body: theirs": a ped of the character's own model, which the lead is built from.
        if let Some(lead) = record.and_then(|r| LEADS.iter().find(|l| l.body_theirs() && r != 0 && l.other_record.load(Relaxed) as u64 == r)) {
            lead.note_ped(regs.rcx);
            if let Some(look) = lead.body_worn(regs.rdx) {
                lead.body_files();
                wears_said(lead, "body: theirs: dressed in the look picked", regs.rdx, regs.rcx, regs.ret);
                regs.rdx = look;
            }
            return;
        }
        // "Swap places": a ped of the character a lead plays as.
        if let Some(lead) = record.and_then(|r| LEADS.iter().find(|l| l.played() && r != 0 && l.other_record.load(Relaxed) as u64 == r)) {
            let ped = regs.rcx;
            swap_in(lead, regs, "dressed", ped);
        }
        return;
    };
    lead.note_ped(regs.rcx);
    lead.note_hook_ped(regs.rcx);
    let wearing = lead.wearing();
    match lead.worn(regs.rdx, regs.rcx) {
        Some(look) => {
            lead.files_this_session(look);
            wears_said(lead, if wearing { "dressed in the other look" } else { "dressed in their own default look" }, regs.rdx, regs.rcx, regs.ret);
            regs.rdx = look;
        }
        None if wearing => {
            if settings::story_garments() {
                lead.queue_person(regs.rcx, regs.rdx, regs.ret.wrapping_sub(BASE.load(Relaxed) as u64));
            }
            wears_said(lead, "dressed in an outfit left as it is (the person pass runs next)", regs.rdx, regs.rcx, regs.ret);
        }
        None => {}
    }
}

/// TEST 22 (2026-12-08), "body: theirs" with the lead's own identity and a choice of moves.
/// A lead built from a character's own model had no voice or subtitles, no punches or kicks
/// and an odd health bar (the user, 2026-12-07). A lead tried here, from notes the user was
/// given by someone building on this mod (not yet seen in a run of ours): the game reads two
/// words of a model's record only while it builds a ped of it, `+0x174` (who this is: the hash
/// of `player_lucia` / `player_jason` for a lead; it is also the key the game files a lead's
/// outfits under) and `+0x25c` (the brawling style). So, just before the game builds the lead
/// from the character's model, the lead's own identity and the moves chosen (the lead's own,
/// the other lead's, or the character's) are written into the character's record, and the
/// character's own two words are put back a few seconds later (`body_give_back`, from the
/// mod's own thread), so the game's own peds of that character stay as they were.
const RECORD_IDENTITY: usize = 0x174;
const RECORD_BRAWL: usize = 0x25c;
/// The identity each lead's own record must hold: checked before anything is written.
const LEAD_IDENTITY: [u32; 2] = [0xd058_819f, 0x072b_3ff4];
/// Test 24: was 3 s. The user saw (2026-12-09) the lead switched TO after a load come up with a red
/// health bar and no voice, while the lead played at the load was right: the game reads the record
/// again when a lead becomes the player, long after 3 s. So the words stay lent while the lead is
/// built from that model; they go back when the lead is built otherwise (`build_entered`).
const LENT_FOR: std::time::Duration = std::time::Duration::from_secs(60 * 60 * 24 * 365);

/// A character's record with a lead's words in it: the record, the character's own two words
/// (to be put back), and when they were replaced.
struct Lent {
    record: usize,
    identity: u32,
    brawl: u32,
    /// Test 25: the further words lent (`lend_extra` in the ini): each offset with the
    /// character's own word, to be put back.
    extra: Vec<(usize, u32)>,
    when: std::time::Instant,
}

/// Puts back everything `l` lent.
fn give_back_words(l: &Lent) -> bool {
    let mut done = mem::write_u32(l.record + RECORD_IDENTITY, l.identity) && mem::write_u32(l.record + RECORD_BRAWL, l.brawl);
    for (off, v) in &l.extra {
        done &= mem::write_u32(l.record + off, *v);
    }
    done
}

/// Per lead: what that lead has lent to a character's record and not yet taken back.
static LENT: Mutex<[Option<Lent>; 2]> = Mutex::new([None, None]);

/// The lead is about to be built from the character's own model: see above.
fn body_lend(lead: &Lead) {
    let (own, other) = (lead.record.load(Relaxed), lead.other_record.load(Relaxed));
    if own < 0x1_0000 || other < 0x1_0000 || own == other {
        return;
    }
    let Ok(mut lent) = LENT.lock() else { return };
    // What this lead lent before goes back first (a load right after a load).
    if let Some(l) = lent[lead.index].take() {
        give_back_words(&l);
    }
    let (Some(own_identity), Some(own_brawl)) = (mem::u32(own + RECORD_IDENTITY), mem::u32(own + RECORD_BRAWL)) else { return };
    // The character's own words: as the other lead kept them, if that lead has lent to the same
    // record and not taken back yet; else as they stand.
    let kept = lent[1 - lead.index].as_ref().filter(|l| l.record == other).map(|l| (l.identity, l.brawl));
    let Some((their_identity, their_brawl)) = kept.or_else(|| Some((mem::u32(other + RECORD_IDENTITY)?, mem::u32(other + RECORD_BRAWL)?))) else { return };
    if own_identity != LEAD_IDENTITY[lead.index] {
        say(format_args!(
            "{}: body: theirs: nothing lent: the lead's record holds {own_identity:08x} at +0x174, not {:08x} (another game build?)",
            lead.name,
            LEAD_IDENTITY[lead.index]
        ));
        return;
    }
    let (brawl, whose) = match settings::moves(lead.index) {
        1 => match Some(LEADS[1 - lead.index].record.load(Relaxed)).filter(|r| *r >= 0x1_0000).and_then(|r| mem::u32(r + RECORD_BRAWL)) {
            Some(b) => (b, "the other lead's"),
            None => (own_brawl, "the lead's own (the other lead's model is not known yet)"),
        },
        2 => (their_brawl, "the character's own"),
        _ => (own_brawl, "the lead's own"),
    };
    // RESEARCH (test 23): where the lead's record and the character's differ, before anything
    // is written: the words an ordinary character's model does not share with a lead's.
    let differ: Vec<String> = (0..0x2a0)
        .step_by(4)
        .filter_map(|off| {
            let (a, b) = (mem::u32(own + off)?, mem::u32(other + off)?);
            (a != b).then(|| format!("+{off:#x} {a:08x}/{b:08x}"))
        })
        .collect();
    let _ = differ;
    let done = mem::write_u32(other + RECORD_IDENTITY, own_identity) && mem::write_u32(other + RECORD_BRAWL, brawl);
    say(format_args!(
        "{}: body: theirs: the character's record gets the lead's identity {own_identity:08x} (was {their_identity:08x}) and the moves {brawl:08x}, {whose} (was {their_brawl:08x}; the lead's own {own_brawl:08x}): {}",
        lead.name,
        if done { "written, kept while the lead is built from that model" } else { "COULD NOT BE WRITTEN" }
    ));
    // TEST 25: the further words the ini names (`lend_extra`), from the lead's record too.
    let other_kept: Vec<(usize, u32)> = lent[1 - lead.index].as_ref().filter(|l| l.record == other).map(|l| l.extra.clone()).unwrap_or_default();
    let mut extra = Vec::new();
    let mut said = Vec::new();
    for off in settings::lend_extra() {
        if off == RECORD_IDENTITY || off == RECORD_BRAWL || off >= 0x2a0 || off % 4 != 0 {
            continue;
        }
        let Some(mine) = mem::u32(own + off) else { continue };
        let theirs = other_kept.iter().find(|e| e.0 == off).map(|e| e.1).or_else(|| mem::u32(other + off));
        let Some(theirs) = theirs else { continue };
        if mem::write_u32(other + off, mine) {
            extra.push((off, theirs));
            said.push(format!("+{off:#x} {theirs:08x}->{mine:08x}"));
        }
    }
    say(format_args!("{}: body: theirs: test 25: {} further words lent: {}", lead.name, said.len(), if said.is_empty() { "none (lend_extra is empty)".to_string() } else { said.join(" ") }));
    lent[lead.index] = Some(Lent { record: other, identity: their_identity, brawl: their_brawl, extra, when: std::time::Instant::now() });
}

/// Puts a character's own two words back into its record: for `lead` only, or for both;
/// with `only_due`, only what was lent `LENT_FOR` ago or longer. Touches memory and the log
/// only (it is called from the mod's own thread too, where no game routine may be run).
pub fn body_give_back(lead: Option<usize>, only_due: bool) {
    let Ok(mut lent) = LENT.lock() else { return };
    for (index, slot) in lent.iter_mut().enumerate() {
        if lead.is_some_and(|l| l != index) || !slot.as_ref().is_some_and(|l| !only_due || l.when.elapsed() >= LENT_FOR) {
            continue;
        }
        if let Some(l) = slot.take() {
            let done = give_back_words(&l);
            say(format_args!(
                "{}: body: theirs: the character's own identity {:08x}, moves {:08x} and {} further words are back in its record{}",
                LEADS[index].name,
                l.identity,
                l.brawl,
                l.extra.len(),
                if done { "" } else { " (COULD NOT BE WRITTEN)" }
            ));
        }
    }
}

/// Alpha 2.1: the Moves choice on a lead's OWN body too (Jason fighting like Lucia, and the other
/// way round, with the wardrobe still working). The lead's own record gets the chosen brawling
/// style just before the lead is built; the original is kept and written back when the choice
/// is the lead's own again or the lead is built from a character's model.
static OWN_MOVES: Mutex<[Option<u32>; 2]> = Mutex::new([None, None]);

fn own_moves(lead: &Lead, active: bool) {
    let own = lead.record.load(Relaxed);
    if own < 0x1_0000 {
        return;
    }
    let Ok(mut kept) = OWN_MOVES.lock() else { return };
    let original = |i: usize, kept: &[Option<u32>; 2]| -> Option<u32> {
        kept[i].or_else(|| Some(LEADS[i].record.load(Relaxed)).filter(|r| *r >= 0x1_0000).and_then(|r| mem::u32(r + RECORD_BRAWL)))
    };
    let Some(mine) = original(lead.index, &kept) else { return };
    let want = if !active {
        mine
    } else {
        match settings::moves(lead.index) {
            1 => original(1 - lead.index, &kept).unwrap_or(mine),
            2 => Some(lead.other_record.load(Relaxed)).filter(|r| *r >= 0x1_0000 && settings::character(lead.index).key != 0).and_then(|r| mem::u32(r + RECORD_BRAWL)).unwrap_or(mine),
            _ => mine,
        }
    };
    if want == mine {
        if kept[lead.index].take().is_some() {
            mem::write_u32(own + RECORD_BRAWL, mine);
            say(format_args!("{}: moves: their own again", lead.name));
        }
        return;
    }
    kept[lead.index] = Some(mine);
    if mem::write_u32(own + RECORD_BRAWL, want) {
        say(format_args!("{}: moves: {want:08x} on their own body (their own {mine:08x})", lead.name));
    }
}

/// Entry of the routine that builds a ped dressed: `ecx` the model number, `rdx` the appearance.
unsafe extern "C" fn build_entered(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    ready_early();
    let number = (regs.rcx as u32 & NO_MODEL) as usize;
    let Some(lead) = LEADS.iter().find(|l| l.known() && l.number.load(Relaxed) == number) else {
        // "Swap places": a ped of the character a lead plays as.
        if let Some(lead) = LEADS.iter().find(|l| l.played() && number != NO_MODEL as usize && l.other_number.load(Relaxed) == number) {
            swap_in(lead, regs, "built", 0);
        }
        return;
    };
    // 0.1.2-native: the dress that follows this build is the newly built ped of this lead.
    if let Ok(mut b) = lead.build_pending.lock() {
        *b = Some(std::time::Instant::now());
    }
    let wearing = lead.wearing();
    if !(wearing && lead.body_theirs()) {
        // Built as themselves, or in a look on their own model: nothing of theirs stays lent.
        body_give_back(Some(lead.index), false);
    }
    own_moves(lead, !(wearing && lead.body_theirs()) && !settings::restore());
    if wearing && lead.body_theirs() {
        // "Body: theirs": the model's number is the character's, the look the one picked.
        let (other, look) = (lead.other_number.load(Relaxed) as u64, lead.look.load(Relaxed) as u64);
        lead.body_files();
        body_lend(lead);
        wears_said(lead, "body: theirs (experimental): built from the character's own model, in the look picked", regs.rdx, 0, regs.ret);
        regs.rcx = (regs.rcx & !u64::from(NO_MODEL)) | other;
        if look != 0 {
            regs.rdx = look;
        }
        return;
    }
    if let Some(look) = lead.worn_built(regs.rdx) {
        lead.files_this_session(look);
        wears_said(lead, if wearing { "built in the other look" } else { "built in their own default look" }, regs.rdx, 0, regs.ret);
        regs.rdx = look;
    } else if wearing && settings::story_garments() {
        lead.queue_person(0, regs.rdx, regs.ret.wrapping_sub(BASE.load(Relaxed) as u64));
        wears_said(lead, "built in an outfit left as it is (the person pass runs next)", regs.rdx, 0, regs.ret);
    }
}

/// Entry of the make-the-player routine (a session starts): the looks' files are asked for anew.
unsafe extern "C" fn create_entered(_regs: *mut Regs) {
    if IN_TICK.load(Relaxed) {
        return;
    }
    PERSON_SAID.store(0, Relaxed);
    for lead in &LEADS {
        // 0.10.6: a new session ends any pending wait and the rule before it.
        if lead.other.load(Relaxed) != 0 || lead.has_wait.load(Relaxed) {
            lead.reroute("a session starts", true);
        } else {
            lead.cancel_wait();
        }
        // 0.10.10: a pending person pass of the session before is dropped; the captured
        // person snapshot stays (the player's own hair and barber choices persist).
        if let Ok(mut slot) = lead.reconcile.lock() {
            *slot = None;
        }
        if let Ok(mut h) = lead.self_heal.lock() {
            *h = None;
        }
        // 0.10.32: the ped of the session before is not this session's player.
        if let Ok(mut p) = lead.last_ped.lock() {
            *p = None;
        }
        if let Ok(mut p) = lead.hook_ped.lock() {
            *p = None;
        }
        if let Ok(mut p) = lead.build_pending.lock() {
            *p = None;
        }
        if let Ok(mut u) = lead.unlandable.lock() {
            u.clear();
        }
        // A new session rebuilds the ped and its body from the save's physique: take the live
        // shape again instead of restoring one from the session before.
        if let Ok(mut s) = lead.shape.lock() {
            s.take();
        }
        if let Ok(mut s) = lead.shape_retry.lock() {
            s.take();
        }
        if let Ok(mut s) = lead.shape_said.lock() {
            s.take();
        }
        if let Ok(mut k) = lead.kero_rebuild_at.lock() {
            k.take();
        }
        if let Ok(mut k) = lead.key_fix_said.lock() {
            k.take();
        }
        // Asked for at once, and again when the lead's ped is built (`files_this_session`):
        // the game puts the save's outfit together from what is loaded by then.
        if lead.wearing() {
            ask_files(lead.number.load(Relaxed) as u32, lead.files_look());
            say(format_args!("{} wears: a session starts: the look's files are asked for", lead.name));
        } else if settings::swapped(lead.index) && !settings::restore() && lead.known() && lead.own_look.load(Relaxed) != 0 {
            // A lead who is themselves again after playing as someone else: their own look's
            // files, asked for as early as a worn look's are, so that the game has them when it
            // puts the save's outfit together.
            ask_files(lead.number.load(Relaxed) as u32, lead.own_look.load(Relaxed));
            say(format_args!("{} is themselves again: a session starts: their own look's files are asked for", lead.name));
        }
        lead.loaded.store(false, Relaxed);
        // The base skin's look went with the session before: made again at the first request.
        lead.skin_made.store(false, Relaxed);
        lead.skin_stale.store(true, Relaxed);
        // "Swap places": the lead's own look for the character's model, asked for at once too.
        lead.stand_in_asked.store(false, Relaxed);
        lead.body_asked.store(false, Relaxed);
        if lead.body_theirs() {
            lead.body_files();
        }
        if lead.played() {
            lead.stand_in_files();
        }
    }
    if let Ok(mut seen) = PIECES_SEEN.lock() {
        seen.clear();
    }
    if let Ok(mut said) = GUARDED.lock() {
        said.clear();
    }
}

/// 0.10.10: the person pass, in the every-frame hook. Vicki's person pieces are captured from
/// her live ped whenever it is in her own state (her brows, brow colour and lashes in place
/// and all her person categories present). A queued outfit's live MetaPed components are then
/// compared category by category with the expected pieces: wrong pieces in her categories are
/// taken off (`RemoveMetaPedItem`) and her pieces put on (`BuildItemKey` + `DirectEquipItem`);
/// the outfit's clothes, accessories, nails and piercings stay as the game left them.
fn person_pass_say(text: std::fmt::Arguments) {
    if PERSON_SAID.fetch_add(1, Relaxed) < 4000 {
        say(text);
    }
}

/// Once a second at most: what the live MetaPed list gained or lost since the last time it
/// was compared (0.10.10: the game's own pieces the person pass leaves alone, clothes and
/// accessories above all, so a change there is the game's or the player's doing).
static LIVE_CHANGE_SAY: AtomicU64 = AtomicU64::new(0);
/// 0.10.15: self-test runs are counted so a healthy "OK" line is written rarely (every 20th),
/// while a broken invariant is written every time. Keeps the shared log budget for real events.
static SELFTEST_RUNS: AtomicU64 = AtomicU64::new(0);
/// 0.1.2-native: when the person pass last ran, so time the game spent loading (the every-frame
/// hook is not called then) is left out of the pass's timeouts.
static LAST_PERSON_TICK: Mutex<Option<std::time::Instant>> = Mutex::new(None);
/// 0.1.4-native: log the Kerosene coexistence mode once per process, and rate-limit the
/// "yielding" lines so a long rebuild does not fill the log.
static KERO_SAID: AtomicBool = AtomicBool::new(false);
static KERO_DEFER_SAID: Mutex<Option<std::time::Instant>> = Mutex::new(None);
/// 0.1.4-native: log once if Modmee Character Editor is loaded (it also edits the leads' look).
static MODMEE_SAID: AtomicBool = AtomicBool::new(false);

fn person_next(lead: &Lead, next: Option<std::time::Instant>, stage: Option<u8>) {
    if let Ok(mut slot) = lead.reconcile.lock() {
        match (slot.as_mut(), next) {
            (Some(t), Some(when)) => {
                t.next = when;
                if let Some(s) = stage {
                    t.stage = s;
                }
            }
            _ => *slot = None,
        }
    }
}

/// 0.1.4-native: keeps the game's fitness appearance alive on the ped Vicki is worn on.
///
/// Working out changes two things the person table does not own: the body-shape piece
/// (`1e047664`, Modmee's `shape_slot`: "fitness is part of the live appearance") and, when the
/// game rebuilds the body, the body layers (`bodyuppers` / `bodylowers`) to the fit variant.
/// The person pass used to force Vicki's snapshot body pieces back, and an outfit re-application
/// put the look's stock default shape over a fit one, so a workout changed nothing on screen.
///
/// - a live body-layer piece that is not a stock Lucia/Jason body piece is adopted into the
///   snapshot (the snapshot's old Vicki piece is then not put back over it);
/// - the live shape piece is remembered. A new non-default shape from the game is adopted (a
///   workout rebuild); a fall back to a stock default shape while a fit shape is held is put
///   back with `DirectEquipItem`.
fn keep_fitness(lead: &Lead, now: std::time::Instant, ped: u64, live: &[crate::metaped::Comp], pairs: &[Live]) {
    let _ = pairs;
    let mut events: Vec<String> = Vec::new();
    if let Ok(mut slot) = lead.person.lock() {
        if let Some(kept) = slot.as_mut() {
            for cat in logic::BODY_CATS {
                let found: Vec<&crate::metaped::Comp> = live.iter().filter(|c| c.cat == cat).collect();
                if found.len() != 1 {
                    continue;
                }
                let c = found[0];
                if !logic::body_adoptable(c.item) {
                    continue;
                }
                let Some(k) = kept.iter_mut().find(|k| k.cat == cat) else { continue };
                if k.item == c.item {
                    // 0.2.1-tequila: do not adopt a live key for the same item. A Kerosene
                    // whole-look rebuild under Vicki's face can leave the right body item with
                    // another wardrobe's key (the mosaic skin); the snapshot must keep the
                    // known-good key so `repair_keys` can put it back.
                    continue;
                }
                let Some(key) = c.key.or_else(|| crate::metaped::build_key(ped, c.item, 0)) else { continue };
                let was = k.item;
                k.item = c.item;
                k.key = key;
                events.push(format!(
                    "{} wears: person pass: body layer {cat:08x}:{:08x} from the game kept as Vicki's fitness body (was {was:08x})",
                    lead.name, c.item
                ));
            }
        }
    }
    let shape_now = live.iter().find(|c| c.cat == logic::SHAPE_CAT).copied();
    let mut put_back: Option<KeptPiece> = None;
    if let Ok(mut held) = lead.shape.lock() {
        match (shape_now, held.as_mut()) {
            (Some(c), None) => {
                if let Some(key) = c.key.or_else(|| crate::metaped::build_key(ped, c.item, 0)) {
                    *held = Some(KeptPiece { cat: c.cat, item: c.item, key });
                    events.push(format!(
                        "{} wears: person pass: body shape 1e047664:{:08x} of ped {ped:#x} taken as the live fitness shape",
                        lead.name, c.item
                    ));
                }
            }
            (Some(c), Some(k)) => {
                if c.item == k.item {
                    // Keep the snapshot's known-good key (see above).
                } else if logic::shape_reset(c.item, k.item) {
                    // An outfit re-application put the look's stock shape over a fit one.
                    put_back = Some(*k);
                } else {
                    // A new shape from the game (a workout rebuild): the fitness appearance.
                    let key = c.key.or_else(|| crate::metaped::build_key(ped, c.item, 0)).unwrap_or(k.key);
                    let was = k.item;
                    *k = KeptPiece { cat: c.cat, item: c.item, key };
                    events.push(format!(
                        "{} wears: person pass: the game changed the body shape (fitness) to 1e047664:{:08x} (was {was:08x}): kept",
                        lead.name, c.item
                    ));
                }
            }
            (None, Some(k)) if !logic::is_default_shape(k.item) => {
                put_back = Some(*k);
            }
            _ => {}
        }
    }
    if let Some(k) = put_back {
        let retry = match lead.shape_retry.lock() {
            Ok(mut at) => match *at {
                Some(t) if now.saturating_duration_since(t) < std::time::Duration::from_millis(250) => false,
                _ => {
                    *at = Some(now);
                    true
                }
            },
            Err(_) => false,
        };
        if retry {
            if !crate::metaped::resident(&k.key) {
                crate::metaped::request(&k.key);
            }
            if crate::metaped::equip(ped, &k.key) {
                if let Ok(mut u) = lead.own_write_until.lock() {
                    *u = Some(now + std::time::Duration::from_millis(400));
                }
                let due = match lead.shape_said.lock() {
                    Ok(mut at) => match *at {
                        Some(t) if now.saturating_duration_since(t) < std::time::Duration::from_secs(2) => false,
                        _ => {
                            *at = Some(now);
                            true
                        }
                    },
                    Err(_) => false,
                };
                if due {
                    let got = shape_now.map(|c| format!("{:08x}", c.item)).unwrap_or_else(|| "none".to_string());
                    person_pass_say(format_args!(
                        "{} wears: person pass: the outfit reset the body shape to 1e047664:{got}; the fitness shape 1e047664:{:08x} put back on ped {ped:#x}",
                        lead.name, k.item
                    ));
                }
            }
        }
    }
    for text in events {
        person_pass_say(format_args!("{text}"));
    }
}

/// 0.2.1-tequila: repairs Vicki's face/body keys after a Kerosene whole-look rebuild on a ped
/// that already wore her face (the log's 17:58:38–18:01:15 `filed 0x7901081f` episode: Vicki's
/// skin turned into a mosaic until a save reload rebuilt the ped).
///
/// `person_diff` only compares (category, item), so the person pass reports "already hold
/// Vicki's person pieces" even when the right items are attached with another wardrobe's key
/// or with their textures no longer resident. Once the rebuild has landed and the ped is quiet,
/// re-equip the snapshot's known-good 12-byte keys for the pieces whose key differs (or whose
/// asset is not resident), so the game streams Vicki's own textures without a reload.
fn repair_keys(lead: &Lead, now: std::time::Instant, ped: u64, live: &[crate::metaped::Comp]) {
    let Some(rebuilt) = lead.kero_rebuild_at.lock().ok().and_then(|s| *s) else { return };
    // Bounded: never fight an outside writer for more than 12 s.
    if now.saturating_duration_since(rebuilt) > std::time::Duration::from_secs(12) {
        if let Ok(mut s) = lead.kero_rebuild_at.lock() {
            s.take();
        }
        person_pass_say(format_args!(
            "{} wears: person pass: key repair on ped {ped:#x} given up after 12 s",
            lead.name
        ));
        return;
    }
    if lead.kero_yield_until.lock().ok().and_then(|u| *u).map_or(false, |u| now < u) {
        return;
    }
    let settle_ms = settings::pass_settle_ms().max(1200);
    let quiet = lead.last_external_change.lock().ok().and_then(|u| *u)
        .map_or(true, |u| now.saturating_duration_since(u) >= std::time::Duration::from_millis(settle_ms));
    if !quiet {
        return;
    }
    if lead.own_write_until.lock().ok().and_then(|u| *u).map_or(false, |u| now < u) {
        return;
    }
    let Some(snapshot) = lead.person.lock().ok().and_then(|s| s.clone()) else {
        if let Ok(mut s) = lead.kero_rebuild_at.lock() {
            s.take();
        }
        return;
    };
    let mut wrong: Vec<KeptPiece> = Vec::new();
    for k in &snapshot {
        let found = live.iter().find(|c| c.cat == k.cat && c.item == k.item);
        let good = found.map_or(false, |c| c.key == Some(k.key)) && crate::metaped::resident(&k.key);
        if !good {
            wrong.push(*k);
        }
    }
    if let Some(k) = lead.shape.lock().ok().and_then(|s| *s) {
        let found = live.iter().find(|c| c.cat == logic::SHAPE_CAT && c.item == k.item);
        let good = found.map_or(false, |c| c.key == Some(k.key)) && crate::metaped::resident(&k.key);
        if !good {
            wrong.push(k);
        }
    }
    if wrong.is_empty() {
        if let Ok(mut s) = lead.kero_rebuild_at.lock() {
            s.take();
        }
        let due = match lead.key_fix_said.lock() {
            Ok(mut at) => match *at {
                Some(t) if now.saturating_duration_since(t) < std::time::Duration::from_secs(2) => false,
                _ => {
                    *at = Some(now);
                    true
                }
            },
            Err(_) => false,
        };
        if due {
            person_pass_say(format_args!(
                "{} wears: person pass: Vicki's face/body keys are back in place on ped {ped:#x}",
                lead.name
            ));
        }
        return;
    }
    let due = match lead.key_fix_said.lock() {
        Ok(mut at) => match *at {
            Some(t) if now.saturating_duration_since(t) < std::time::Duration::from_secs(2) => false,
            _ => {
                *at = Some(now);
                true
            }
        },
        Err(_) => false,
    };
    if due {
        person_pass_say(format_args!(
            "{} wears: person pass: Kerosene rebuilt the look under Vicki's face; {} face/body pieces have another key or no texture on ped {ped:#x}: putting Vicki's own keys back",
            lead.name,
            wrong.len()
        ));
    }
    for k in &wrong {
        if !crate::metaped::resident(&k.key) {
            crate::metaped::request(&k.key);
        }
        crate::metaped::equip(ped, &k.key);
    }
    // Space out both the requests and the equips: streaming is asynchronous, so a key that
    // could not be equipped yet is tried again on the next window rather than every frame.
    if let Ok(mut u) = lead.own_write_until.lock() {
        *u = Some(now + std::time::Duration::from_millis(400));
    }
}

/// 0.10.15: a READ-ONLY self-test of the person pass. It only reads the live MetaPed list and
/// the snapshot and writes a log line — it never equips, removes or changes the ped, so it can
/// never fight the game or Kerosene for ownership of the ped. 0.10.22: the head is not ours at
/// all (hair, hair colour, hair layers and headwear are left to the game / Kerosene), so the
/// only invariant it reports is a lost Vicki face anchor. Called at most once per `selftest_ms`.
fn person_selftest(
    lead: &Lead,
    now: std::time::Instant,
    live_now: Option<&(u64, Vec<crate::metaped::Comp>, Vec<Live>)>,
    snapshot: Option<&Vec<KeptPiece>>,
) {
    if !settings::selftest() {
        return;
    }
    let due = match lead.last_selftest.lock() {
        Ok(mut at) => match *at {
            Some(t) if now.saturating_duration_since(t) < std::time::Duration::from_millis(settings::selftest_ms()) => return,
            _ => {
                *at = Some(now);
                true
            }
        },
        Err(_) => return,
    };
    if !due {
        return;
    }
    let Some((ped, _live, pairs)) = live_now else { return };
    let vicki_face = logic::is_vicki_face(pairs);

    let mut problems: Vec<String> = Vec::new();
    if !vicki_face {
        let missing: Vec<String> = logic::ANCHORS.iter().filter(|a| !pairs.contains(a)).map(|(c, i)| format!("{c:08x}:{i:08x}")).collect();
        problems.push(format!("Vicki face anchors missing ({})", missing.join(" ")));
    }

    let snapshot_desc = match snapshot {
        None => "none".into(),
        Some(k) => format!("{} pieces", k.len()),
    };
    let state = format!(
        "ped {ped:#x}: {} live pieces, {} Vicki face, snapshot {} (head left to the game)",
        pairs.len(),
        if vicki_face { "IN" } else { "NOT IN" },
        snapshot_desc
    );
    let run = SELFTEST_RUNS.fetch_add(1, Relaxed);
    if problems.is_empty() {
        if run % 20 == 0 {
            person_pass_say(format_args!("{} wears: selftest: OK — {state}", lead.name));
        }
    } else {
        person_pass_say(format_args!("{} wears: selftest: {} — {state}", lead.name, problems.join("; ")));
    }
}

fn person_tick() {
    let now = std::time::Instant::now();
    // 0.1.4-native: when Kerosene is in the process, share the ped's MetaPed queue instead of
    // racing it. Kerosene owns the head and bones; we own Vicki's 28 face/body pieces. Both
    // call the game's `DirectEquipItem`, whose pieces land asynchronously, so a pass fired in
    // the middle of a Kerosene rebuild can leave the face/body swapped under the current
    // head/bone pose (the driving hair misalignment in `jianyi.txt`).
    let kero = crate::kerosene_coexist();
    if kero && !KERO_SAID.swap(true, Relaxed) {
        say(format_args!(
            "Kerosene coexistence active (kerosene_compat = {}): person pass yields to Kerosene's look rebuilds; head and bones stay with Kerosene",
            settings::kerosene_compat_name()
        ));
    }
    // Modmee is a general VISE character editor: it also writes the lead's face/body and its
    // own default menu key is F5 (Tequila's on-foot toggle). We do not try to yield to it —
    // two Vicki providers would fight; just say once that one provider should be used.
    if crate::modmee_present() && !MODMEE_SAID.swap(true, Relaxed) {
        say(format_args!(
            "Modmee Character Editor detected (modmee.asi): it also edits the lead's face/body; use one Vicki provider (this mod's Vicki look stays active while it is on)"
        ));
    }
    // 0.1.2-native: a loading screen or a long freeze does not count against a queued pass:
    // the every-frame hook is not called then. The pass used to time out the moment the game
    // came back: in a new game the player ped is rebuilt, the queued pass was read as due after
    // the load, its MetaPed was not ready yet, and it gave up for good before the ped was
    // readable. Shift the pass's start and due time forward by the pause.
    let gap = match LAST_PERSON_TICK.lock() {
        Ok(mut last) => {
            let gap = last.map(|t| now.saturating_duration_since(t));
            *last = Some(now);
            gap
        }
        Err(_) => None,
    };
    if let Some(gap) = gap {
        if gap > std::time::Duration::from_millis(1500) {
            for lead in &LEADS {
                if let Ok(mut slot) = lead.reconcile.lock() {
                    if let Some(t) = slot.as_mut() {
                        t.started = t.started + gap;
                        if t.next < now {
                            t.next = now;
                        }
                    }
                }
            }
        }
    }
    for lead in &LEADS {
        if settings::character(lead.index).key != VICKI_KEY || settings::restore() || !lead.wearing() {
            if let Ok(mut slot) = lead.reconcile.lock() {
                *slot = None;
            }
            if let Ok(mut q) = lead.person_choices.lock() {
                q.clear();
            }
            if let Ok(mut d) = lead.choices_deadline.lock() {
                d.take();
            }
            if let Ok(mut l) = lead.last_live.lock() {
                l.take();
            }
            if let Ok(mut at) = lead.last_change.lock() {
                at.take();
            }
            if let Ok(mut at) = lead.last_selftest.lock() {
                at.take();
            }
            if let Ok(mut h) = lead.handed.lock() {
                h.clear();
            }
            if let Ok(mut s) = lead.shape.lock() {
                s.take();
            }
            if let Ok(mut s) = lead.shape_retry.lock() {
                s.take();
            }
            if let Ok(mut s) = lead.shape_said.lock() {
                s.take();
            }
            if let Ok(mut k) = lead.kero_rebuild_at.lock() {
                k.take();
            }
            if let Ok(mut k) = lead.key_fix_said.lock() {
                k.take();
            }
            continue;
        }
        // 0.10.29: never the local-player pointer as a fallback. With the player switched to
        // Jason, `local_player` names his ped; reading it here only did extra work and let the
        // old fallback class come back. Only a ped of this lead's own model is followed.
        // 0.1.2-native: follow the ped the dress hook last dressed as this lead while it is
        // fresh and readable, before the game's cached local-player pointer. After a new game
        // the game rebuilds the player ped; the cached pointer can keep naming the old ped
        // (which still reads as a ped of the lead's model with Vicki's face), so the pass,
        // self-test and self-heal all looked at the old ped and never at the new one.
        let hook_ped = lead
            .hook_ped
            .lock()
            .ok()
            .and_then(|slot| *slot)
            .filter(|(ped, _)| lead.of_lead_model(*ped))
            .map(|(ped, _)| ped);
        let live_of = |ped: u64| -> Option<(u64, Vec<crate::metaped::Comp>, Vec<Live>)> {
            let live = crate::metaped::live(ped)?;
            let pairs: Vec<Live> = live.iter().map(|c| (c.cat, c.item)).collect();
            Some((ped, live, pairs))
        };
        // 0.1.2-native: a hook ped that is still readable is kept fresh, so a later dress of an
        // abandoned ped does not take its place and a pause longer than the cache time does not
        // drop it back to the stale cached pointer.
        let live_hook = hook_ped.and_then(|ped| live_of(ped)).map(|live| {
            if let Ok(mut slot) = lead.hook_ped.lock() {
                if let Some((p, when)) = slot.as_mut() {
                    if *p == live.0 {
                        *when = now;
                    }
                }
            }
            live
        });
        let live_now: Option<(u64, Vec<crate::metaped::Comp>, Vec<Live>)> = live_hook.or_else(|| lead.player_ped().and_then(|ped| live_of(ped)));
        // The initial snapshot: captured once while the ped is Vicki herself (all her person
        // pieces of VICKI_PERSON, her face anchors in place). Afterwards the snapshot only
        // changes when the player chooses a piece (below), never from a story/wardrobe outfit.
        if let Some((ped, live, pairs)) = &live_now {
            let need = lead.person.lock().ok().map(|p| p.is_none()).unwrap_or(false);
            if need && logic::is_vicki_face(pairs) {
                let mut kept = Vec::with_capacity(logic::VICKI_PERSON.len());
                let mut all = true;
                for expected in &logic::VICKI_PERSON {
                    // 0.10.22: the snapshot holds only Vicki's face and body (28 pieces).
                    // The whole head (hair, colour, layers, headwear) is the game's / Kerosene's.
                    if logic::is_hair_cat(expected.cat) {
                        continue;
                    }
                    let found = live.iter().find(|c| c.cat == expected.cat && c.item == expected.item);
                    match found {
                        Some(c) => {
                            let key = c.key.or_else(|| crate::metaped::build_key(*ped, c.item, logic::pack_arg(expected.pack)));
                            match key {
                                Some(key) => kept.push(KeptPiece { cat: c.cat, item: c.item, key }),
                                None => {
                                    all = false;
                                    break;
                                }
                            }
                        }
                        None => {
                            all = false;
                            break;
                        }
                    }
                }
                if all {
                    if let Ok(mut slot) = lead.person.lock() {
                        if slot.is_none() {
                            *slot = Some(kept.clone());
                            drop(slot);
                            person_pass_say(format_args!(
                                "{} wears: person pass: captured Vicki's person pieces from the live ped {ped:#x} ({} face/body pieces)",
                                lead.name,
                                kept.len()
                            ));
                        }
                    }
                }
            }
        }
        // 0.1.4-native: keep the game's fitness body shape / body variant on the ped (see
        // `keep_fitness`): the person table does not own them.
        if let Some((ped, live, pairs)) = &live_now {
            keep_fitness(lead, now, *ped, live, pairs);
            if kero {
                repair_keys(lead, now, *ped, live);
            }
        }
        // The player's own choices (0.10.10): a single piece the game applied (look of kind 1:
        // barber, Kerosene's hairstyles/cosmetics, a wardrobe piece) is kept into Vicki's
        // person pieces instead of being reverted. Only on a ped in Vicki's own state (all
        // three of her face anchors: during a composed look's application one anchor is always
        // another character's, so those pieces are never adopted).
        let choices: Vec<Choice> = match lead.person_choices.try_lock() {
            Ok(mut q) if !q.is_empty() => {
                if live_now.is_some() {
                    std::mem::take(&mut *q)
                } else {
                    Vec::new()
                }
            }
            _ => Vec::new(),
        };
        let mut pending = Vec::new();
        if !choices.is_empty() {
            if let Some((ped, live, pairs)) = &live_now {
                if logic::is_vicki_face(pairs) {
                    if let Ok(mut slot) = lead.person.lock() {
                        if let Some(kept) = slot.as_mut() {
                            for choice in choices {
                                let item = choice.item;
                                let found = live.iter().find(|c| c.item == item).copied();
                                // A choice not on the ped yet may still be landing (Kerosene's
                                // single-piece put-on): leave it pending, the deadline drains it.
                                let Some(c) = found else {
                                    pending.push(choice);
                                    continue;
                                };
                                // 0.10.22: head-worn choices (hair, colour, layers, headwear) are
                                // the game's / Kerosene's / the player's: not in Vicki's face/body
                                // snapshot, so they are dropped untouched.
                                let Some(k) = kept.iter_mut().find(|k| k.cat == c.cat) else {
                                    continue;
                                };
                                let Some(key) = c.key.or_else(|| crate::metaped::build_key(*ped, c.item, 0)) else {
                                    pending.push(choice);
                                    continue;
                                };
                                if k.item != c.item {
                                    let was = k.item;
                                    k.item = c.item;
                                    k.key = key;
                                    person_pass_say(format_args!(
                                        "{} wears: person pass: the player chose {:08x}:{item:08x} (a piece the game applied), kept in Vicki's person pieces (was {was:08x})",
                                        lead.name, c.cat
                                    ));
                                } else {
                                    k.key = key;
                                }
                            }
                        }
                    }
                } else {
                    pending = choices;
                }
            } else {
                pending = choices;
            }
            if let Ok(mut q) = lead.person_choices.lock() {
                *q = pending.clone();
            }
            if pending.is_empty() {
                if let Ok(mut d) = lead.choices_deadline.lock() {
                    *d = None;
                }
            }
        }
        // While a choice may still be landing on the ped, the queued pass waits: reverting a
        // category the player has just chosen (hair colour above all) before its piece lands
        // is what made a colour change look like it had failed.
        if !pending.is_empty() {
            let defer_until = lead.choices_deadline.lock().ok().and_then(|d| *d);
            if let Some(until) = defer_until {
                if now < until {
                    person_next(lead, Some(now + std::time::Duration::from_millis(150)), None);
                    continue;
                }
            }
            if let Ok(mut q) = lead.person_choices.lock() {
                q.clear();
            }
        }

        // What the live list gained or lost (clothes and accessories the pass leaves
        // alone): the game's own equip / take-off, logged once a second at most.
        if let Some((_, _, pairs)) = &live_now {
            let changed = match lead.last_live.lock() {
                Ok(mut last) => match last.take() {
                    Some(prev) => {
                        let mut added: Vec<Live> = pairs.iter().copied().filter(|p| !prev.contains(p)).collect();
                        let mut gone: Vec<Live> = prev.iter().copied().filter(|p| !pairs.contains(p)).collect();
                        added.sort();
                        gone.sort();
                        (added, gone)
                    }
                    None => (Vec::new(), Vec::new()),
                },
                Err(_) => (Vec::new(), Vec::new()),
            };
            {
                if let Ok(mut last) = lead.last_live.lock() {
                    *last = Some(pairs.clone());
                }
                if !changed.0.is_empty() || !changed.1.is_empty() {
                    if let Ok(mut at) = lead.last_change.lock() {
                        *at = Some(now);
                    }
                    // 0.1.4-native: separate our own async equips from the other mod's writes.
                    // A whole-look rebuild (Kerosene's Restore Character / Repair Automatically /
                    // Wear Their Look) touches many categories at once; yield instead of pushing
                    // Vicki's 28 pieces into a look that is still being assembled.
                    let external = lead.own_write_until.lock().ok().and_then(|u| *u).map_or(true, |u| now >= u);
                    if external {
                        if let Ok(mut at) = lead.last_external_change.lock() {
                            *at = Some(now);
                        }
                        if kero {
                            let mut cats: Vec<u32> = Vec::new();
                            for &(c, _) in changed.0.iter().chain(changed.1.iter()) {
                                if !cats.contains(&c) {
                                    cats.push(c);
                                }
                            }
                            if cats.len() >= 8 {
                                if let Ok(mut until) = lead.kero_yield_until.lock() {
                                    *until = Some(now + std::time::Duration::from_secs(3));
                                }
                                // 0.2.1-tequila: a whole-look rebuild that lands on a ped already
                                // wearing Vicki's face can leave her items with another wardrobe's
                                // key / missing textures (mosaic skin). Mark it for `repair_keys`
                                // once the ped is quiet. The 48-category rebuilds on a ped that
                                // is not yet in Vicki's face (a new session / new game) are the
                                // game's normal composition and do not need a key repair.
                                if logic::is_vicki_face(pairs) {
                                    if let Ok(mut at) = lead.kero_rebuild_at.lock() {
                                        *at = Some(now);
                                    }
                                }
                                person_next(lead, None, None);
                                person_pass_say(format_args!(
                                    "{} wears: person pass: Kerosene whole-look rebuild on ped {:#x} ({} categories): yielding for 3 s",
                                    lead.name,
                                    live_now.as_ref().map_or(0, |l| l.0),
                                    cats.len()
                                ));
                            }
                        }
                    }
                    let tick = LIVE_CHANGE_SAY.fetch_add(1, Relaxed);
                    if tick < 4000 && tick % 10 == 0 {
                        person_pass_say(format_args!(
                            "{} wears: person pass: live pieces changed since the last check: +[{}] -[{}]",
                            lead.name,
                            changed.0.iter().map(|(c, i)| format!("{c:08x}:{i:08x}")).collect::<Vec<_>>().join(" "),
                            changed.1.iter().map(|(c, i)| format!("{c:08x}:{i:08x}")).collect::<Vec<_>>().join(" ")
                        ));
                    }
                }
            }
        }
        // 0.10.15: read-only self-test of the person pass. Never touches the ped.
        // 0.10.27: only a ped of this lead's own model (see the self-heal above): a ped
        // of another character (the player as Jason) is not the pass's business.
        let selftest_snapshot = lead.person.lock().ok().and_then(|p| p.clone());
        // 0.10.30: reuse this tick's one live read (`live_now`): it is `player_ped()` too.
        person_selftest(lead, now, live_now.as_ref(), selftest_snapshot.as_ref());
        // 0.10.25: self-heal. The pass otherwise only runs on a queued dress event; a whole
        // look that reaches the live MetaPed list without the dress hook (a script native,
        // Kerosene rebuilding the look) leaves the ped's face as another character's with
        // nothing queued. When the queue is empty, the ped the mod follows is missing Vicki's
        // face anchors and its look has been quiet for `pass_settle_ms`, queue a pass for it.
        // The stale player-ped pointer of the game (`local_player`) is healed the same way:
        // a ped of the lead's model that lost its face gets Vicki's face back either way.
        if lead.reconcile.lock().map(|t| t.is_none()).unwrap_or(false) {
            // 0.10.30: reuse this tick's live read (`live_now`, from the same `player_ped()`).
            if let Some((ped, _live, pairs)) = &live_now {
                let ped = *ped;
                if !logic::is_vicki_face(pairs) {
                    // 0.1.4-native: with Kerosene present, wait longer for its restore/failsafe
                    // to finish before re-applying Vicki's face, and space out self-heals.
                    let settle = std::time::Duration::from_millis(if kero { settings::pass_settle_ms().max(1500) } else { settings::pass_settle_ms() });
                    let last_at = if kero { &lead.last_external_change } else { &lead.last_change };
                    let quiet = last_at.lock().ok().and_then(|at| *at).map_or(true, |at| now.saturating_duration_since(at) >= settle);
                    let cooldown = std::time::Duration::from_secs(if kero { 8 } else { 5 });
                    let due = match lead.self_heal.lock() {
                        Ok(h) => match h.as_ref() {
                            Some((p, when)) => *p != ped || now.saturating_duration_since(*when) >= cooldown,
                            None => true,
                        },
                        Err(_) => false,
                    };
                    if quiet && due {
                        if let Ok(mut h) = lead.self_heal.lock() {
                            *h = Some((ped, now));
                        }
                        let queued_ped = ped;
                        if let Ok(mut slot) = lead.reconcile.lock() {
                            *slot = Some(Reconcile {
                                ped,
                                id: 0,
                                filed: 0,
                                kind: 0,
                                started: now,
                                next: now + std::time::Duration::from_millis(100),
                                stage: 0,
                                tries: 0,
                                asked: now.checked_sub(std::time::Duration::from_millis(500)).unwrap_or(now),
                            });
                        }
                        person_pass_say(format_args!(
                            "{} wears: person pass: self-heal queued for ped {queued_ped:#x} (Vicki's face is off it)",
                            lead.name
                        ));
                    }
                }
            }
        }
        // The queued pass, if due.
        let due = {
            let Ok(mut slot) = lead.reconcile.lock() else { continue };
            match slot.as_mut() {
                Some(t) if now >= t.next => {
                    t.tries += 1;
                    Some((t.ped, t.id, t.filed, t.kind, t.started, t.stage, t.tries, t.asked))
                }
                _ => None,
            }
        };
        let Some((ped, id, filed, kind, started, stage, tries, asked)) = due else { continue };
        // 0.1.4-native: never interleave our equip batch with Kerosene's writes. Its
        // `DirectEquipItem` calls land over the next few hundred ms; wait until the ped is
        // quiet (or the 3 s rebuild-yield window has passed) before touching it.
        if kero {
            let yielded = lead.kero_yield_until.lock().ok().and_then(|u| *u).map_or(false, |u| now < u);
            let churn = lead.last_external_change.lock().ok().and_then(|u| *u)
                .map_or(false, |u| now.saturating_duration_since(u) < std::time::Duration::from_millis(350));
            if yielded || churn {
                person_next(lead, Some(now + std::time::Duration::from_millis(settings::pass_retry_ms().max(300))), None);
                let say_it = match KERO_DEFER_SAID.lock() {
                    Ok(mut at) => match *at {
                        Some(t) if now.saturating_duration_since(t) < std::time::Duration::from_secs(10) => false,
                        _ => { *at = Some(now); true }
                    },
                    Err(_) => false,
                };
                if say_it {
                    person_pass_say(format_args!(
                        "{} wears: person pass: Kerosene is rebuilding the ped: deferred (yield {}, churn {})",
                        lead.name, yielded, churn
                    ));
                }
                continue;
            }
        }
        // 0.10.29: a queued pass with ped 0 (the build hook: "the player" was not a known ped
        // yet) resolves only through `player_ped()`. The old `local_player()` fallback handed
        // Jason's ped to the pass when the player switched characters before it ran, and the
        // pass would have put Vicki's 28 face/body pieces onto him (the 0.10.27 bug class).
        // A ped named by the dress hook must still be of this lead's own model.
        let resolved = if ped >= 0x1_0000 {
            Some(ped).filter(|p| lead.of_lead_model(*p))
        } else {
            lead.player_ped()
        };
        // A composed look is applied piece by piece. Adding Vicki's hair in the middle of
        // that burst is what left a half-applied hairstyle on the ped: wait for a quiet
        // moment (at most a second into the request) before touching the live look.
        // 0.10.30: the pass reads the live look once (this tick's `live_now` when it is the
        // same ped) and reuses it for the face-off check and the diff below.
        let pass_live: Option<Vec<crate::metaped::Comp>> = resolved.and_then(|p| match &live_now {
            Some((live_ped, live, _)) if *live_ped == p => Some(live.clone()),
            _ => crate::metaped::live(p),
        });
        let settle_ms = if kero { settings::pass_settle_ms().max(1200) } else { settings::pass_settle_ms() };
        let quiet_at = if kero { &lead.last_external_change } else { &lead.last_change };
        let quiet = quiet_at.lock().ok().and_then(|at| *at).map_or(true, |at| now.saturating_duration_since(at) >= std::time::Duration::from_millis(settle_ms));
        if !quiet && now.saturating_duration_since(started) < std::time::Duration::from_secs(1) {
            // 0.10.28: a face the game just swapped is not waited on. A chapter transition
            // dresses the ped in another character's whole look (the log's 16:08 event: 29
            // pieces, Lucia's brows/lashes on the player ped); waiting for the burst to
            // settle left that face up to ~6 s. When Vicki's face anchors are off the ped,
            // run now: the face snaps back in about a second, and the pass still only adds
            // the missing pieces (never the hair).
            let face_off = pass_live.as_ref().map_or(false, |live| {
                let pairs: Vec<Live> = live.iter().map(|c| (c.cat, c.item)).collect();
                !logic::ANCHORS.iter().all(|a| pairs.contains(a))
            });
            if !face_off {
                person_next(lead, Some(now + std::time::Duration::from_millis(100)), None);
                continue;
            }
        }
        let Some(ped) = resolved else {
            let done = now.saturating_duration_since(started) > std::time::Duration::from_secs(4);
            person_next(lead, if done { None } else { Some(now + std::time::Duration::from_millis(150)) }, None);
            if done {
                person_pass_say(format_args!("{} wears: person pass: outfit id {id:#010x} filed {filed:#010x}: no local player ped to fix, given up", lead.name));
            }
            continue;
        };
        let Some(live) = pass_live else {
            let done = now.saturating_duration_since(started) > std::time::Duration::from_secs(4);
            person_next(lead, if done { None } else { Some(now + std::time::Duration::from_millis(120)) }, None);
            if done {
                person_pass_say(format_args!("{} wears: person pass: ped {ped:#x} outfit id {id:#010x}: its MetaPed look could not be read, given up", lead.name));
            }
            continue;
        };
        let pairs: Vec<Live> = live.iter().map(|c| (c.cat, c.item)).collect();
        let snapshot = lead.person.lock().ok().and_then(|p| p.clone());
        let expected: Vec<PersonPiece> = match snapshot.as_ref() {
            Some(kept) => kept.iter().map(|k| PersonPiece { cat: k.cat, item: k.item, pack: vicki_logic::DEFAULT_PACK }).collect(),
            None => logic::seed_person().to_vec(),
        };
        // 0.10.22: only Vicki's face and body (28 pieces) are expected; the whole head is left
        // to the game / Kerosene / the player and never compared, added or removed.
        let expected: Vec<PersonPiece> = expected.into_iter().filter(|p| !logic::is_hair_cat(p.cat)).collect();
        let diff = logic::person_diff(&pairs, &expected);
        if diff.is_empty() {
            let what = if id == 0 {
                "self-heal".to_string()
            } else {
                format!("outfit id {id:#010x} filed {filed:#010x} kind {kind}")
            };
            if stage > 0 {
                person_pass_say(format_args!(
                    "{} wears: person pass: ped {ped:#x} {what}: done after {:.0} ms ({} tries): {} live pieces hold Vicki's person pieces",
                    lead.name,
                    now.saturating_duration_since(started).as_secs_f32() * 1000.0,
                    tries,
                    live.len()
                ));
            } else {
                person_pass_say(format_args!(
                    "{} wears: person pass: ped {ped:#x} {what}: {} live pieces already hold Vicki's person pieces ({})",
                    lead.name,
                    live.len(),
                    if snapshot.is_some() { "captured snapshot" } else { "base skin" }
                ));
            }
            person_next(lead, None, None);
            continue;
        }
        // A whole-look rebuild (Kerosene 0.13.x) takes seconds and refuses single-piece
        // equips while it runs: the pass keeps trying for a while. With Kerosene coexistence
        // the budget is wider because deferred ticks do not count as progress.
        let budget_s = if kero { 45 } else { 25 };
        let budget_tries = if kero { 150 } else { 90 };
        if now.saturating_duration_since(started) > std::time::Duration::from_secs(budget_s) || tries > budget_tries {
            person_pass_say(format_args!(
                "{} wears: person pass: ped {ped:#x} outfit id {id:#010x}: given up after {:.1} s ({} tries): {} still to remove, {} still to add",
                lead.name,
                now.saturating_duration_since(started).as_secs_f32(),
                tries,
                diff.remove.len(),
                diff.add.len()
            ));
            person_next(lead, None, None);
            continue;
        }
        if stage == 0 {
            let what = if id == 0 {
                "self-heal".to_string()
            } else {
                format!("outfit id {id:#010x} filed {filed:#010x} kind {kind}")
            };
            person_pass_say(format_args!(
                "{} wears: person pass: ped {ped:#x} {what} ({} live pieces, {}/{} captured): remove [{}]; add [{}]",
                lead.name,
                live.len(),
                snapshot.as_ref().map_or(0, |k| k.len()),
                logic::VICKI_PERSON.len(),
                diff.remove.iter().map(|(c, i)| format!("{c:08x}:{i:08x}")).collect::<Vec<_>>().join(" "),
                diff.add.iter().map(|p| format!("{:08x}:{:08x}", p.cat, p.item)).collect::<Vec<_>>().join(" ")
            ));
        }
        // Additions first: the ped must hold Vicki's piece (or the player's chosen one) before
        // anything is taken off, so a category (above all the hair) is never left empty and a
        // hairstyle is never removed before the new one is loaded and on: never bald.
        let asked_at = asked;
        // 0.10.20: assets are requested for every missing piece of the pass, not just the first
        // one: a single shared rate limit serialised 28 asset loads and kept Vicki's face off
        // the ped for almost a minute after the mod was switched off and on again.
        let can_request = now.saturating_duration_since(asked_at) >= std::time::Duration::from_millis(500);
        let mut requested_any = false;
        if let Ok(mut adds) = lead.last_adds.lock() {
            adds.clear();
        }
        for p in &diff.add {
            // 0.10.26: a piece the game will not take onto this ped is left off for a while.
            let mut skip = false;
            if let Ok(u) = lead.unlandable.lock() {
                skip = u.iter().any(|u| u.ped == ped && u.cat == p.cat && u.item == p.item && now < u.until);
            }
            if skip {
                continue;
            }
            // 0.10.20: DirectEquipItem hands the piece to the game's outfit queue, which applies
            // it a moment later (about 25 ms a piece). Asking again on every 300 ms retry before
            // it had landed re-queued all 28 pieces over and over: the queue grew far faster
            // than the game drained it and Vicki's face took ~55 s to land. Leave a piece alone
            // until it shows up on the live ped or `pass_hand_ms` has passed.
            if let Ok(mut h) = lead.handed.lock() {
                let grace = std::time::Duration::from_millis(settings::pass_hand_ms());
                h.retain(|&(_, _, at)| now.saturating_duration_since(at) < grace);
                if h.iter().any(|&(c, i, _)| c == p.cat && i == p.item) {
                    continue;
                }
            }
            // The keys to try: the snapshot's own key when there is one; otherwise the
            // key built with the ped's gender as the model record reads it, and — when
            // that read is not female — the female key as well (a whole-look rebuild
            // can leave the record reading gender 0, which the game refuses).
            let mut keys: Vec<[u8; 12]> = Vec::new();
            if let Some(k) = snapshot
                .as_ref()
                .and_then(|k| k.iter().find(|k| k.cat == p.cat && k.item == p.item).map(|k| k.key))
            {
                keys.push(k);
            }
            // The keys built from the ped's gender as the model record reads it,
            // and — when that read is not female — the female key as well (a
            // whole-look rebuild can leave the record reading gender 0, which
            // the game refuses). Tried after the snapshot's own key: a captured
            // key can be stale after a rebuild.
            let read_gender = crate::metaped::gender_of(ped).unwrap_or(0);
            if let Some(k) = crate::metaped::build_key_g(p.item, logic::pack_arg(p.pack), read_gender) {
                if keys.last() != Some(&k) {
                    keys.push(k);
                }
            }
            if read_gender != 1 {
                if let Some(k) = crate::metaped::build_key_g(p.item, logic::pack_arg(p.pack), 1) {
                    if keys.last() != Some(&k) {
                        keys.push(k);
                    }
                }
            }
            let Some(first) = keys.first() else {
                if stage == 0 {
                    person_pass_say(format_args!("{} wears: person pass: ped {ped:#x}: no key for Vicki's {:08x}:{:08x}", lead.name, p.cat, p.item));
                }
                continue;
            };
            if !crate::metaped::resident(first) {
                if can_request {
                    crate::metaped::request(first);
                    requested_any = true;
                }
                continue;
            }
            let mut put_on = false;
            for k in &keys {
                if crate::metaped::equip(ped, k) {
                    put_on = true;
                    break;
                }
            }
            if put_on {
                if let Ok(mut u) = lead.own_write_until.lock() {
                    *u = Some(now + std::time::Duration::from_millis(400));
                }
                if let Ok(mut h) = lead.handed.lock() {
                    h.push((p.cat, p.item, now));
                }
                if let Ok(mut adds) = lead.last_adds.lock() {
                    adds.push((p.cat, p.item, now));
                }
            } else {
                if stage == 0 {
                    person_pass_say(format_args!(
                        "{} wears: person pass: ped {ped:#x}: the game refused Vicki's {:08x}:{:08x} ({} key{} tried)",
                        lead.name, p.cat, p.item, keys.len(), if keys.len() == 1 { "" } else { "s" }
                    ));
                }
            }
        }
        if requested_any {
            if let Ok(mut slot) = lead.reconcile.lock() {
                if let Some(t) = slot.as_mut() {
                    t.asked = now;
                }
            }
        }
        // Only then: wrong pieces of a Vicki category whose expected piece is already on beside
        // them (`diff.remove` never holds the expected piece). Head categories are never here.
        for &(cat, item) in &diff.remove {
            if crate::metaped::remove_item(ped, item) {
                if let Ok(mut u) = lead.own_write_until.lock() {
                    *u = Some(now + std::time::Duration::from_millis(400));
                }
            } else if stage == 0 {
                person_pass_say(format_args!("{} wears: person pass: ped {ped:#x}: could not take {cat:08x}:{item:08x} off", lead.name));
            }
        }
        if stage == 0 && !diff.add.is_empty() {
            // Read the ped again: the log above described the look before this pass. The fresh
            // list is what the player actually sees after the additions and removals.
            // 0.10.20: the game applies DirectEquipItem a moment later, so this read can still
            // show the old pieces; the next pass sees them landed.
            let held: Vec<Live> = crate::metaped::live(ped).unwrap_or(live).iter().filter(|c| {
                expected.iter().any(|e| e.cat == c.cat)
            }).map(|c| (c.cat, c.item)).collect();
            // 0.10.26: a piece added by this pass (or the one before) that is still missing
            // after three seconds counts as refused by the game on this ped; after three
            // refusals it is left off for a while so the pass converges.
            if let Ok(adds) = lead.last_adds.lock() {
                if let Ok(mut un) = lead.unlandable.lock() {
                    for (cat, item, when) in adds.iter().copied() {
                        if now.saturating_duration_since(when) < std::time::Duration::from_secs(3) {
                            continue;
                        }
                        if held.contains(&(cat, item)) {
                            continue;
                        }
                        let entry = un.iter_mut().find(|u| u.ped == ped && u.cat == cat && u.item == item);
                        match entry {
                            Some(u) => {
                                u.fails += 1;
                                if u.fails >= 3 && now >= u.until {
                                    u.until = now + std::time::Duration::from_secs(30);
                                    person_pass_say(format_args!(
                                        "{} wears: person pass: the game will not take Vicki's {:08x}:{:08x} onto ped {ped:#x} ({} attempts): left off for 30 s",
                                        lead.name, cat, item, u.fails
                                    ));
                                }
                            }
                            None => un.push(Unlandable { ped, cat, item, fails: 1, until: now }),
                        }
                    }
                }
            }
            person_pass_say(format_args!(
                "{} wears: person pass: right after asking the ped holds {} face/body person pieces (the game applies them a moment later): brows {:08x}, lashes {:08x}",
                lead.name,
                held.len(),
                held.iter().find(|(c, _)| *c == 0x7c50_ad43).map_or(0, |(_, i)| *i),
                held.iter().find(|(c, _)| *c == 0x83a6_64e7).map_or(0, |(_, i)| *i)
            ));
        }
        person_next(lead, Some(now + std::time::Duration::from_millis(settings::pass_retry_ms())), Some(1));
    }
}

/// Before the game's every-frame removal of peds, on its own thread: acts on a change of a
/// lead's character or look, or of the mod on/off.
unsafe extern "C" fn tick(_regs: *mut Regs) {
    if TICKS.fetch_add(1, Relaxed) == 0 {
        say(format_args!("the every-frame hook runs"));
    }
    if IN_TICK.swap(true, Relaxed) {
        return;
    }
    if settings::story_garments() {
        person_tick();
    }
    for lead in &LEADS {
        // 0.10.6: bounded waits are polled only while one is pending, at most every WAIT_POLL.
        if lead.has_wait.load(Relaxed) {
            lead.poll_wait();
        }
        // The base skin, made a moment ago and not taken in that frame: asked again, every
        // tenth frame, until it is taken or the count runs out.
        let left = lead.skin_retry.load(Relaxed);
        if left > 0 {
            lead.skin_retry.store(left - 1, Relaxed);
            if left % 10 == 0 && lead.skin_worn.load(Relaxed) && lead.dress_player(lead.look.load(Relaxed), "the base skin, again") {
                lead.skin_retry.store(0, Relaxed);
            }
        }
        let key = settings::character(lead.index).key;
        let now = (key, settings::look(lead.index), settings::restore() || key == 0);
        let before = {
            let Ok(mut seen) = lead.seen.lock() else { continue };
            seen.replace(now)
        };
        // What the run started with is no change.
        let Some(before) = before else { continue };
        if before == now {
            continue;
        }
        let who = settings::character(lead.index).name;
        if now.2 {
            if !before.2 {
                say(format_args!("{} is now as the game has them ({})", lead.name, if settings::restore() { "the mod is OFF" } else { "no character chosen" }));
                lead.reroute(if settings::restore() { "the mod is OFF" } else { "no character chosen" }, true);
                lead.take_off();
            }
        } else {
            say(format_args!("{} now plays as {who}, look {}", lead.name, now.1));
            if before.2 || before.0 != now.0 {
                lead.reroute(if before.2 { "the mod is ON" } else { "the character changed" }, true);
            } else if before.1 != now.1 {
                lead.reroute("the look changed", false);
            }
            if lead.wearing() {
                lead.put_on();
            } else {
                let terminal = lead.other.load(Relaxed) == now.0 && matches!(lead.status.load(Relaxed), NO_LOOKS | NOT_FOUND);
                if terminal {
                    // The character cannot be worn: not left in the one before.
                    lead.take_off();
                } else if !lead.wait_for(Waiting::Model, 0, 0, format!("{who}'s model to stream in")) {
                    // model_wait_ms = 0: the old behaviour, the lead's own look at once.
                    lead.take_off();
                }
            }
        }
    }
    IN_TICK.store(false, Relaxed);
}

/// Places the hooks, all at once with the game's other threads held (0.10.0: the 0.9.8 dress
/// hooks are back — the wardrobe/skin merge in `worn_under` lets Kerosene's outfits through
/// onto Vicki instead of the hooks being switched off).
/// 0.10.6: a debug command. Writes a read-only snapshot of the mod's state under [debug]:
/// settings, per-lead models and status, pending bounded wait, redirect rule generation,
/// story-made look, player match and the piece cache size. Nothing is written to the game and
/// no memory scan runs; F6 calls it and the file remote control accepts `state` / `snapshot`.
pub fn debug_snapshot(why: &str) {
    crate::log_part(Part::Debug, &format!("snapshot ({why}): {}", settings::summary()));
    for lead in &LEADS {
        let key = settings::character(lead.index).key;
        let own_record = lead.record.load(Relaxed);
        let other = lookup(key);
        let player = local_player();
        let player_model = if player >= 0x1_0000 { mem::u64(player as usize + 0x20) } else { None };
        let player_match = lead.player_ped().is_some();
        let wait = match lead.wait.try_lock() {
            Ok(w) => match w.as_ref() {
                Some(w) => format!(
                    "{:?} for {:.2} s ({} tries, look {}, rule #{}, next in {} ms)",
                    w.what,
                    w.started.elapsed().as_secs_f32(),
                    w.tries,
                    w.look,
                    w.rule,
                    w.next.saturating_duration_since(std::time::Instant::now()).as_millis()
                ),
                None => "none".to_string(),
            },
            Err(_) => "busy".to_string(),
        };
        let person = match lead.person.try_lock() {
            Ok(p) => match p.as_ref() {
                Some(v) => format!("captured ({} pieces)", v.len()),
                None => "none (base skin)".to_string(),
            },
            Err(_) => "busy".to_string(),
        };
        let pass = match lead.reconcile.try_lock() {
            Ok(t) => match t.as_ref() {
                Some(t) => format!(
                    "id {:#010x}/{:#010x} kind {} ped {:#x} stage {} tries {} for {:.2} s",
                    t.id, t.filed, t.kind, t.ped, t.stage, t.tries, t.started.elapsed().as_secs_f32()
                ),
                None => "none".to_string(),
            },
            Err(_) => "busy".to_string(),
        };
        let (cache, cache_max) = PIECES_SEEN.try_lock().map(|v| (v.len(), PIECES_SEEN_MAX)).unwrap_or((0, PIECES_SEEN_MAX));
        let look_ptr = lead.look.load(Relaxed);
        let mut look_bytes = [0u8; 12];
        let look = if look_ptr != 0 && mem::bytes(look_ptr, &mut look_bytes) {
            look_bytes.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join("")
        } else {
            "none".to_string()
        };
        let status = match lead.status.load(Relaxed) {
            NOT_YET => "not yet",
            READY => "ready",
            NO_LOOKS => "no looks",
            NOT_FOUND => "not found",
            _ => "?",
        };
        crate::log_part(Part::Debug, &format!(
            "  {}: rule #{}; own record {:#x} (key {:#x}), number {}, status {}; {} {}; look {look}; player {:#x} model {} match {}; person {person}; person pass {pass}; wait {wait}; pieces cache {cache}/{cache_max}",
            lead.name,
            lead.rule.load(Relaxed),
            own_record,
            lead.key,
            lead.number.load(Relaxed),
            status,
            settings::character(lead.index).name,
            other.map_or("missing".to_string(), |m| format!("model {} record {:#x}", m.number, m.record)),
            player,
            player_model.map_or("missing".to_string(), |m| format!("{m:#x}")),
            player_match,
        ));
    }
}

pub fn install(base: usize) -> Result<(), String> {
    BASE.store(base, Relaxed);
    let patches: Vec<Patch> = vec![
        hook::hook_entry(base + APPLY_OUTFIT, &APPLY_OUTFIT_PROLOGUE, outfit_entered, "dress hook")?,
        hook::hook_entry(base + BUILD_PED, &BUILD_PED_PROLOGUE, build_entered, "build hook")?,
        hook::hook_entry(base + CREATE_PLAYER, &CREATE_PLAYER_PROLOGUE, create_entered, "session hook")?,
        hook::redirect_call(base + EVERY_FRAME_SITE, base + EVERY_FRAME_TARGET, tick, false, "every-frame hook")?,
    ];
    say(format_args!("{} hooks placed (dress, build, session, every frame)", patches.len()));
    hook::write_live(&patches)?;
    Ok(())
}

/// Whether the bytes at every hook's place are as this game build has them (the runtime may
/// still be setting the code up right after the image appears).
pub fn code_ready(base: usize) -> bool {
    let check = |rva: usize, bytes: &[u8]| {
        let mut b = vec![0u8; bytes.len()];
        mem::bytes(base + rva, &mut b) && b == bytes
    };
    let call = |site: usize, target: usize| {
        let mut b = [0u8; 5];
        mem::bytes(base + site, &mut b) && hook::is_call_to(&b, base + site, base + target)
    };
    check(APPLY_OUTFIT, &APPLY_OUTFIT_PROLOGUE)
        && check(BUILD_PED, &BUILD_PED_PROLOGUE)
        && check(CREATE_PLAYER, &CREATE_PLAYER_PROLOGUE)
        && call(EVERY_FRAME_SITE, EVERY_FRAME_TARGET)
}
