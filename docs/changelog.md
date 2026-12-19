# vicki-mod-opt — release history

Historical notes for the build. The current version is described in the
[README](../README.md).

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
