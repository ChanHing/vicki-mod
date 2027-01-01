//! Pure rules of the Vicki Mod's MetaPed-based story dressing (no Windows API; tested on the
//! host with `cargo test -p vicki-logic`).
//!
//! 0.10.10 direction (Kerosene's): the game's outfit is let through as it is and the live ped's
//! MetaPed components are then compared category by category. Vicki's own categories (body,
//! head, face, hair, brows, lashes, ...) must hold her pieces; every other category (clothes,
//! accessories, nails, piercings, ...) is left to the outfit. No more offline composition of a
//! made look from hand-kept lists: one piece per category, the way the game's MetaPed system
//! itself stores them.
//!
//! A piece here is `(item, pack)` — what a look's piece list holds: the component/item hash and
//! the pack hash it comes from.

use std::sync::OnceLock;

/// A look piece: (item/component hash, pack hash).
pub type Piece = (u32, u32);

/// Vicki's base skin leaves these four clothes of her last look out (the bottoms `5981b546` and
/// `54451fcd`, the mesh shrug `11a1bdcf`, the heels `b9871841`). NOT `4ddc4266`: it is the
/// colour layer of the lips, nipples and between the legs and stays.
pub const BASE_SKIN_OFF: [u32; 4] = [0x5981_b546, 0x5445_1fcd, 0x11a1_bdcf, 0xb987_1841];

/// Lucia's own body parts (bodypart components of her wardrobe that Vicki's has not).
#[rustfmt::skip]
pub const LUCIA_BODY: [u32; 28] = [
    0x0156_dbab, 0x06be_d6f8, 0x07d2_7af3, 0x144e_6ee3, 0x1c2a_333b, 0x1da9_07af, 0x202c_c73f, 0x343c_3d48,
    0x4086_335a, 0x492e_ee75, 0x4940_0ca6, 0x5ba5_864b, 0x5ca5_6403, 0x5f68_91a8, 0x6675_a3a8, 0x998d_7603,
    0x9b09_8d4e, 0xa4ee_28a8, 0xabc6_37da, 0xb669_3d58, 0xc4a5_0ff5, 0xc692_bc3f, 0xcd0b_9b15, 0xdc18_0dce,
    0xdd50_0b66, 0xdde9_3772, 0xf058_5a87, 0xf4bb_0664,
];

/// The default pack every ordinary MetaPed piece comes from.
pub const DEFAULT_PACK: u32 = 0x44e2_1c90;

/// 0.1.4-native: the body-shape slot (Modmee's `shape_slot`, category `body shape`). The game
/// keeps the lead's fitness / physique shape here, not in Vicki's person table: it is live
/// appearance (Modmee: "Fitness is part of the live appearance"), so it is never forced from
/// the snapshot and never removed.
pub const SHAPE_CAT: u32 = 0x1e04_7664;

/// The two body layers (bodyuppers, bodylowers): Vicki's skin pieces. The game switches them
/// to the fitness variant of the lead's body, so a live piece in these categories that is not
/// one of the stock lead bodies' own pieces is kept (adopted into the snapshot).
pub const BODY_CATS: [u32; 2] = [0x3817_131d, 0x4492_5bfd];

/// The stock body-layer pieces of Lucia and Jason (game 1.0.2.1): on a ped dressed as Vicki
/// they are the other lead's body, not a Vicki fitness variant. From Modmee's `body_finish.hpp`
/// zone map (upper/lower variants of both leads).
#[rustfmt::skip]
pub const FOREIGN_BODY: [u32; 14] = [
    0x492e_ee75, 0x5ca5_6403, 0x6675_a3a8,             // Lucia bodyuppers variants
    0x07d2_7af3, 0xc692_bc3f, 0x06be_d6f8, 0xdc18_0dce, // Lucia bodylowers variants
    0xb9ba_b173, 0x3799_c88d, 0x2dfa_d671,             // Jason bodyuppers variants
    0x2578_9079, 0xa653_999b, 0x6d06_9bf3, 0xe13a_2b84, // Jason bodylowers variants
];

/// The stock default body-shape pieces of Lucia, Vicki and Jason (the story tables' shape
/// piece). An outfit re-application can reset a fit ped to one of these; a non-default shape
/// held from live is put back instead.
pub const DEFAULT_SHAPE: [u32; 3] = [0x9d40_f390, 0x60b2_aa8f, 0x8595_c4c1];

/// Whether a live body-layer piece may be adopted as Vicki's current body variant: anything
/// but a stock Lucia/Jason body piece (and never an empty item).
pub fn body_adoptable(item: u32) -> bool {
    item != 0 && !FOREIGN_BODY.contains(&item)
}

/// Whether a body-shape piece is one of the stock defaults.
pub fn is_default_shape(item: u32) -> bool {
    DEFAULT_SHAPE.contains(&item)
}

/// Whether a live body-shape piece looks like an outfit reset: the held shape is a fitness
/// (non-default) one and live went back to a stock default.
pub fn shape_reset(live: u32, held: u32) -> bool {
    live != held && DEFAULT_SHAPE.contains(&live) && !DEFAULT_SHAPE.contains(&held)
}

/// One of Vicki's person categories: the MetaPed category hash (`definition + 0x54`) and the
/// item (`definition + 0x50`) of Vicki's own piece in it, from her last look without the four
/// `BASE_SKIN_OFF` clothes (the 32-piece base skin, read from the 2026-12-16 metaped dumps).
///
/// Categories: bodyuppers, bodylowers, eyecaps, eyes, heads, teeth, lashes, hair, skin/face
/// layers (42c0027a, 312fa0f1, 766ef65a, 2b7f9bc8, 4758f393, 6a110f78, 06ace83b, af401fa6,
/// 6dd0c267, 767601ee, e740422f, e52a2d00, e6ddd8d7, 1f4b44fb, 8f42dc14, 0458b227, 560bfb65),
/// brow colour (bc5d1108), brow colour's other layer (bb5a1e47), brows (7c50ad43), hair colour
/// (83bc550a) and lipstick (9f7ce58f).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PersonPiece {
    pub cat: u32,
    pub item: u32,
    pub pack: u32,
}

const fn p(cat: u32, item: u32) -> PersonPiece {
    PersonPiece { cat, item, pack: DEFAULT_PACK }
}

#[rustfmt::skip]
pub const VICKI_PERSON: [PersonPiece; 30] = [
    p(0x3817_131d, 0x0e90_6361), // bodyuppers
    p(0x4492_5bfd, 0x322b_75c7), // bodylowers
    p(0xf87b_a513, 0xadb2_06b7), // eyecaps
    p(0xea24_b45e, 0xd8e9_5667), // eyes
    p(0x378a_d10c, 0xe76e_e9cc), // heads
    p(0x96ed_ae5c, 0x9a20_772d), // teeth
    p(0x83a6_64e7, 0x4d15_6356), // lashes
    p(0x864b_03ae, 0x49ac_91c5), // hair
    p(0x42c0_027a, 0x85de_0416),
    p(0x312f_a0f1, 0x9349_b1d7),
    p(0x766e_f65a, 0x56c8_472f),
    p(0xbc5d_1108, 0x1036_32d5), // brow colour
    p(0x2b7f_9bc8, 0x3f39_c350),
    p(0x4758_f393, 0xc05b_9e31),
    p(0x6a11_0f78, 0x535c_3858),
    p(0x06ac_e83b, 0x4a8d_f156),
    p(0xaf40_1fa6, 0x3845_e72b),
    p(0x6dd0_c267, 0x55bc_168d),
    p(0x7676_01ee, 0x01f8_3d44),
    p(0xe740_422f, 0x9187_134f),
    p(0xe52a_2d00, 0x9c73_231c),
    p(0xe6dd_d8d7, 0xc16b_785b),
    p(0x1f4b_44fb, 0x0a47_80c5),
    p(0x83bc_550a, 0x2ad6_cf0d), // hair colour
    p(0x8f42_dc14, 0xce4d_ee0e),
    p(0x0458_b227, 0xb6eb_5ca8),
    p(0x560b_fb65, 0xc4f3_abea),
    p(0x7c50_ad43, 0xb233_fc57), // brows
    p(0xbb5a_1e47, 0x72c8_3830),
    p(0x9f7c_e58f, 0x4ddc_4266), // lipstick
];

/// Vicki's main hair category and hair-colour category. 0.10.22: the whole head is left to the
/// game, Kerosene and the player — the mod keeps no hair/colour state and never adds, removes
/// or replaces anything on the head. These two constants exist only so the person diff skips
/// them in the 30-piece table.
pub const HAIR_CAT: u32 = 0x864b_03ae;
pub const HAIR_COLOUR_CAT: u32 = 0x83bc_550a;

/// Vicki's brows, brow colour and lashes: a ped carrying all three of Vicki's is in Vicki's own
/// state (her base look, a look made from it, or after the person pass), not on another
/// character's face. The game's looks composed for a story/wardrobe outfit on Lucia's face carry
/// Lucia's brow (`2e50b2e8`), brow colour (`776b20b8`) and lashes (`5305781b`) instead.
pub const ANCHORS: [(u32, u32); 3] = [(0x7c50_ad43, 0xb233_fc57), (0xbc5d_1108, 0x1036_32d5), (0x83a6_64e7, 0x4d15_6356)];

/// One component of the ped's live MetaPed look: its category (`definition + 0x54`) and item
/// (`definition + 0x50`).
pub type Live = (u32, u32);

/// Whether the live look carries Vicki's brows, brow colour and lashes (see [`ANCHORS`]).
pub fn is_vicki_face(live: &[Live]) -> bool {
    ANCHORS.iter().all(|anchor| live.contains(anchor))
}

/// Whether a category is one of the two head-worn entries in [`VICKI_PERSON`] (hair / colour)
/// that the person pass leaves entirely to the game / Kerosene / the player.
pub fn is_hair_cat(cat: u32) -> bool {
    cat == HAIR_CAT || cat == HAIR_COLOUR_CAT
}

/// What the person pass does to a ped whose live look is `live` so that every one of Vicki's
/// face/body person categories holds the piece of `expected` (Vicki's snapshot, see
/// [`VICKI_PERSON`]). The head is never touched: hair, hair colour and everything else worn on
/// the head belong to the game, Kerosene and the player.
///
/// Order matters on the live ped: pieces in `add` go on first, and a wrong piece in one of
/// Vicki's categories only enters `remove` once the expected piece is already on the ped
/// beside it (the game adds a piece next to what is there).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonDiff {
    /// Wrong pieces to take off a Vicki category that already holds the expected piece too
    /// (keeps the expected piece). Never holds the expected piece itself.
    pub remove: Vec<Live>,
    /// Vicki's pieces to put on (in `expected` order) for the categories that do not hold
    /// their expected piece yet (missing, or another piece is there).
    pub add: Vec<PersonPiece>,
}

impl PersonDiff {
    pub fn is_empty(&self) -> bool {
        self.remove.is_empty() && self.add.is_empty()
    }
}

/// Compares the live look with Vicki's expected face/body person pieces, by MetaPed category:
/// one piece per category. A category holding the expected item (alone or beside a wrong one)
/// only has the wrong ones taken off; a category without it gets Vicki's piece added first,
/// and the wrong piece already there is taken off in a later pass once Vicki's is on. A Vicki
/// category with no expected piece is never forced. Heading categories (hair, hair colour,
/// headwear, hair layers) are skipped and never added, removed or replaced.
pub fn person_diff(live: &[Live], expected: &[PersonPiece]) -> PersonDiff {
    let mut remove = Vec::new();
    let mut add = Vec::new();
    for e in expected {
        if is_hair_cat(e.cat) {
            continue;
        }
        let held: Vec<u32> = live.iter().filter(|&&(c, _)| c == e.cat).map(|&(_, i)| i).collect();
        if held.len() == 1 && held[0] == e.item {
            continue;
        }
        if held.contains(&e.item) {
            // Vicki's piece is on: only the wrong ones beside it come off.
            for i in held {
                if i != e.item && !remove.contains(&(e.cat, i)) {
                    remove.push((e.cat, i));
                }
            }
        } else {
            // Nothing of Vicki's in the category yet: put hers on first; what is there stays
            // until hers is on (a brow is never taken off first).
            add.push(*e);
        }
    }
    PersonDiff { remove, add }
}

/// The expected person pieces in the shipped order.
pub fn shipped_person() -> &'static [PersonPiece] {
    &VICKI_PERSON
}

static SEED: OnceLock<Vec<PersonPiece>> = OnceLock::new();

/// The seed snapshot: Vicki's own person pieces as shipped.
pub fn seed_person() -> &'static [PersonPiece] {
    SEED.get_or_init(|| VICKI_PERSON.to_vec())
}

/// Whether `pack` is the default pack (what `BuildItemKey` gets as 0).
pub fn pack_arg(pack: u32) -> u32 {
    if pack == DEFAULT_PACK { 0 } else { pack }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn live_from(expected: &[PersonPiece]) -> Vec<Live> {
        expected.iter().map(|e| (e.cat, e.item)).collect()
    }

    fn p(cat: u32, item: u32) -> PersonPiece {
        PersonPiece { cat, item, pack: DEFAULT_PACK }
    }

    #[test]
    fn person_table_is_sorted_by_category_and_unique() {
        let mut cats: Vec<u32> = VICKI_PERSON.iter().map(|p| p.cat).collect();
        assert_eq!(VICKI_PERSON.len(), 30);
        for p in &VICKI_PERSON {
            assert!(cats.contains(&p.cat));
            assert_eq!(p.pack, DEFAULT_PACK);
        }
        cats.sort_unstable();
        cats.dedup();
        assert_eq!(cats.len(), 30, "one piece per Vicki category");
        for anchor in ANCHORS {
            assert!(VICKI_PERSON.iter().any(|p| (p.cat, p.item) == anchor), "anchor {anchor:08x?} is a Vicki person piece");
        }
    }

    #[test]
    fn seed_is_vickis_base_skin() {
        let seed = seed_person();
        assert_eq!(seed, &VICKI_PERSON[..]);
        let items: Vec<u32> = seed.iter().map(|p| p.item).collect();
        // The four face/hair layers the game's composed looks leave out.
        for c in [0x49ac_91c5u32, 0x4d15_6356, 0xb233_fc57, 0x1036_32d5] {
            assert!(items.contains(&c));
        }
        // The four clothes the base skin leaves out stay out.
        for c in BASE_SKIN_OFF {
            assert!(!items.contains(&c));
        }
        // Hair, brows, brow colour and lashes are person categories.
        for cat in [0x864b_03aeu32, 0x7c50_ad43, 0xbc5d_1108, 0x83a6_64e7] {
            assert!(seed.iter().any(|p| p.cat == cat));
        }
    }

    #[test]
    fn a_look_already_vickis_has_nothing_to_do() {
        let live = live_from(&VICKI_PERSON);
        assert!(is_vicki_face(&live));
        let diff = person_diff(&live, &VICKI_PERSON);
        assert!(diff.is_empty(), "{diff:?}");
    }

    /// 0.10.22: the head is left to Kerosene / the game. A chosen hair, hair colour, hair
    /// layers and headwear are never touched; an empty hair category is NOT filled either.
    #[test]
    fn head_categories_are_never_touched() {
        let mut live = live_from(&VICKI_PERSON);
        live.retain(|&(c, _)| !is_hair_cat(c));
        // No hair and no colour at all: nothing is added for them.
        let diff = person_diff(&live, &VICKI_PERSON);
        assert!(diff.is_empty(), "no hair/colour is ever forced: {diff:?}");
        // Chosen hair, colour, hair layers, headwear and a bandana: none is in add or remove.
        live.push((HAIR_CAT, 0x9908_17b3));
        live.push((HAIR_COLOUR_CAT, 0xafa8_b4c2));
        for cat in [0x38b8_4c7d, 0xcdd4_aeb5, 0x7c36_89dc, 0xb8f8_d0ae, 0x9925_c067] {
            live.push((cat, 0x1111_1111));
        }
        let diff = person_diff(&live, &VICKI_PERSON);
        assert!(diff.is_empty(), "{diff:?}");
        assert!(diff.add.iter().all(|p| !is_hair_cat(p.cat) && p.cat != 0xb8f8_d0ae));
    }

    /// Wrong pieces beside Vicki's own: one remove entry per distinct wrong piece, Vicki's own
    /// never listed; an empty expected set never removes anything from the ped.
    #[test]
    fn wrong_pieces_beside_vickis_are_removed_once_and_never_without_expected() {
        let cat = 0x7c50_ad43;
        let own = VICKI_PERSON.iter().find(|p| p.cat == cat).unwrap().item;
        let live = vec![(cat, own), (cat, 0x2e50_b2e8), (cat, 0x2e50_b2e8)];
        let expected = [p(cat, own)];
        let diff = person_diff(&live, &expected);
        assert!(diff.add.is_empty(), "{diff:?}");
        assert_eq!(diff.remove, vec![(cat, 0x2e50_b2e8)]);
        let diff = person_diff(&live, &[]);
        assert!(diff.is_empty(), "nothing expected, nothing taken off: {diff:?}");
    }

    /// A story outfit on Lucia's face (the 2026-12-18 kind-3 looks): Vicki's body/face layers are
    /// there, Lucia's brows `2e50b2e8`, brow colour `776b20b8` and lashes `5305781b` are on top,
    /// and the head (hair/hair colour) is another character's. Vicki's three face layers come
    /// back and Lucia's three are taken off; the head is not touched at all.
    #[test]
    fn regression_story_outfit_on_lucias_face_restores_vickis_person_categories() {
        let mut live = live_from(&VICKI_PERSON);
        let pos = |live: &mut Vec<Live>, cat: u32, item: u32| {
            let at = live.iter().position(|&(c, _)| c == cat).expect("category present");
            live[at] = (cat, item);
        };
        pos(&mut live, 0x7c50_ad43, 0x2e50_b2e8); // Lucia's brows
        pos(&mut live, 0xbc5d_1108, 0x776b_20b8); // Lucia's brow colour
        pos(&mut live, 0x83a6_64e7, 0x5305_781b); // Lucia's lashes
        pos(&mut live, 0x864b_03ae, 0x0c51_7518); // another look's hair
        live.retain(|&(c, _)| c != 0x83bc_550a); // no hair colour
        assert!(!is_vicki_face(&live), "not Vicki's own state");

        let diff = person_diff(&live, &VICKI_PERSON);
        assert!(diff.remove.is_empty(), "{diff:?}");
        let got_add: Vec<u32> = diff.add.iter().map(|p| p.item).collect();
        assert_eq!(got_add, vec![0x4d15_6356, 0x1036_32d5, 0xb233_fc57]);
        assert!(diff.add.iter().all(|p| !is_hair_cat(p.cat)), "{diff:?}");

        // Second pass: Vicki's pieces are on beside the wrong ones; only the wrong ones come off.
        for e in &diff.add {
            live.push((e.cat, e.item));
        }
        let diff = person_diff(&live, &VICKI_PERSON);
        let mut got_remove = diff.remove.clone();
        got_remove.sort_unstable();
        let mut want_remove = vec![
            (0x7c50_ad43, 0x2e50_b2e8),
            (0xbc5d_1108, 0x776b_20b8),
            (0x83a6_64e7, 0x5305_781b),
        ];
        want_remove.sort_unstable();
        assert_eq!(got_remove, want_remove);
        assert!(diff.add.is_empty());
        for &(cat, item) in &diff.remove {
            live.retain(|&x| x != (cat, item));
        }
        assert!(is_vicki_face(&live));
        assert!(person_diff(&live, &VICKI_PERSON).is_empty());
        // The hair/hair colour the look carried are still there, untouched.
        assert!(live.contains(&(0x864b_03ae, 0x0c51_7518)));
    }

    /// After the pass the live look is Vicki's again (ancestor state) and a second pass is a
    /// no-op: no loop.
    #[test]
    fn pass_is_idempotent_and_restores_vicki_face() {
        let mut live = live_from(&VICKI_PERSON);
        live[27] = (0x7c50_ad43, 0x2e50_b2e8);
        let diff = person_diff(&live, &VICKI_PERSON);
        assert!(!diff.is_empty());
        assert!(!is_vicki_face(&live));
        for e in &diff.add {
            live.push((e.cat, e.item));
        }
        let diff = person_diff(&live, &VICKI_PERSON);
        for &(cat, item) in &diff.remove {
            live.retain(|&x| x != (cat, item));
        }
        assert!(is_vicki_face(&live));
        assert!(person_diff(&live, &VICKI_PERSON).is_empty());
    }

    /// A look with no body at all (clothes only): every Vicki face/body category is missing and
    /// gets her piece (28; hair and hair colour are never added); the outfit's pieces are untouched.
    #[test]
    fn bodiless_look_gets_every_vicki_person_piece() {
        let live = vec![(0x1d4c_528a, 0x1111_1111), (0x9173_11a8, 0x2222_2222), (0x1b2a_e76c, 0x222a_479c)];
        let diff = person_diff(&live, &VICKI_PERSON);
        assert!(diff.remove.is_empty());
        assert_eq!(diff.add.len(), 28);
        assert!(!diff.add.iter().any(|p| is_hair_cat(p.cat)));
        assert!(!diff.add.iter().any(|p| p.cat == 0x1d4c_528a || p.cat == 0xb7f3_eca1 || p.cat == 0x1b2a_e76c));
    }

    /// The outfit's nails/piercings and the player's head stay: only face/body mismatches
    /// against the snapshot are fixed.
    #[test]
    fn snapshot_keeps_face_body_and_the_outfits_accessories() {
        let snapshot: Vec<PersonPiece> = VICKI_PERSON.iter().copied().filter(|p| !is_hair_cat(p.cat)).collect();
        let mut live = live_from(&snapshot);
        live.push((HAIR_CAT, 0x9908_17b3)); // chosen hair (live only)
        live.push((HAIR_COLOUR_CAT, 0xafa8_b4c2)); // chosen colour
        live.push((0xb7f3_eca1, 0x4110_2f7b)); // nails from the outfit
        live.push((0x1b2a_e76c, 0x222a_479c)); // piercings
        assert!(is_vicki_face(&live));
        assert!(person_diff(&live, &snapshot).is_empty());

        // A story look replaces the face: snapshot brows come back, not Lucia's.
        let at = live.iter().position(|&(c, _)| c == 0x7c50_ad43).unwrap();
        live[at] = (0x7c50_ad43, 0x2e50_b2e8);
        let diff = person_diff(&live, &snapshot);
        assert!(diff.add.iter().any(|p| p.cat == 0x7c50_ad43 && p.item == 0xb233_fc57));
        assert!(diff.remove.is_empty(), "{diff:?}");
        live.push((0x7c50_ad43, 0xb233_fc57));
        let diff = person_diff(&live, &snapshot);
        assert!(diff.remove.contains(&(0x7c50_ad43, 0x2e50_b2e8)));
        assert!(!diff.remove.contains(&(0x7c50_ad43, 0xb233_fc57)));
    }

    /// Every one of Vicki's 28 face/body person pieces is reachable by the person pass.
    #[test]
    fn every_person_piece_is_put_on_when_missing() {
        let live = vec![(0x1d4c_528a, 0x1111_1111), (0x9173_11a8, 0x2222_2222)];
        let diff = person_diff(&live, &VICKI_PERSON);
        assert!(diff.remove.is_empty());
        assert_eq!(diff.add.len(), 28, "all 28 face/body person pieces are put on");
        for p in VICKI_PERSON.iter().filter(|p| !is_hair_cat(p.cat)) {
            assert!(diff.add.contains(p), "{:08x}:{:08x} is not put on", p.cat, p.item);
            assert_eq!(pack_arg(p.pack), 0);
        }

        for e in VICKI_PERSON.iter().filter(|p| !is_hair_cat(p.cat)) {
            let mut live: Vec<Live> = VICKI_PERSON.iter().map(|p| (p.cat, p.item)).collect();
            live.retain(|&(c, i)| !(c == e.cat && i == e.item));
            let diff = person_diff(&live, &VICKI_PERSON);
            assert_eq!(diff.add.len(), 1, "{:08x}:{:08x} alone goes on", e.cat, e.item);
            assert_eq!(diff.add[0], *e);
            assert!(diff.remove.is_empty());
        }

        let mut live: Vec<Live> = VICKI_PERSON.iter().map(|p| (p.cat, p.item)).collect();
        for &(cat, item) in &[(0x7c50_ad43, 0x2e50_b2e8), (0xbc5d_1108, 0x776b_20b8), (0x83a6_64e7, 0x5305_781b)] {
            if let Some(at) = live.iter().position(|&(c, _)| c == cat) {
                live[at] = (cat, item);
            }
        }
        let diff = person_diff(&live, &VICKI_PERSON);
        assert_eq!(diff.add.len(), 3);
        for p in &diff.add {
            assert!(!diff.remove.iter().any(|&(c, i)| c == p.cat && i == p.item), "Vicki's own piece is never in remove");
        }
    }

    #[test]
    fn pack_argument_maps_default_pack_to_zero() {
        assert_eq!(pack_arg(DEFAULT_PACK), 0);
        assert_eq!(pack_arg(0x0265_94cd), 0x0265_94cd);
        assert_eq!(pack_arg(0), 0);
    }

    /// 0.1.4-native: the body-shape (fitness) slot is never part of Vicki's person table and
    /// the person diff never adds or removes it, whatever piece live holds.
    #[test]
    fn fitness_shape_is_never_touched_by_the_person_diff() {
        assert!(VICKI_PERSON.iter().all(|p| p.cat != SHAPE_CAT));
        let mut live = live_from(&VICKI_PERSON);
        live.push((SHAPE_CAT, 0x1234_5678)); // a non-default (fit) shape piece
        let diff = person_diff(&live, &VICKI_PERSON);
        assert!(diff.is_empty(), "{diff:?}");
        assert!(diff.remove.iter().all(|&(c, _)| c != SHAPE_CAT));
        assert!(diff.add.iter().all(|p| p.cat != SHAPE_CAT));
    }

    /// Fitness body layers: a non-stock Vicki body variant is adopted; Lucia's and Jason's own
    /// stock body pieces are not.
    #[test]
    fn body_variants_are_adopted_but_the_other_leads_bodies_are_not() {
        for item in FOREIGN_BODY {
            assert!(!body_adoptable(item), "{item:08x} is a stock lead body");
        }
        for item in [VICKI_PERSON[0].item, VICKI_PERSON[1].item, 0x1234_5678] {
            assert!(body_adoptable(item), "{item:08x} is a Vicki body variant");
        }
        assert!(!body_adoptable(0));
    }

    /// A reset to a stock default shape is told apart from a new fitness shape.
    #[test]
    fn shape_reset_only_catches_a_fall_back_to_a_default_shape() {
        assert!(shape_reset(0x60b2_aa8f, 0x1234_5678)); // Vicki's default overwrote a fit shape
        assert!(shape_reset(0x9d40_f390, 0x1234_5678)); // Lucia's default
        assert!(!shape_reset(0x2345_6789, 0x1234_5678)); // another fit shape: the game moved on
        assert!(!shape_reset(0x9d40_f390, 0x60b2_aa8f)); // default to default
        assert!(!shape_reset(0x1234_5678, 0x1234_5678)); // unchanged
    }
}
