# vicki-mod-opt — release history

Archive of all release notes for the build. The [README](../README.md) keeps
only the latest release and its diff from the previous version; each new
release moves the older notes here.

## Package compatibility: larp-more-better v0.8.1 (no DLL change)

The 0.10.28 DLL is unchanged. Added `Install for larp-more-better.cmd` and
install instructions for larp-more-better v0.8.1: its native mod loader reads
`root\mods`, `bin\mods` and `%LOCALAPPDATA%\larp\mods` (first filename wins),
loading non-proxy DLLs after the GTA VI 1.0.2.1 image is mapped and before
its code runs. `vicki-mod.dll` therefore works there with no renaming and no
launcher toggle; Kerosene can stay installed.

## 0.10.32

Stale local-player pointer (transferred saves / Kerosene rebuilds):

- The game's cached `local_player()` pointer (`game+0xAB56E38`) can lag
  behind after a save is imported or transferred and name a ped that is not
  of Lucia's model (or an abandoned ped). `dress_player()` then found no
  player ped, `Waiting::Ped` polled for 3000 ms and gave up (`the game's own
  look stays until the next request`), and the person pass / self-test
  skipped the live read for that tick.
- Each lead now remembers the last ped the dress hook saw that is a ped of
  its model (`note_ped`, only when it passes the same `of_lead_model` check
  as before; refreshed on every dress event and on a fresh `local_player()`
  match, cleared when a session starts, kept at most 120 s). `player_ped()`
  falls back to it while `local_player()` names another ped, and logs once
  per 10 s which ped it is following instead. It never falls back to a ped
  of another model (the 0.10.27 / 0.10.29 rule still holds).

## 0.10.31

Hotfix for VODKA hosts (0.10.30's game lookup missed the game there):

- Under VODKA the game image is mapped as a renamed module
  (`larp-image-<hash>.dll`), not `game_scarlett_master.exe`, so 0.10.30's
  `GetModuleHandleW("game_scarlett_master.exe")` fast path always missed.
  `find_game()` now also walks the loader's module list (Toolhelp snapshot)
  and accepts a module by `wears::code_ready` alone (the game's code at the
  hook sites), without depending on its name or PE header. The address-space
  scan remains the last resort.
- The log buffer is now also flushed by a 250 ms background thread: lines
  queued while the worker is waiting (e.g. `game found at ...`) appear in
  `vicki-mod.log` right away instead of staying in memory until the next
  log line. A `still looking for the game image 10 s after load` line marks
  a worker stuck before the game was found.
- Compatibility notes: VODKA keeps F5-F10 for itself (F5 force on-foot), so
  under VODKA pick another menu key in `vicki-mod.ini` (e.g. `menu_key = Home`).
  A save transferred from another setup can carry a look with no head/body
  (invisible Lucia); Kerosene's Restore Character / failsafe repairs it, and
  a fresh save made after that stores the repaired look.

## 0.10.30

Performance iteration on top of 0.10.29 (normal behaviour unchanged):

- `metaped::live` reads a MetaPed look in blocks: all block pointers in one
  read, each block's three entries (0x78 bytes) in one read, and a piece's item
  + category (contiguous at +0x50/+0x54) in one 8-byte read — about 60% fewer
  `ReadProcessMemory` calls per look than the old per-pointer / per-field reads.
- `person_tick` reads the live look once per tick (`live_now`, from
  `player_ped()`); the self-test, self-heal, face-off check and queued pass
  reuse that read when they are about the same ped (was up to 5–6 full reads
  per tick).
- Starting game lookup asks the loader first: `GetModuleHandleW(
  "game_scarlett_master.exe")` + PE header + hook-byte check; the address-space
  scan stays as the fallback for a manually mapped image.
- UI thread: the Xbox pad is polled every fourth frame (~64 ms) instead of
  four XInput calls every 16 ms; the game window handle is cached and refreshed
  at most once a second (or when `IsWindow` says it died) instead of running
  `EnumWindows` every frame while the menu is open.
- `settings::reload()` skips reading and parsing `vicki-mod.ini` when its
  modification time and length are unchanged; the menu's own `save()` clears
  the stamp so its writes are always read back.
- 11 host tests, `cargo check` clean, DLL 578,048 B (stripped).
- Docs: compatibility notes for VISE, kerosene-protagonist-extra (overlapping
  Vicky provider) and Modmee character editor (F5 key clash).

## 0.10.29

Low-risk hardening and cleanup (normal path unchanged):

- Never touch another character's ped, part 2: the queued person pass with
  `ped == 0` (the build hook) resolved through
  `player_ped().or_else(local_player)`. If the player switched to Jason before
  the pass ran, `local_player` named his ped and the pass would have put
  Vicki's 28 face/body pieces onto him. It now resolves only through
  `player_ped()`, and a ped named by the dress hook must still be of the lead's
  own model. The per-tick live snapshot no longer falls back to `local_player`
  either.
- Log header no longer repeats the name (`Vicki Mod Vicki Mod 0.10.29 (...)`):
  `VERSION` is the bare version string; the long changelog blurb is gone from
  the header and the load line reads `Vicki Mod 0.10.29 loaded ...`.
- Dead code removed (~1,600 lines): `watch.rs`, `datapatch.rs`, the four
  `research_*` functions with `each_piece` / `words_around`, `hook::hook_mid`,
  the `[watch]` / `[research]` log partitions and the remote `dump` command.
  `cargo check` clean with 0 warnings.
- Release profile adds `strip = "symbols"`; the DLL is 578,048 B (-1 KB: LTO
  had already dropped the dead code).
- Host tests: 11 (new `person_diff` corner test: duplicate wrong pieces beside
  Vicki's own are removed once; an empty expected set removes nothing).
- `vicki-mod.ini` template notes `lucia_body/jason_body/lucia_moves/jason_moves`
  are kept for old files only and have no effect.
- `dist/for-Darner/` cleaned of the stale debug log and the old third-party
  VODKA zip (moved out of the repository).

## 0.10.28

Fast face restore after the game swaps a face (the "chapter 4 mod not
taking effect" report):

- The log's 16:08 event: a chapter transition dresses the player ped in
  another character's whole look (29 pieces, Lucia's brows/lashes on it).
  The person pass detected the missing face anchors and re-applied, but
  the face stayed wrong for ~6 s while the game's re-dressing burst
  continued and the 28 pieces landed asynchronously - perceived as the
  mod not taking effect.
- 0.10.28: when Vicki's face anchors are off the ped, the pass no
  longer waits for the look burst to settle - it runs at once (every
  ~100 ms while the face is off), so the face snaps back in about a
  second. The pass still only adds the missing pieces and never touches
  the hair.

Everything else is 0.10.27 (never touches another character's ped) /
0.10.26 / 0.10.25 / 0.10.24. 10 host tests, `cargo check` clean.

## 0.10.27

The mod no longer touches Jason (found in the 0.10.26 log, 03:34 onward):

- The 0.10.25 self-heal read the ped through `player_ped().or_else(local_player)`:
  the fallback accepts ANY ped when the local player is another character. With the
  player switched to Jason, `local_player` names Jason's ped, the self-heal saw
  "Vicki's face is off it" and queued a pass that put Vicki's 28 face/body pieces
  onto Jason's ped - the game re-dressed him, the pass re-applied: the constant
  flicker and the broken model the user reported.
- 0.10.27: the self-heal (and the read-only self-test) only ever look at a ped of
  the lead's own model (`player_ped()` alone, no fallback). A ped of another
  character is never touched; the abandoned-ped case the self-heal was also meant
  for is a ped of the lead's model and is still healed.

Everything else is 0.10.26 (refused pieces) / 0.10.25 (self-heal) / 0.10.24
(four hooks, head and dress calls untouched). 10 host tests, `cargo check` clean.

## 0.10.26

Lipstick on peds the game will not dress (found in the 0.10.24/0.10.25 logs):

- On stand-in and rapidly re-dressed peds, Vicki's lipstick (`bb5a1e47:72c83830`) never
  lands: `DirectEquipItem` accepts it, but the piece never shows up on that ped's live
  MetaPed list, so every pass re-added it, the pass gave up after 25 s, and the next outfit
  event started the tug-of-war again (the log's only recurring "add [...]" line).
- 0.10.26: a piece added by a pass that is still missing three seconds later counts as
  refused by the game on that ped; after three refusals the piece is left off that ped for
  30 s (`Unlandable` per ped + piece). The pass then converges ("done") instead of giving
  up, and the log says once "the game will not take Vicki's bb5a1e47:72c83830 onto ped
  ...: left off for 30 s". A piece that lands late is tried again after the cooldown.

Everything else is 0.10.25 (self-heal) / 0.10.24 (four hooks, head and dress calls
untouched). 10 host tests, `cargo check` clean.

## 0.10.25

Self-heal for a lost Vicki face (found in the 0.10.24 log, 21:34 onward):

- The person pass only ran on a queued dress event. A whole look that reaches the live
  MetaPed list without the game's dress hook (a script native, a Kerosene rebuild) left
  the ped's face as another character's with nothing queued — the pass detected the change
  ("live pieces changed") but only logged it. The player's face then stayed wrong until
  the game next dressed that ped.
- The game's cached local-player pointer (`local_player`) went stale after the game
  replaced the player ped: it kept reading an abandoned ped (`0x100030000`, 41 pieces,
  another character's look) for ~3.5 h, so the read-only self-test reported "Vicki face
  anchors missing" 767 times on a ped nobody was dressing any more.
- 0.10.25: when the person-pass queue is empty, the ped the mod follows is missing Vicki's
  face anchors and its look has been quiet for `pass_settle_ms`, a pass is queued for that
  ped (a "self-heal", at most once per 5 s per ped). It heals both cases: the player's face
  after a hook-less whole-look rebuild, and the abandoned ped a stale pointer names (a ped
  of the lead's model wears Vicki's face either way, which also quiets the self-test).
- Log lines for a self-heal pass read "self-heal" instead of "outfit id 0".

Everything else is 0.10.24: four hooks only, head and dress calls untouched, the pass writes
only Vicki's 28 face/body pieces. 10 host tests, `cargo check` clean.

## 0.10.24

Sweep of old instrumentation and leftover interception:

- Removed the dress-wrapper pre-hook (`dress_called`, hooked at the game's
  `WRAPPER_DRESS_SITE`): every dress call now reaches the game with no call-site
  redirection at all. The hook count drops from 9 to 4 (dress entry, build
  entry, session start, every-frame).
- Removed all research/test hooks that were still placed: `piece_added`
  (unconditional add-a-piece log, research test 6/10), `state_finished`
  (test 12), `states_merged` (test 13), `state_put_on` (test 12), and the
  `research` ini key (`ini_version` 9). The old `watch` caller-log (`watch(...)`
  in the dress path) and its `WATCHED`/`APPLIERS` state are gone, as are the
  withdrawn test-2 insist counter (`INSIST`/`insisted`/`against_worn`, `Asked::Weigh`)
  and the `WEARS_LAST`/`EQUIP_ASKED` leftovers.
- The mod now writes to the ped only in the person pass, 28 face/body pieces;
  head categories and all dress calls are untouched.

10 host tests, `cargo check` clean.

## 0.10.23

Removed the last place the mod could intercept the game's dress calls: the
repeated-request de-dupe in `dress_called` (same ped, same non-kind-3 look
within 1 s answered "done" without calling the game) is deleted together with
`WEARS_LAST`, `WEARS_SKIPPED` and `WEARS_RUN` and the session reset of that
state. Kerosene's and the game's single-piece / composed look calls now always
reach the game untouched. Everything else is 0.10.22: the whole head is left to
Kerosene/game, the pass only keeps Vicki's face and body (28 pieces).

## 0.10.22

Full head surrender to Kerosene. The 0.10.21 log (`vicki-mod.log` + `ViceHook.log`)
showed the real mechanism: adding a bandana (`b8f8d0ae:cb81cbef`) via Kerosene's
script piece native removes the main hair `864b03ae` from the live look, and the
person pass's hair guard (last hair/colour memory, empty-window fill, layer
stripping) still chased it — the guard's add at 20:23:32 was wiped by the next
build, the colour fallback was overwritten by the shipped `2ad6cf0d`, and the
script piece add did not queue a pass at all. Per the user's call, everything
on the head that conflicts with Kerosene is removed from the mod:

- Deleted the whole head code from `vicki-logic`: `OTHER_HAIR_CATS`,
  `HAIR_LAYER_CATS`, `HEADWEAR_CATS` (incl. bandanas `b8f8d0ae`), `hair_of`,
  `is_head_cat`, `person_diff_guard` (fallback hair/colour fill and layer
  stripping), and the `extras` field of `PersonDiff`.
- `person_diff` only compares Vicki's face and body; the two head entries in
  `VICKI_PERSON` (hair `864b03ae`, colour `83bc550a`) are skipped and never
  added, removed or replaced. No hair/colour state is kept anywhere.
- `wears.rs`: removed `last_head`, the per-tick hair/colour memory, the
  guard self-trigger, the kind-1 head choice recording, hair/colour/layer
  checks in the self-test (now only reports lost face anchors) and all
  extras handling/logging. Snapshot capture/enforcement is the 28 face/body
  pieces only; a kind-1 choice whose category is not in the snapshot (hair,
  colour, layers, headwear) is dropped untouched.
- `settings.rs`: person-pass/selftest ini docs updated; no new keys.

10 logic tests (`cargo test -p vicki-logic`), `cargo check` clean.

## 0.10.21

Subtraction pass after the 0.10.20 log + Kerosene log: the person pass owned an
"expected hair/colour" while Kerosene's kind-1 single-piece path wrote hair and
hair colour straight onto the live look (`took off [hair] ... went into [hair]`,
`went into [haircolor]`), so the two fought and the 0.10.18/0.10.19 "leave the
head alone" retreat left an empty hair window unfilled (opening / after taking
off glasses -> bald), left foreign hair strands/caps under the hair (half
hair) and never restored a lost colour.

0.10.21 removes the conflicting machinery and replaces it with a structural
guard (`person_diff_guard`):

- Vicki's face and body (the 28 non-head person pieces) are enforced as before.
- A main hair or hair colour already on the ped is never replaced or taken off;
  the player's / Kerosene's choice always wins.
- An EMPTY hair or colour window is filled with the last worn hair/colour
  (remembered with the pass while Vicki's face is in place), else Vicki's
  shipped one — so the opening look and a look rebuild never leave her bald
  and the colour comes back.
- Foreign hair layers (strands/caps and alt/proxy hair/beard) are stripped
  (`extras`), which fixes the "hair only shows half" state.
- Headwear (hats, shades, masks, headphones, piercings, ...) is left alone.
- Removed: hair adoption into the snapshot, snapshot hair/colour, hair-layer
  snapshot capture, `seed_stage_expected`, `person_diff_no_hair`, the 0.10.13
  dual-gender force-equip of kind-1 choices, `hair_own` and `pass_grace_ms`
  (ini version 8). The 0.10.20 fast face restore (batch asset requests,
  `pass_hand_ms` hand dedupe) is kept.
- Self-test now reports: missing face anchors, empty hair/colour window, two
  hairs, leftover hair layers (read-only, never touches the ped).

17 logic tests (`cargo test -p vicki-logic`), `cargo check` clean.

## 0.10.20

Faster face restore after the mod is switched off and on (or after the ped's
MetaPed look is rebuilt). The read-only self-test in the 0.10.19 log showed
Vicki's face anchors missing for ~55 s while the ped still carried Lucia's
brows/lashes. Two causes in the person pass:

- **Asset requests were serialised.** The 500 ms request rate limit shared one
  timestamp across the whole add list, so only the first non-resident piece
  was requested per 500 ms; 28 pieces took about a minute to stream in. Now
  every missing piece is requested in the same pass (the 500 ms limit applies
  to the batch, not to one piece).
- **The outfit queue was flooded.** `DirectEquipItem` applies asynchronously
  (about 25 ms a piece), but the pass re-handed every still-missing piece on
  each 300 ms retry before the previous hand had landed, growing the queue
  faster than the game drained it. Each handed piece is now left alone until
  it shows on the live ped or `pass_hand_ms` (new ini knob, default 1500 ms)
  has passed.

No change to the 0.10.18/0.10.19 root fix: the person pass still never touches
any head-worn category; hair 49ac91c5 applied by a story look during the test
was left alone and the player's own hairstyle (e5b081a3) landed without the
pass reverting it. `ini_version` is 7 (rewrites the ini once to add
`pass_hand_ms`). 20 host tests.

## 0.10.19

Root-fix scope widened from hair to **every head-worn category**. `is_head_cat`
now covers the whole hair family (hair, hair colour, alt/proxy hair, beard,
hair strands/caps and their alt/proxy versions) plus headwear: hair accessories,
hats, helmets, bandanas, headphones, masks, shades, goggles and piercings (with
their alt/proxy versions, 27 categories). `person_diff_no_hair` filters all of
them out of add/remove/extras, snapshot capture skips them, and a kind-1 choice
of any of them is left to the game instead of being adopted or force-equipped.

Vicki's face is deliberately **not** in that set: heads, eyes, eyecaps, lashes,
brows, brow colour, teeth, skin layers and lipstick stay under the person pass,
so her face is still restored on any ped and never replaced by another
character's. A test asserts none of her face pieces or anchors is classified as
head-owned. 20 host tests.

## 0.10.18

Root fix for the whole family of hair bugs (bald window, double bun, lost hair
colour, hair that cannot be changed). 0.10.12–0.10.17 each patched one stage of
the same causal chain — the person pass insisted the ped's hair equal an
"expected" item (seed or snapshot) and added/removed it whenever the live hair
differed. Because the game, Kerosene and the player all change the hairstyle at
the same time, every intermediate state of a hair swap (empty hair category,
two hairs, an asset still loading) was read as a wrong state and "corrected" —
which produced the bald window, forced the shipped double bun back on, locked it
into the snapshot, and stripped a newly chosen hair.

- **The person pass no longer touches any hair category.** The new pure rule
  `person_diff_no_hair` filters the main hair, hair colour and every hair layer
  (strands, caps, alt/proxy hair, beard) out of all three diff lists. The pass
  only enforces Vicki's face and body person pieces. There is no "expected hair"
  any more, so the pass cannot race the game for ownership of the hairstyle —
  no hair is added into an empty swap window and no chosen hair is taken off.
- Snapshot capture, hair adoption, choice adoption and force-equip all skip hair
  categories in root-fix mode; the read-only self-test reports hair state as
  information (not a broken invariant) and still checks Vicki's face anchors.
- `hair_own = on` (default) is the root fix; `hair_own = off` restores the full
  0.10.17 behaviour from the ini without a rebuild, as a safety net.
- 19 host tests (added `root_fix_never_touches_any_hair_category` and
  `root_fix_never_fills_an_empty_hair_window`).

## 0.10.17

Fixed the "bald, then double bun" sequence seen when a composed look changes
Vicki's hairstyle. The 18:56–18:57 log showed the exact chain: a composed look
takes the old hair off before the chosen one lands, leaving the hair category
empty while the ped is already Vicki's face; with no snapshot yet the pass fell
back to the shipped seed and forced the double bun (`49ac91c5`) into that gap.
Its asset was not resident, so the ped was bald for ~50 s (`hair 00000000`), and
once it landed the snapshot captured it as "Vicki's hair" and locked it in — the
self-test flagged `snapshot hair is the shipped double bun 49ac91c5`.

- **Seed stage never forces the shipped hair into an empty hair window.** With
  `hair_own` on (the default), the new pure rule `seed_stage_expected` adopts a
  hair/colour that is present and drops the hair/colour from the expected set
  when the category is empty, so the pass cannot add the double bun to a bald
  ped. The game's composed look supplies the hairstyle and the snapshot then
  captures whichever one the player chose. `hair_own = off` keeps the old fixed
  behaviour. This only removes writes to the ped — it never fights Kerosene.
- 17 host tests (added `seed_stage_never_forces_the_shipped_hair_into_an_empty_hair_window`).

## 0.10.16

Added two maintenance features so a display problem can be diagnosed and
adjusted without rebuilding the DLL and without ever fighting the game /
Kerosene for ownership of the ped.

- **Hot-configurable person pass** in `vicki-mod.ini` (read again every second,
  no restart, no rebuild): `hair_own` (on/off — whether the hairstyle and hair
  colour on Vicki's own face are adopted from the live ped or forced to the
  shipped double bun / colour), `pass_settle_ms` (250), `pass_grace_ms` (300),
  `pass_retry_ms` (300). The timing values that had been hard-coded in
  `wears.rs` are now knobs. `ini_version` bumped to 6 so old files get the new
  keys written once.
- **Read-only self-test** (`selftest = on`, `selftest_ms = 2000`): every two
  seconds it compares the live ped and the snapshot and logs a self-explaining
  line when an invariant breaks — snapshot hair locked to the shipped double
  bun, two hairs on one ped, a lost Vicki face anchor, leftover hair
  strands/caps, or a hair/colour that differs from the snapshot. It only reads
  MetaPed state and writes a log line; it never equips, removes or changes the
  ped, so it cannot conflict with Kerosene. A healthy "OK" line is written
  rarely (every 20th run) to keep the log budget free.
- Deliberately NOT added: automatic snapshot rollback and a menu undo key —
  both would write to the ped and could fight Kerosene's whole-look rebuilds.
  16 host tests pass; no logic-table changes.

## 0.10.15

The double bun still appeared inside tasks ("在任务里双丸子头出现了") in the
2026-12-19 18:28 log. The 18:18:33 task look was on Vicki's own face (all three
anchors present), but the snapshot could not be captured: the live hair colour
`83bc550a:6fce18c7` did not match the shipped `2ad6cf0d`, so capture failed
(`0/30 captured`). The pass fell back to the seed and force-added the shipped
double bun `49ac91c5` over the hair the player/task look already had
(`add [864b03ae:49ac91c5]`). At 18:23:54 the bun finally landed and was captured
as "Vicki's hair", locking it in for every later task look.

- The hair colour, like the hairstyle, is player-owned. Snapshot capture now
  copies whichever hair and colour are live in those two categories instead of
  requiring the shipped items, so a task look with a different colour can no
  longer block capture and push the pass back to the seed.
- Before a snapshot exists, the seed's shipped hair/colour is adopted from the
  live ped too: the double bun is never forced onto a ped that already carries
  a chosen hair.
- A colour changed inside a composed look is adopted into the snapshot on
  Vicki's own face, the same way a hair is, so it is not reverted later.
- 16 host tests pass (new: `hair_and_colour_are_the_players_categories_not_the_shipped_items`).

## 0.10.14

The shipped double bun kept coming back ("老是显示双丸子头") in the
2026-12-19 18:07 log. The player changes hair in the barber / Kerosene, but
that change is applied inside a composed look (kind 3) — it never reaches the
kind-1 `person_choices` path (which clears its queue on kind 3). The person pass
therefore kept treating the snapshot's `49ac91c5` as the expected hair and
re-added it every tick (`add [864b03ae:49ac91c5]`), undoing the player's choice.

- The hairstyle is now player-owned: while the ped is in Vicki's own face state
  (all three anchors), the single hair it carries is adopted as Vicki's hair
  into the snapshot, with its strands/caps. A story/wardrobe outfit, whose face
  is not Vicki's, never adopts a hair — the pass still restores Vicki's face.
- The initial snapshot captures whichever hair is on Vicki's own ped instead
  of requiring the shipped `49ac91c5`, so a choice made before capture is kept.
- `hair_of` reports no hair while two are briefly on the ped mid-look, so a
  half-applied change is never locked into the snapshot. The pending pass is
  re-run at once from the updated snapshot so the old hair is not put back.
- 15 host tests (adds `hair_change_on_vickis_face_is_adopted_not_reverted` and
  `hair_of_is_none_while_two_hairs_are_on_the_ped`).

## 0.10.13

Hairstyle fixes from the 2026-12-19 17:26–17:29 log (VODKA 0.8.1, Kerosene
0.13.x):

- A hairstyle the game was asked to put on (barber or Kerosene's catalog, a
  kind-1 request) now goes on even when the game's own equip never lands — the
  same dual gender-key fallback the person pass already uses for Vicki's own
  pieces. Before, the choice was dropped and the old hair restored, which read
  as "cannot change hairstyle".
- The pass no longer mistakes its own `DirectEquipItem` calls for player
  choices (they come back through the dress hook as kind-1 requests from
  outside the game). That also stops the 2.5 s wait being reset every time the
  pass re-adds a person piece.
- A composed look is applied piece by piece. The pass now waits for a quiet
  moment in the live MetaPed list before restoring Vicki's pieces, instead of
  adding her hair into the middle of the game's burst (half-applied hair).
- Hair strands and caps are part of the hairstyle. The snapshot now carries
  them when Vicki's ped has them, and a chosen catalog hairstyle's layers are
  adopted with it; strands/caps of another look are still taken off.
- 13 host tests in `source/logic` (one new: snapshot hair layers are kept and
  restored).

## 0.10.11

Compatibility release, no code change to the person pass itself:

- Verified against **VODKA 0.8.1** and **Kerosene 0.13.5** (both current, both on
  GTA VI 1.0.2.1 — the game executable this mod hooks is unchanged, so every
  MetaPed address and offset holds: ECS `+0x9c`, MetaPed count `+0x160`,
  `BuildItemKey` 0x01A67930, `DirectEquipItem` 0x019E4E60, `RemoveMetaPedItem`
  0x019E50C0, the component layout and the key format).
- Kerosene 0.13.x rebuilds a whole look through the game's own outfit builder
  (`_REQUEST_OUTFIT_COLLECTION`) when clothes change; the person pass already
  waits for the piece burst to settle (350 ms of quiet) and then re-applies
  Vicki's person pieces, so the two mods no longer fight over the ped.
- Kerosene 0.13.1+'s Wear Their Look keeps a look's face and body and is now
  safe to use with this mod (the person pass puts Vicki's own face, hair and
  body back on the ped); Model Changer still is not — a model change replaces
  the body the look is built on.
- VODKA 0.8.x's launcher loads DLLs only from System32 (0.8.1 fixed the
  launcher startup crash on proxy DLLs beside vodka.exe); the mod stays in the
  mods folder, as `Install for VODKA.cmd` does.

## 0.10.10

The old direction — composing a "made look" offline (Vicki's base32 + the
outfit's garments + unlisted extras, hand-kept piece lists and merge rules) —
is retired. It kept colliding with the game's own MetaPed categories: two
pieces of one category (the outfit's hair over Vicki's), a wrong face layer
(Lucia's brows over Vicki's), or a missing hair after a kind-4 look, which
showed as baldness, wrong hair colour and outfits that did not take.

0.10.10 does what Kerosene does (its `metaped.cpp` / `looks.cpp`, read against
the same 1.0.2.1 executable): the game's own outfit is let through as it is,
and the live ped's MetaPed components are then compared category by category
with Vicki's own person pieces — her 30 person categories captured from her
live ped while she is in her own state (face anchors: brows, brow colour,
lashes). One piece per category. Wrong pieces are taken off with the game's
own `RemoveMetaPedItem`; missing ones are put on with `BuildItemKey` +
`IsMetaPedAssetResident` / `RequestMetaPedAsset` + `DirectEquipItem`
(mode 1). Additions run before removals, so a category is never left empty
and a hairstyle is never taken off before its replacement is loaded — hair
is never left off. Extra hair-family layers (alt/proxy hair, beards) are
taken off and not replaced.

Single pieces the player chooses (a look of kind 1 the game applies: a
barber hairstyle, a hair colour, Kerosene's catalog pieces) are adopted into
Vicki's person pieces instead of being reverted, so the game's repeated
composed-look applications cannot undo a choice. A composed look (kind 3)
replaces the ped's whole look; the pass re-adds the person pieces once the
game's piece burst settles (350 ms of quiet), and logs what the ped then
holds (hair, hair colour, brows, lashes) plus every live change (clothes and
accessories the pass leaves alone).

`wears.rs` lost the whole offline composition path (`story_merge`,
`skin_pieces`, `vicki_body_pieces`, `story_made`, the `StorySort` rules, the
whitelists) and `wear-pieces.txt` / `dress-pieces.txt` with it; the pure
rules (person table, anchors, `person_diff`) live in `vicki-logic` and are
pinned by 11 host tests. The wardrobe's `Auto` mode is now pure pass-through
with the person pass fixing Vicki's categories; `Off` still puts the F5 look
in place.

## 0.10.9

- Extracted the outfit-merge rules from `wears.rs` into `source/logic`
  (`vicki-logic`), a workspace member with no Windows dependency, so the code
  the DLL runs is compiled and exercised by 11 host unit tests
  (`cd source && cargo test -p vicki-logic`). The tests pin: 0.10.2's unlisted
  extras for composed outfits only, 0.10.5's refusal of a one-garment outfit
  built on Lucia's body, 0.10.7's merge of a one-garment outfit already
  carrying Vicki's base body, plus the threshold/precedence edges, exact
  `(component, variant)` counting, lazy base read and `BASE_SKIN_OFF`
  exclusion.
- `wears.rs` calls `vicki_logic::{sort_story, full_body, has_vicki_body,
  story_gate, compose_story}`; log lines, thresholds, turn order and laziness
  are unchanged. `wear-pieces.txt` / `dress-pieces.txt` moved to
  `source/logic/data/`. `#[cfg(test)]` only, so nothing extra ships.
- Release DLL is 1,536 bytes larger (598,528 → 600,064; +0.26%) from
  cross-crate code shape; exports (213) are identical.

## 0.10.8

Risk hardening, no gameplay change: hook installation is all-or-nothing.

- `hook::write_live` writes the hook patches together while the other threads
  are suspended. Before, it wrote the patches one by one and returned on the
  first failure, so a failure after an earlier patch had been written left
  half the hooks live while the start-up log said the mod stayed off.
- Now the patches already written are restored in reverse order while the
  other threads are still suspended, and every restored byte is read back and
  compared with stock. The error text distinguishes "no hook had been written,
  the game is unchanged", "the N earlier hook(s) were rolled back and
  verified, the game is unchanged" and "ROLLBACK FAILED: ... restart the
  game".
- The success path is the same write with no extra allocation or calls, and
  `lib.rs` adds a line that no menu (F5) and no every-frame work was started
  when install fails.

## 0.10.7

From the 2026-12-16 22:30 log, "a mask does not take effect":

- An outfit that already carries most of Vicki's base skin (a game/Kerosene
  wardrobe outfit built on her own body, e.g. a mask added to her look) is
  merged even with one or two catalogue garments and no full-body piece. It
  used to hit the `MIN_MERGE_GARMENTS` (3) rule meant for outfits on Lucia's
  own body (`would merge (1 garments, no full-body garment): [cb02bf1c]; not
  merged, the worn look is put on`), so the mask was dropped; now its
  garments and the outfit's own extras are kept on Vicki's base skin.

## 0.10.6

Adapted (not imported blindly) from the beautyLu analysis; local only:

- Bounded model/ped streaming wait with timeout (`model_wait_ms`, default
  3000 ms, 0–10000, polled on the every-frame hook only while a wait is
  pending). A model or ped the game has not streamed in yet is waited for
  instead of being given up at the first look; on timeout the lead falls back
  to their own default look and a later request still retries.
- Revocable redirect rules: each lead's look redirect has a generation
  number. Changing the look/character, turning the mod off or starting a
  session bumps the generation and cancels pending waits, so a retry of the
  old rule can never dress the lead later; revoking also clears the
  story-made look and restores the lead's own default look. Logged as
  `[redirect] ... rule #old -> #new`.
- Partitioned `[tag]` log lines (`[mod] [menu] [settings] [hook] [wear]
  [dress] [story] [redirect] [wait] [debug]`, research/watch/remote tags)
  with report sections, and `extract-log.ps1` has a wait / redirect / debug
  section and summary.
- Read-only F6 `[debug]` state snapshot (settings, models, status, pending
  wait, rule generation, story look, player match, piece cache); the
  `vicki-mod.keys` remote control accepts `state` / `snapshot` besides
  `dump`. No game memory is written and no scan runs.
- `ini_version = 5`.

## 0.10.5

From the 2026-12-16 0.10.3 log, which still had the skin hooks:

- The one-second re-dress after a story merge is now given to the ped the
  game actually dressed in the made story look (captured at the dress hook),
  not to `local_player()`, which in a story scene is not that ped ("the ped
  is NOT the local player"): the re-dress used to be skipped, so the made
  story look never took and the cutscene kept the old clothes.
- The re-dress is also logged by ped, and falls back to the local player if
  the captured ped is gone.

## 0.10.4

From the 2026-12-16 self-review of "driving stutters":

- The skin module is deleted outright: compose_skin / collect_decals /
  apply_decor hooks, the mandy / filter / auto tattoo routes, the F5 Skin row,
  and the per-frame MetaPed diagnostic. The tattoos live in the game's native
  layers (Vicki's model composes with only two native layers and no overlay
  layers, while other characters compose 9–19), so no mod-side route ever
  removed them; the investigation is in
  [skin-routes.md](skin-routes.md). Old ini files saying `skin` /
  `tattoo_keys` / `skin_model` are ignored and rewritten without them
  (`ini_version = 4`).
- A look's pieces are now an LRU of 8192 entries instead of a fixed list that
  stopped inserting at 4096 and then re-read every look on the game's
  composer lock.
- The state hooks (finish-a-state, merge-states, dress-from-state) do nothing
  unless `research = on`; they used to take the game's composer lock and
  traverse the state on every finish.
- The TEST 20 dead code is removed (GAME_VIEW / PENDING_BODY / COMPOSED_FROM,
  the "fill a state from a ped" pair, and the state rewrite in fit_states
  never shipped on).

## 0.10.3

From the 2026-12-16 0.10.2 log:

- Story costumes that the game builds a ped with before dressing it (a
  ready-made look of Lucia's, kind 4, e.g. `0x2f6863dd`, and composed story
  outfits) are now merged onto Vicki's base skin at the build path too. Until
  0.10.2 they were only merged at a dress; the build answered with the look
  picked in F5, so the cutscene showed the old clothes.
- A cutscene copy of the pre-story look gets the made story look at a build
  as well.
- `extract-log`'s auto summary no longer counts "off by default" as a fault
  and ignores a one-reading placeholder ped in the transparency check; its
  merge summary wording is updated.

## 0.10.2

From the 2026-12-15 0.10.1 log:

- The wardrobe merge keeps non-body pieces the catalogue does not list
  (fingernails/toenails, piercings, accessories) instead of dropping them.
- A composed Vicki look that holds her base body is left to the game instead
  of being weighed against the worn look by exact pairs (changed variants
  made nails/small changes vanish).
- While a story outfit is active, the game dressing a cutscene double with
  the pre-story look gives it the made story look.
- `extract-log` startup filter is no longer eaten by `wears` lines.

## 0.10.1

- `skin=auto` discovers Vicki's tattoo keys by itself (writes them to
  `tattoo_keys` and filters, no hand-collected hashes).
- `extract-log` gains an auto summary (hooks/skin/transparency/merge checks +
  PASS/FAIL/WARN verdict).
- Menu Skin row cycles 5 states; docs updated.
- Self-review fix: `skin=auto`'s discovered `tattoo_keys` are no longer
  clobbered by an ini hot reload.

## 0.10.0

Branched from the 0.9.8 hook baseline:

- Restored the full dress/build/repeat-filter/session/every-frame hooks.
  0.10.0 branches from 0.9.8 behaviour again after 0.9.9 had switched the
  outfit hooks off for Kerosene.
- Direction A: merge Kerosene/game composed outfits onto Vicki's base skin
  when they hold Lucia's body and enough garments (`MIN_MERGE_GARMENTS = 3`),
  fixing the 0.9.9–0.9.17 transparency regression.
- Direction D: VODKA installer cmd, damaged-look fallback/logging,
  `extract-log` outfit section.

## Removed / not ported

- **Skin routes — removed in 0.10.4** (the compose_skin / collect_decals /
  apply_decor hooks, the mandy / filter / auto tattoo routes, the F5 Skin row
  and the per-frame MetaPed diagnostic): Vicki's tattoos live in the game's
  native layers, so neither Mandy's layer injection nor decal filtering could
  ever remove them. Recorded in [skin-routes.md](skin-routes.md).
- **Body shape / thigh / muscle / height sliders — removed in 0.9.16**: they
  duplicated Kerosene's Body Shape (same fat/muscle controls and entity-matrix
  size slots), so the two mods overwrote each other. Old ini files are
  rewritten once without those keys (`ini_version = 3`).
- **Not ported**: A1 datapatch acceleration (upstream abandoned the
  memory-patch scheme), the watchdog (upstream fixed the invisible bug with
  wardrobe guards).
- **0.9.1 global body scale dropped**: its actor-root anchor scales scene
  characters too and breaks cutscenes, so Vicki keeps her native height
  instead.
- **Settings file (`vicki-mod.ini`) versions**: current `ini_version = 5`;
  older files are rewritten once on load.

## Earlier history

0.9.0–0.9.17 is recorded in the git log (tags and commit messages); the
design documents in [docs/](.) cover the investigations behind these
changes.
