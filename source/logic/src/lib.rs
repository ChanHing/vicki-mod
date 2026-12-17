//! Pure outfit-merge decisions of the Vicki Mod: how a look's pieces are classified, whether a
//! story outfit is merged onto Vicki's base skin, and what the made look is composed of.
//!
//! No Windows API and no game memory: this crate is compiled into the DLL (so the rules the
//! game runs are the rules the tests cover) and tested on the host with `cargo test -p
//! vicki-logic`. The cases in `tests` fix regressions seen in play, chiefly 0.10.5 and 0.10.7:
//! a composed outfit on Vicki's own body with one or two garments (a mask added to her look)
//! was refused by the three-garment rule, while the rule was meant for outfits built on
//! Lucia's own body.

use std::sync::OnceLock;

/// A piece of a look: (component hash, wardrobe/variant hash). Both must match: the same
/// component with another variant is another piece (never compare by component alone).
pub type Piece = (u32, u32);
pub type Pieces = Vec<Piece>;

/// Vicki's base skin is one look more than the game gives her (number 15, after her 0 to 14),
/// made of her last look without its clothes and without her lipstick layer. The four: the
/// bottoms `5981b546` and `54451fcd`, the mesh shrug `11a1bdcf`, the heels `b9871841`. NOT
/// `4ddc4266`: the Darner builds' rule switched it off too ("her lipstick layer", for a pale
/// patch on the upper lip), and test 1 of 2026-12-06 left it out: the colour on her nipples
/// and between her legs was gone with it (the user; look 14 with the piece, on the same CNF
/// 1.2.0, has the colour and clean lips). It is the colour layer of those places as well as
/// of the lips, as the first reading of 2026-12-02 had it ("the chest's surface"), and the
/// version the user chose then (test E) kept it.
pub const BASE_SKIN_OFF: [u32; 4] = [0x5981_b546, 0x5445_1fcd, 0x11a1_bdcf, 0xb987_1841];

/// Lucia's own body parts (bodypart components of her wardrobe that cs_vicki's has not).
#[rustfmt::skip]
pub const LUCIA_BODY: [u32; 28] = [
    0x0156_dbab, 0x06be_d6f8, 0x07d2_7af3, 0x144e_6ee3, 0x1c2a_333b, 0x1da9_07af, 0x202c_c73f, 0x343c_3d48,
    0x4086_335a, 0x492e_ee75, 0x4940_0ca6, 0x5ba5_864b, 0x5ca5_6403, 0x5f68_91a8, 0x6675_a3a8, 0x998d_7603,
    0x9b09_8d4e, 0xa4ee_28a8, 0xabc6_37da, 0xb669_3d58, 0xc4a5_0ff5, 0xc692_bc3f, 0xcd0b_9b15, 0xdc18_0dce,
    0xdd50_0b66, 0xdde9_3772, 0xf058_5a87, 0xf4bb_0664,
];

/// Our own list of which of Lucia's pieces are what (made on 2026-12-03 from our catalogues;
/// a letter and a component hash a line). In the DLL, nothing is read at run time.
pub const WEAR_PIECES: &str = include_str!("../data/wear-pieces.txt");
/// Our own list of Lucia's full-body pieces (a dress or a jumpsuit), one component a line.
pub const DRESS_PIECES: &str = include_str!("../data/dress-pieces.txt");

/// 0.10.0 (direction A): an outfit built on Lucia's own body is merged onto Vicki's base skin
/// even without a full-body garment (dress/jumpsuit) when it carries at least this many of
/// Lucia's garments. Kerosene's Wardrobe rebuilds the look from the character's inventory
/// worn items, so every change arrives as such a composed outfit; requiring a dress there
/// would drop every change.
pub const MIN_MERGE_GARMENTS: usize = 3;

/// `has_vicki_body`: at least this many of Vicki's base skin's pieces make a look already
/// carry a body to show.
pub const VICKI_BODY_MIN: usize = 4;

/// The lists read, sorted and deduplicated: g Lucia's clothing, b her body parts, h her hair,
/// and the full-body pieces (each a component hash).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WearLists {
    pub garment: Vec<u32>,
    pub body: Vec<u32>,
    pub hair: Vec<u32>,
    pub dress: Vec<u32>,
}

impl WearLists {
    /// Reads the two lists as the DLL has them (same parsing as 0.10.0-0.10.8: lines starting
    /// with `#` are skipped; `g`/`b`/`h` and a hex component on wear lines, a hex component on
    /// dress lines).
    pub fn from_text(wear: &str, dress: &str) -> WearLists {
        let mut lists = WearLists { garment: Vec::new(), body: Vec::new(), hair: Vec::new(), dress: Vec::new() };
        for line in wear.lines() {
            let mut words = line.split_whitespace();
            let (Some(letter), Some(hash)) = (words.next(), words.next()) else { continue };
            let Ok(hash) = u32::from_str_radix(hash, 16) else { continue };
            match letter {
                "g" => lists.garment.push(hash),
                "b" => lists.body.push(hash),
                "h" => lists.hair.push(hash),
                _ => {}
            }
        }
        for line in dress.lines() {
            let line = line.trim();
            if line.starts_with('#') {
                continue;
            }
            if let Ok(hash) = u32::from_str_radix(line, 16) {
                lists.dress.push(hash);
            }
        }
        for list in [&mut lists.garment, &mut lists.body, &mut lists.hair, &mut lists.dress] {
            list.sort_unstable();
            list.dedup();
        }
        lists
    }

    /// The lists shipped in the DLL.
    pub fn shipped() -> WearLists {
        WearLists::from_text(WEAR_PIECES, DRESS_PIECES)
    }
}

static WEAR_LISTS: OnceLock<WearLists> = OnceLock::new();

/// The shipped lists, parsed once.
pub fn wear_lists() -> &'static WearLists {
    WEAR_LISTS.get_or_init(WearLists::shipped)
}

/// The pieces of one of the game's outfits sorted by our lists: Lucia's garments (kept), her
/// body (in b or in `LUCIA_BODY`), her hair, and what is in none of our lists (9d40f390, for
/// one, which is in most of her outfits; what it is is not known).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorySort {
    pub garments: Pieces,
    pub body: Pieces,
    pub hair: Pieces,
    pub unlisted: Pieces,
}

/// Classifies each piece into exactly one list, in the order body, garment, hair, unlisted.
pub fn sort_story(pieces: &[Piece], lists: &WearLists) -> StorySort {
    let mut sorted = StorySort { garments: Vec::new(), body: Vec::new(), hair: Vec::new(), unlisted: Vec::new() };
    for &piece in pieces {
        let c = piece.0;
        if lists.body.binary_search(&c).is_ok() || LUCIA_BODY.contains(&c) {
            sorted.body.push(piece);
        } else if lists.garment.binary_search(&c).is_ok() {
            sorted.garments.push(piece);
        } else if lists.hair.binary_search(&c).is_ok() {
            sorted.hair.push(piece);
        } else {
            sorted.unlisted.push(piece);
        }
    }
    sorted
}

/// Whether a piece is one of Lucia's full-body garments (a dress or a jumpsuit, by our
/// catalogue).
pub fn full_body(piece: &Piece, lists: &WearLists) -> bool {
    lists.dress.binary_search(&piece.0).is_ok()
}

/// Whether `pieces` hold at least [`VICKI_BODY_MIN`] of Vicki's base skin's pieces.
pub fn has_vicki_body(pieces: &[Piece], base: &[Piece]) -> bool {
    !base.is_empty() && pieces.iter().filter(|p| base.contains(p)).count() >= VICKI_BODY_MIN
}

/// 0.10.7: whether `pieces` hold most (at least half) of Vicki's base skin: a composed outfit
/// the game already built on Vicki's own body, e.g. a mask or other wardrobe piece added to
/// what she wears. Its other pieces are her own wardrobe and extras, so merging it needs no
/// full-body garment to keep her dressed (the `MIN_MERGE_GARMENTS` rule is for outfits built
/// on Lucia's own body). An empty `base` never counts.
pub fn carries_vicki_body(pieces: &[Piece], base: &[Piece]) -> bool {
    !base.is_empty() && pieces.iter().filter(|p| base.contains(p)).count() * 2 >= base.len()
}

/// What `story_merge` does with an outfit, after it has sorted the pieces: the three outcomes
/// the log distinguishes (two refusals and a merge).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoryGate {
    /// No garment of our catalogue in it: not merged, the worn look stays.
    NoGarments,
    /// `need_full`, no dress/jumpsuit, fewer than [`MIN_MERGE_GARMENTS`] garments and no
    /// Vicki base body in it: not merged, the worn look stays (0.10.5 case).
    TooFewGarments,
    /// Its garments are merged onto Vicki's base skin.
    Merge,
}

/// The merge decision. `base` is only called when the earlier conditions hold (it may read
/// Vicki's base skin), as `story_merge` did before; the checks are the ones of 0.10.7:
/// `need_full && full.is_empty() && garments.len() < MIN_MERGE_GARMENTS &&
/// !carries_vicki_body(pieces)`. `NoGarments` takes precedence over `TooFewGarments`.
pub fn story_gate(
    pieces: &[Piece],
    sorted: &StorySort,
    base: impl FnOnce() -> Pieces,
    need_full: bool,
    lists: &WearLists,
) -> StoryGate {
    if sorted.garments.is_empty() {
        return StoryGate::NoGarments;
    }
    if need_full {
        let full = sorted.garments.iter().any(|p| full_body(p, lists));
        if !full && sorted.garments.len() < MIN_MERGE_GARMENTS && !carries_vicki_body(pieces, &base()) {
            return StoryGate::TooFewGarments;
        }
    }
    StoryGate::Merge
}

/// The pieces the made story look is built from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryComposed {
    /// Vicki's base skin's pieces, then the outfit's garments not already in, then the kept
    /// unlisted extras.
    pub all: Pieces,
    /// 0.10.2: the outfit's unlisted pieces that are not Vicki's own base clothes
    /// (`BASE_SKIN_OFF`) and not already in `all`, kept only for a composed outfit (kind 3):
    /// fingernails and toenails, piercings, accessories the catalogue does not list. A
    /// ready-made look of Lucia's (kind 4) carries her face and body in its unlisted pieces,
    /// which must not come onto Vicki.
    pub extras: Pieces,
}

/// Composes the made story look's piece list (what `story_made` feeds the game's composer).
pub fn compose_story(base: &[Piece], sorted: &StorySort, kind: u32) -> StoryComposed {
    let mut all = base.to_vec();
    for g in &sorted.garments {
        if !all.contains(g) {
            all.push(*g);
        }
    }
    let mut extras: Pieces = Vec::new();
    if kind == 3 {
        for piece in &sorted.unlisted {
            if BASE_SKIN_OFF.contains(&piece.0) || all.contains(piece) {
                continue;
            }
            extras.push(*piece);
            all.push(*piece);
        }
    }
    StoryComposed { all, extras }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Vicki base skin of `n` pieces, like the 32-piece one seen in the 2026-12-16 logs.
    fn base(n: u32) -> Pieces {
        (0..n).map(|i| (0x7000_0000 + i, 0x1000 + i)).collect()
    }

    /// Three garments of our shipped list, none a dress/jumpsuit (all `g`, not in dress).
    const GARMENTS: [Piece; 3] = [(0x0041_0e74, 1), (0x00a6_056c, 2), (0x012d_e0b7, 3)];

    /// The real lists: parsed, sorted, unique, and holding the pieces named in our logs.
    #[test]
    fn shipped_lists_are_parsed_and_sorted() {
        let lists = wear_lists();
        assert!(!lists.garment.is_empty());
        assert!(!lists.body.is_empty());
        assert!(!lists.hair.is_empty());
        assert!(!lists.dress.is_empty());
        for list in [&lists.garment, &lists.body, &lists.hair, &lists.dress] {
            assert!(list.windows(2).all(|w| w[0] < w[1]), "sorted and deduplicated");
        }
        // cb02bf1c: the one garment of the mask look of 0.10.7 (2026-12-16 22:30).
        assert!(lists.garment.binary_search(&0xcb02_bf1c).is_ok());
        // d4b0de98: the jumpsuit, in both the clothing and the full-body list.
        assert!(lists.garment.binary_search(&0xd4b0_de98).is_ok());
        assert!(lists.dress.binary_search(&0xd4b0_de98).is_ok());
        // eaba8bc0: the flashback hoodie (garment, not full-body).
        assert!(lists.garment.binary_search(&0xeaba_8bc0).is_ok());
        assert!(lists.dress.binary_search(&0xeaba_8bc0).is_err());
        // 5981b546: one of the four base-skin-off pieces, in Vicki's own list (v), so unlisted.
        assert!(lists.garment.binary_search(&0x5981_b546).is_err());
        assert!(lists.body.binary_search(&0x5981_b546).is_err());
        assert!(lists.hair.binary_search(&0x5981_b546).is_err());
        assert!(!LUCIA_BODY.contains(&0x5981_b546));
    }

    #[test]
    fn sort_story_classifies_each_piece_once_in_order() {
        let lists = WearLists::from_text(
            "# comment\ng 00000001\nb 00000002\nh 00000003\nv 0000000f\ng 00000006\n",
            "# dress\n00000006\n",
        );
        let pieces = vec![
            (0x0000_0001, 0xa1),              // garment
            (0x0000_0002, 0xa2),              // body by list b
            (LUCIA_BODY[0], 0xa3),            // body by LUCIA_BODY
            (0x0000_0003, 0xa4),              // hair
            (0x0000_000f, 0xa5),              // v: unlisted
            (0x0000_0009, 0xa6),              // unknown: unlisted
            (0x0000_0006, 0xa7),              // garment and full-body
        ];
        let sorted = sort_story(&pieces, &lists);
        assert_eq!(sorted.garments, vec![(1, 0xa1), (6, 0xa7)]);
        assert_eq!(sorted.body, vec![(2, 0xa2), (LUCIA_BODY[0], 0xa3)]);
        assert_eq!(sorted.hair, vec![(3, 0xa4)]);
        assert_eq!(sorted.unlisted, vec![(0xf, 0xa5), (9, 0xa6)]);
        assert_eq!(sorted.garments.len() + sorted.body.len() + sorted.hair.len() + sorted.unlisted.len(), pieces.len());
        assert!(full_body(&(6, 0xa7), &lists));
        assert!(!full_body(&(1, 0xa1), &lists));
    }

    #[test]
    fn sort_story_body_wins_over_garment_when_both_lists_hold_the_component() {
        let lists = WearLists::from_text("g 00000005\nb 00000005\n", "");
        let sorted = sort_story(&[(5, 1)], &lists);
        assert_eq!(sorted.body, vec![(5, 1)]);
        assert!(sorted.garments.is_empty());
    }

    #[test]
    fn body_counts_use_exact_pieces_and_their_boundaries() {
        let b = base(32);
        let half: Pieces = b[..16].to_vec();
        let under_half: Pieces = b[..15].to_vec();
        assert!(carries_vicki_body(&half, &b));
        assert!(!carries_vicki_body(&under_half, &b));
        // Same component with another variant does not count.
        let other_variant: Pieces = b[..16].iter().map(|&(c, _)| (c, 0xdead)).collect();
        assert!(!carries_vicki_body(&other_variant, &b));
        // A base of 4: half is exactly 2.
        let small = base(4);
        assert!(carries_vicki_body(&small[..2], &small));
        assert!(!carries_vicki_body(&small[..1], &small));
        assert!(!carries_vicki_body(&small, &[]), "no base read yet never counts");

        // has_vicki_body: 4 pieces, not 3, regardless of the base's size.
        let top4: Pieces = b[..4].to_vec();
        assert!(has_vicki_body(&top4, &b));
        assert!(!has_vicki_body(&b[..3], &b));
        assert!(!has_vicki_body(&top4, &[]));
    }

    /// 0.10.5 (2026-12-16 22:30): an outfit on Vicki's own body (32 base pieces) plus one
    /// garment cb02bf1c was refused by the three-garment rule. 0.10.7 merges it.
    #[test]
    fn regression_0_10_7_single_garment_on_vicki_body_merges() {
        let lists = wear_lists();
        let base = base(32);
        let mut pieces = base.clone();
        pieces.push((0xcb02_bf1c, 0x1234));
        let sorted = sort_story(&pieces, lists);
        assert_eq!(sorted.garments, vec![(0xcb02_bf1c, 0x1234)]);

        // Without knowing Vicki's base body this is the 0.10.5 refusal.
        let refused = story_gate(&pieces, &sorted, Pieces::new, true, lists);
        assert_eq!(refused, StoryGate::TooFewGarments);
        // With Vicki's base skin read, it merges (0.10.7).
        let merged = story_gate(&pieces, &sorted, || base.clone(), true, lists);
        assert_eq!(merged, StoryGate::Merge);
    }

    /// An outfit built on Lucia's own body (her body parts, one garment, no dress/jumpsuit)
    /// is still refused by the three-garment rule: it carries no Vicki base body.
    #[test]
    fn regression_0_10_5_lucia_body_single_garment_is_still_refused() {
        let lists = wear_lists();
        let pieces = vec![(LUCIA_BODY[0], 1), (0x0041_0e74, 2)];
        let sorted = sort_story(&pieces, lists);
        assert_eq!(sorted.body, vec![(LUCIA_BODY[0], 1)]);
        assert_eq!(sorted.garments, vec![(0x0041_0e74, 2)]);
        let gate = story_gate(&pieces, &sorted, || base(32), true, lists);
        assert_eq!(gate, StoryGate::TooFewGarments);
    }

    #[test]
    fn story_gate_thresholds_and_precedence() {
        let lists = wear_lists();
        let b = base(32);
        let garment = |n: usize| -> Pieces { vec![GARMENTS[n]] };
        let garments = |n: usize| -> Pieces { GARMENTS[..n].to_vec() };

        // No garment at all: NoGarments, even when the look holds Vicki's base body.
        let mut vicki = b.clone();
        vicki.push((0x1234_5678, 9));
        let sorted = sort_story(&vicki, lists);
        assert!(sorted.garments.is_empty());
        assert_eq!(story_gate(&vicki, &sorted, || b.clone(), false, lists), StoryGate::NoGarments);
        assert_eq!(story_gate(&vicki, &sorted, || b.clone(), true, lists), StoryGate::NoGarments);

        // Two garments, no Vicki body, no full-body piece, need_full: refused.
        let two = garments(2);
        let sorted = sort_story(&two, lists);
        assert_eq!(story_gate(&two, &sorted, || b.clone(), true, lists), StoryGate::TooFewGarments);

        // Three garments: merged.
        let three = garments(3);
        assert_eq!(sort_story(&three, lists).garments.len(), 3);
        assert!(sort_story(&three, lists).garments.iter().all(|p| !full_body(p, lists)));
        let sorted = sort_story(&three, lists);
        assert_eq!(story_gate(&three, &sorted, || b.clone(), true, lists), StoryGate::Merge);

        // One garment that is a dress/jumpsuit: merged without Vicki's body.
        let dress = vec![(0xd4b0_de98, 7)];
        let sorted = sort_story(&dress, lists);
        assert_eq!(sorted.garments.len(), 1);
        assert!(full_body(&dress[0], lists));
        assert_eq!(story_gate(&dress, &sorted, || b.clone(), true, lists), StoryGate::Merge);

        // need_full == false (the flashback path): one garment is merged.
        let one = garment(0);
        let sorted = sort_story(&one, lists);
        assert_eq!(story_gate(&one, &sorted, || b.clone(), false, lists), StoryGate::Merge);
    }

    /// The base-skin reader is only called when the earlier conditions hold (calling it may
    /// make and read Vicki's base look, which must not happen on every outfit).
    #[test]
    fn story_gate_reads_the_base_only_when_needed() {
        let lists = wear_lists();
        let one = vec![(0x0041_0e74, 1)];
        let sorted = sort_story(&one, lists);
        let mut called = false;
        assert_eq!(
            story_gate(&one, &sorted, || {
                called = true;
                base(32)
            }, true, lists),
            StoryGate::TooFewGarments
        );
        assert!(called);

        // A full-body garment settles it before the base is read.
        let dress = vec![(0xd4b0_de98, 7)];
        let sorted = sort_story(&dress, lists);
        let mut called = false;
        assert_eq!(
            story_gate(&dress, &sorted, || {
                called = true;
                base(32)
            }, true, lists),
            StoryGate::Merge
        );
        assert!(!called);

        // Three garments settle it too.
        let three: Pieces = GARMENTS.to_vec();
        let sorted = sort_story(&three, lists);
        let mut called = false;
        assert_eq!(
            story_gate(&three, &sorted, || {
                called = true;
                base(32)
            }, true, lists),
            StoryGate::Merge
        );
        assert!(!called);
    }

    #[test]
    fn compose_keeps_extras_only_for_composed_outfits() {
        let lists = WearLists::from_text("g 00000001\nh 00000003\n", "00000009\n");
        // Base: a, plus one of the base-skin-off pieces (5981b546).
        let base = vec![(0xa, 1), (BASE_SKIN_OFF[0], 1)];
        let pieces = vec![
            (0x0000_0001, 11),            // garment
            (0xa, 1),                     // already in the base: not added twice
            (0x0000_0003, 12),            // hair: never added
            (0x0000_0007, 13),            // unlisted extra (kind 3 only)
            (BASE_SKIN_OFF[0], 14),       // base-skin-off piece left out even as extra
            (0x0000_0001, 11),            // a second time: once only
        ];
        let sorted = sort_story(&pieces, &lists);

        let composed = compose_story(&base, &sorted, 3);
        assert_eq!(composed.all, vec![(0xa, 1), (BASE_SKIN_OFF[0], 1), (1, 11), (7, 13)]);
        assert_eq!(composed.extras, vec![(7, 13)]);

        // A ready-made look of Lucia's (kind 4) takes no unlisted pieces at all.
        let ready = compose_story(&base, &sorted, 4);
        assert_eq!(ready.all, vec![(0xa, 1), (BASE_SKIN_OFF[0], 1), (1, 11)]);
        assert!(ready.extras.is_empty());
    }

    /// 0.10.2 (2026-12-15 22:53): the story outfit's unlisted nails 41102f7b and 4f4a1246 were
    /// dropped, so wardrobe changes of nails never showed; a composed outfit keeps them, a
    /// ready-made one (Lucia's face and body among its unlisted pieces) must not.
    #[test]
    fn regression_0_10_2_composed_outfits_keep_nails_ready_made_do_not() {
        let lists = wear_lists();
        let base = base(16);
        let nails = vec![(0x4110_2f7b, 0x55), (0x4f4a_1246, 0x56)];
        let sorted = sort_story(&nails, lists);
        assert_eq!(sorted.unlisted, nails);
        assert!(sorted.garments.is_empty() && sorted.body.is_empty() && sorted.hair.is_empty());
        let composed = compose_story(&base, &sorted, 3);
        assert_eq!(composed.extras, vec![(0x4110_2f7b, 0x55), (0x4f4a_1246, 0x56)]);
        let ready = compose_story(&base, &sorted, 4);
        assert!(ready.extras.is_empty());
        assert!(ready.all.iter().all(|p| p.0 != 0x4110_2f7b && p.0 != 0x4f4a_1246));
    }

    /// Every base piece is copied by value with its variant; the base list itself is not
    /// modified by composition.
    #[test]
    fn compose_does_not_modify_the_base_and_keeps_piece_variants() {
        let base = vec![(0xa, 1), (0xb, 2)];
        let sorted = StorySort {
            garments: vec![(0xc, 3), (0xb, 2)],
            body: vec![],
            hair: vec![],
            unlisted: vec![],
        };
        let before = base.clone();
        let composed = compose_story(&base, &sorted, 3);
        assert_eq!(base, before);
        assert_eq!(composed.all, vec![(0xa, 1), (0xb, 2), (0xc, 3)]);
    }
}
