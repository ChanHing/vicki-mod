# vicki-mod-opt

Optimization project for [Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod),
following the engineering practices of [larpcity/larp](https://github.com/larpcity/larp/releases)
latest stable **v1.3.0**.

## Current version: 0.10.9 (from the 0.9.8 outfit-hook baseline: full dress/build/session/every-frame hooks restored + Kerosene wardrobe merge (direction A) + direction D: VODKA installer, damaged-look self-heal, docs + auto log summary; upstream Alpha 5.1 + preload + configurable menu key + A3 log + story outfits + 3-state wardrobe; body-shape sliders removed for Kerosene; ini hot reload; the skin module and the per-frame MetaPed diagnostic removed in 0.10.4 — the tattoos live in the game's native layers, no mod-side route ever removed them; all-or-nothing hook install with verified rollback in 0.10.8; outfit-merge rules extracted to the unit-tested vicki-logic crate in 0.10.9 — no behaviour change)

Release file (last published): `VickyMod-0.10.9-windows.zip` (for-Darner/vicki-mod.dll, for-CNF/winmm.dll, Install for VODKA.cmd, README.txt, README-zh.txt)

Upstream check (2026-12-15): [Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod)
still ends at **Alpha 5.1** (2026-12-13, commit `6ca8e71`), but the same author's successor
project [Sweet-Victory/protagonist-swap-mod](https://github.com/Sweet-Victory/protagonist-swap-mod)
is at **alpha 2.2** (2026-12-11). Worked through it: what is worth taking for a Vicki-only build
is the **configurable menu key** (in 0.9.12); the rest (312-character roster, skeleton swap,
moves for either lead, VODKA installer) is either already here in another form or belongs to a
many-character mod. See "What is in our build".

### Based on: upstream Alpha 5.1 (2026-12-12)

Alpha 5.1 is a scheme-level rework over 5.0: per-lead outfit management, a roster of all
characters, Swap places, wardrobe guards fixing the invisible-Vicki bug, watch.rs
outfit-registry observation, and the base skin composed by the game's own composer.
New in 5.1 are **story garments**: the game's composed story outfit is merged into the
look piece by piece (`wear-pieces.txt` / `dress-pieces.txt`) instead of being replaced
outright. The datapatch memory-patch scheme and the lipstick rule are gone upstream.

### What is in our build

| Item | What it does |
|---|---|
| **Pre-load** | `take()` loads every look of a character once, when she is taken; `put_on()` switches outfits via the pre-loaded pointer, skipping the `load_look()` disk read — switching drops from hundreds of ms to a few ms. |
| **F5 fix** | The UI thread sets a 300 ms suppression window when it detects F5, so the game cannot read F5 in that period — fixes the first-person switch on F5 (a conflict with the WorldSmith trainer, which binds F5 to a camera toggle). |
| **A3 log** | One kept-open file handle with batched writes, a header carrying the machine's facts (host/pid/CPUs/RAM), and a roll-over at 2 MiB (vicki-mod.log.1). 0.10.6 adds **log partitions**: every line carries a `[tag]` (`[mod] [menu] [settings] [hook] [wear] [dress] [story] [redirect] [wait] [debug]` and the research/watch/remote tags), and `extract-log.ps1` has a wait / redirect / debug section and summary. |
| **Bounded model wait + timeout** (0.10.6, from the beautyLu analysis) | A model or ped that the game has not streamed in yet is waited for on the every-frame hook instead of being given up at the first look: `model_wait_ms` (default 3000, 0–10000; 0 turns it off) bounds the wait, polled every 250 ms only while a wait is pending (atomic flag, no per-frame lock/map scan). Waiting for the lead's own model, the character's model or the dressed ped; on timeout the lead falls back to their own default look and a later request still retries. |
| **Revocable redirect rules** (0.10.6, adapted from beautyLu's restorable redirects) | Each lead's look redirect has a generation number. Changing the look/character, turning the mod off or starting a session bumps the generation and cancels pending waits, so a retry of the old rule can never dress the lead later; revoking also clears the story-made look and restores the lead's own default look (waiting for their model/ped with the same bounded wait). Logged as `[redirect] ... rule #old -> #new`. |
| **All-or-nothing hook install** (0.10.8) | `hook::write_live` writes the hook patches together while the other threads are suspended. If one patch fails part-way, every patch already written is put back newest-first and read back (`same` vs the stock bytes) before the threads resume; the `Err` text says whether nothing had been written, or that N hooks were rolled back and verified — or, if a restore failed, `ROLLBACK FAILED: ... restart the game`. No allocation is added to the suspended window, nothing changes on the success path, and `lib.rs` logs that no menu or every-frame work was started, so a refused install leaves the game exactly as it was. |
| **Unit-tested merge rules** (0.10.9) | The story-outfit rules live in a path crate, `source/logic` (`vicki-logic`, no `windows-sys`, no game memory), compiled into the DLL and tested on the host with `cd source && cargo test -p vicki-logic` (11 tests, plus `#[cfg(test)]` only so nothing extra ships). `sort_story` / `full_body` classify pieces, `has_vicki_body` / `carries_vicki_body` hold the 0.10.7 boundary (at least 4 pieces / at least half of the base, exact `(component, variant)` pairs), `story_gate` keeps the 0.10.5 rule order (no garments → refuse; `need_full`, no dress, fewer than 3 garments and no Vicki body → refuse; else merge) with Vicki's base read lazily, and `compose_story` keeps the 0.10.2 extras for kind 3 only. Fixtures pin the 0.10.2 nails, 0.10.5 single-garment-on-Lucia refusal and 0.10.7 mask-on-Vicki-body merge. `wears.rs` calls these; behaviour and logs are unchanged. The two lists moved to `source/logic/data/`. |
| **Debug commands** (0.10.6) | `F6` writes a read-only `[debug]` snapshot (settings, models, status, pending wait, rule generation, story look, player match, piece cache); the `vicki-mod.keys` remote control accepts `state` / `snapshot` besides `dump`. No game memory is written and no scan runs. |
| **Story outfits** (from Alpha 5.1) | Story animations (sitting, hand actions) are calibrated for the story outfit's shoe height, so forcing Vicki's heeled looks (11-14) left a seated pose floating and hands above objects. 0.9.2 simply let the game dress her, which also reverted her face to the original Lucia. 0.9.3 uses Alpha 5.1's piece lists: in a cutscene she keeps Vicki's face, body and hair, and only the scene's garments (shoes included) are merged in — the animation lines up and she is still Vicki. On by default (`story_garments = on`). |
| **Three-state wardrobe, `Auto` by default** (0.9.4) | The F5 wardrobe now shows three distinct states — `Off` / `Auto` / `On` — instead of disguising `Auto` as "on". The default is **`Auto`** (`wardrobe = auto` in the ini): the game's wardrobe, barber, shops **and Kerosene's Wardrobe** dress Vicki **and** outfits are merged onto her own face and body (0.10.0: Kerosene included), so chapter-1 yacht dresses and cutscenes keep working. `On` (ini `full`) is the raw pass-through that brings back the original Lucia in cutscenes — available, but not the default and not recommended. Old ini files saying `on` are still read as `Auto` for Lucia, so upgrading cannot silently break story dresses. |
| **Body shape, thigh, muscle and height removed** (0.9.16) | The 0.9.14 **Body shape / Thigh / Muscle / Height** sliders were removed from the mod. They duplicate Kerosene's Body Shape: both write the same fat/muscle controls and the same entity-matrix size slots, so with Kerosene installed the two mods overwrote each other every second (and the height slider was suspected in the 0.9.14 character-transparency report). Kerosene's Body Shape panel is now the only owner of body shape, muscle and height; our mod keeps only what Kerosene does not do. Old ini files that still contain `slim` / `thigh` / `muscle` / `height` are rewritten once without those keys (`ini_version = 3`). |
| **Skin routes — removed** (0.10.4) | The whole skin module is gone: the compose_skin / collect_decals / apply_decor hooks, the mandy / filter / auto tattoo routes, the F5 Skin row, and the per-frame MetaPed diagnostic. The investigation is recorded in [docs/skin-routes.md](docs/skin-routes.md): Vicki's tattoos live in the game's **native** layers (her model composes with only two native layers and no overlay layers, while other characters compose 9–19), so neither Mandy's layer injection nor decal filtering could ever remove them — the decoration hook's ped never even matched the local player's. Keeping a per-frame component traversal and a diagnose-by default that only produced log lines had no function left, so 0.10.4 deletes it. Old ini files saying `skin` / `tattoo_keys` / `skin_model` are ignored and rewritten without them (`ini_version = 4`). |
| **Kerosene wardrobe merge + hooks restored** (0.10.0, direction A+D) | 0.9.9 had switched the outfit hooks off for Kerosene; that exposed the damaged look in an existing save as a transparent character (clothes/weapon only). 0.10.0 branches from the 0.9.8 behaviour again: `wears::install` places the full 0.9.8 hook set (dress, build, repeat filter, session, every frame) and `code_ready` waits for them again. In `worn_under` (Wardrobe = Auto), an outfit carrying Lucia's own body from Kerosene's Wardrobe / Clothing, the game's wardrobe/shops or story costumes is no longer replaced wholesale by Vicki's fixed look when it has at least `MIN_MERGE_GARMENTS` (3) garments or a full-body garment: `story_merge` composes Vicki's base skin with those garment pieces (Vicki's face, body, freckles, hair and skin layers stay), so Kerosene's clothing choices apply to Vicki. Damaged/bodiless composed outfits still fall back to Vicki's full look (self-heal). Do not pick Vicki in Kerosene's Wear Their Look / Model Changer (Kerosene pauses its Wardrobe then, and its watcher would fight our hooks). |
| **Settings file version** (0.9.9, now 5) | `vicki-mod.ini` carries `ini_version = 5`. Older files are rewritten once: 0.10.6 adds `model_wait_ms`; the 0.10.4 rewrite drops the removed skin keys (`skin`, `tattoo_keys`, `skin_model`); 0.9.16's rewrite had dropped the body-shape keys (`slim`, `thigh`, `muscle`, `height`); 0.9.9's migration had reset the then-current defaults for old slider files. |
| **MetaPed component log — removed** (0.10.4) | The per-frame `metaped: ped=… comps=N` diagnostic (0.9.13) is gone with the skin module: it traversed the local ped's MetaPed components and built a line every frame the list changed, on the game's main thread, and its only consumer was the skin diagnose. The accessor check and the hashes it produced are recorded in [docs/skin-routes.md](docs/skin-routes.md) for a later remover. |
| **Settings hot reload** (0.9.11) | The ini has always been re-read by the main loop; 0.9.11 makes that safe to rely on while testing. It is read every 500 ms, so a saved edit applies in about a second with the game running: `research`, `wardrobe`, `story_garments`, `mod` go live, and the log writes one `settings: ...` line when the values really changed. Only `lucia = <character>` and `lucia_body = theirs` wait for a new ped (scene change or reload). Two hardenings: a file caught half-written (editors that truncate before writing, e.g. Notepad) is skipped for that tick instead of being read as an old ini and resetting the sliders over the user's text, and a BOM saved by an editor is stripped so `mod = ...` is not read as `\uFEFFmod`. Save from one place at a time — the F5 menu rewrites the whole file on any change. |
| **Configurable menu key** (0.9.12, from upstream 2.2) | A new **Menu key** row in the menu: press Enter, then the key you want (Escape keeps the old one); `menu_key` in the ini takes F1–F12, a letter, a digit, Numpad0–9, Insert/Delete/Home/End/Page Up/Down/Tab, or a virtual-key code like `0x77`. Default stays F5. This is the clean fix for the F5 / WorldSmith trainer camera-toggle conflict: with a key of one's own the 300 ms hide is not needed (and is applied only while F5 is the menu key). A menu key that the picker also uses (a letter, a digit, Space, Backspace, Page Up/Down) types into the picker's search instead of closing the menu, as upstream does. |

Not ported: A1 datapatch acceleration (upstream abandoned the memory-patch scheme),
the watchdog (upstream fixed the invisible bug with wardrobe guards). The 0.9.1 global
**body scale** was dropped: its actor-root anchor scales scene characters too and
breaks cutscenes, so Vicki keeps her native height instead. Our own body-shape / thigh /
muscle / height sliders were removed in 0.9.16 because Kerosene's Body Shape already owns
the same controls and matrix slots.

### Build

```sh
scripts/build.sh    # needs cargo-zigbuild + zig (zig acts as the cross linker, windows-gnu target)
```

Source in `source/` (upstream Alpha 5.1 + the changes above).

## Usage

See [dist/README.txt](dist/README.txt) (English) and
[dist/README-zh.txt](dist/README-zh.txt) (中文使用说明) — install, the F5 menu,
and removing the mod.

**VODKA**: in the launcher open **Mods → Open folder** (the `mods` folder beside
`vodka.exe`), copy `for-Darner/vicki-mod.dll` in, refresh the list and make sure
it is enabled, then start the game as usual. `vicki-mod.ini` and
`vicki-mod.log` are written beside the DLL. No renaming to `winmm.dll` is needed.
It runs alongside Kerosene: since 0.10.0 our hooks are back on and Kerosene's composed outfits are merged onto Vicki's base skin instead of being fought over.

## Documentation

- [docs/story-dresses-and-wardrobe.md](docs/story-dresses-and-wardrobe.md) — the three-state wardrobe and why `Auto` is the default, the root cause of the 0.5.0 chapter-1 yacht "story dress does not apply" bug, how story_merge prevents a repeat, and what to check in the log
- [docs/body-shape-research.md](docs/body-shape-research.md) — the Kerosene body-control mechanism, why shape (unlike scale) is safe for cutscenes, the port plan, the tattoo-removal investigation, risks and credits
- [docs/skin-routes.md](docs/skin-routes.md) — (historical, 0.10.4) the two tattoo-removal routes that are gone now: why the tattoos live in the game's native layers and neither route could remove them, the diagnose step that found it, and what the `tattoo_keys` / `skin_model` keys were
- [docs/optimization-from-mandy-mod.md](docs/optimization-from-mandy-mod.md) — optimization directions learned from the Mandy LarpMod experimental build (body profile injection, structured logging, secondary-protagonist detection, more)
- [docs/optimization-directions-0.9.md](docs/optimization-directions-0.9.md) — optimization directions from 0.9.0 (performance / stability / compatibility / features / engineering, with a priority table)
- [docs/optimization-directions.md](docs/optimization-directions.md) — historical: directions from the Alpha 4.0 era (mostly done in 0.5.0)

## Licence

GPL-3.0-or-later (see LICENSE, as upstream requires). This build is based on
upstream [Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod) Alpha 5.1,
which contains code ported from Darner (the hook mechanism, callhook, by TrustNo1 and
Darner's contributors). Our changes (Pre-load / F5 fix / A3 log) are released under
GPL-3.0-or-later as well.

The configurable menu key (0.9.12) is ported from the same author's successor project
[Sweet-Victory/protagonist-swap-mod](https://github.com/Sweet-Victory/protagonist-swap-mod)
alpha 2.2 (GPL-3.0-or-later): its `menu_key` setting, `key_name` / `key_allowed`, the menu's
"Menu key" capture and the picker-key precedence, fitted to this build's modules. Its 2.x
notes on skeleton swap, moves and story characters were read for the comparison only — no code
from those features is included.

0.10.2 fixes (from the 2026-12-15 0.10.1 log): the wardrobe merge keeps non-body pieces the catalogue does not list (fingernails/toenails, piercings, accessories) instead of dropping them; a composed Vicki look that holds her base body is left to the game instead of being weighed against the worn look by exact pairs (changed variants made nails/small changes vanish); while a story outfit is active, the game dressing a cutscene double with the pre-story look gives it the made story look.

0.10.3 fixes (from the 2026-12-16 0.10.2 log): story costumes that the game builds a ped with before dressing it (a ready-made look of Lucia's, kind 4, e.g. 0x2f6863dd, and composed story outfits) are now merged onto Vicki's base skin at the build path too (until 0.10.2 they were only merged at a dress; the build answered with the look picked in F5, so the cutscene showed the old clothes); a cutscene copy of the pre-story look gets the made story look at a build as well; extract-log's auto summary no longer counts "off by default" as a fault and ignores a one-reading placeholder ped in the transparency check, and its merge summary wording is updated.

0.10.4 changes (from the 2026-12-16 self-review of "driving stutters"): the skin module is deleted outright — compose_skin / collect_decals / apply_decor hooks, the mandy / filter / auto tattoo routes, the F5 Skin row, and the per-frame MetaPed diagnostic that traversed the local ped's components every frame on the game's main thread (the tattoos live in the game's native layers; no mod-side route ever removed them); a look's pieces are now an LRU of 8192 entries instead of a fixed list that stopped inserting at 4096 and then re-read every look on the game's composer lock; the state hooks (finish-a-state, merge-states, dress-from-state) do nothing unless `research = on` — they used to take the game's composer lock and traverse the state on every finish, which with NPCs changing outfits meant many locks a second on the game's main thread — and the TEST 20 dead code is removed (GAME_VIEW / PENDING_BODY / COMPOSED_FROM, the "fill a state from a ped" pair, and the state rewrite in fit_states never shipped on).

0.10.9 change (refactor for testability, no behaviour change): the pure outfit-merge logic moved from `wears.rs` into `source/logic` (`vicki-logic`), a workspace member with no Windows dependency, so the same code the DLL runs is compiled and exercised by 11 host unit tests (`cargo test -p vicki-logic`). The tests fix historically broken rules: 0.10.2's unlisted extras for composed outfits only, 0.10.5's refusal of a one-garment outfit built on Lucia's body, and 0.10.7's merge of a one-garment outfit already carrying Vicki's base body (plus the threshold/precedence edges, exact `(component, variant)` counting, lazy base read and `BASE_SKIN_OFF` exclusion). `wears.rs` calls `vicki_logic::{sort_story, full_body, has_vicki_body, story_gate, compose_story}`; log lines, thresholds, turn order and laziness are unchanged. `wear-pieces.txt` / `dress-pieces.txt` moved to `source/logic/data/`. The release DLL is 1,536 bytes larger (598,528 → 600,064; +0.26%) from cross-crate code shape; exports (213) are identical.\n\n0.10.8 change (risk hardening, no gameplay change): hook installation is now all-or-nothing. Before, `write_live` wrote its patches one by one and returned on the first failure, so a failure after an earlier patch had been written left half the hooks live while the start-up log said the mod stayed off. Now the patches already written are restored in reverse order while the other threads are still suspended, and every restored byte is read back and compared with stock; the error text distinguishes "no hook had been written, the game is unchanged", "the N earlier hook(s) were rolled back and verified, the game is unchanged" and "ROLLBACK FAILED: ... restart the game". The success path is the same write with no extra allocation or calls, and `lib.rs` adds a line that no menu (F5) and no every-frame work was started when install fails.

0.10.7 fix (from the 2026-12-16 22:30 log, "a mask does not take effect"): an outfit that already carries most of Vicki's base skin (a game/Kerosene-wardrobe outfit built on her own body, e.g. a mask added to her look) is merged even with one or two catalogue garments and no full-body piece. It used to hit the `MIN_MERGE_GARMENTS` (3) rule meant for outfits on Lucia's own body — `would merge (1 garments, no full-body garment): [cb02bf1c]; not merged, the worn look is put on` — so the mask was dropped; now its garments and the outfit's own extras are kept on Vicki's base skin.

0.10.6 changes (adapted, not imported blindly, from the beautyLu analysis; local only): bounded model/ped streaming wait with timeout (`model_wait_ms`, default 3000 ms, polled on the every-frame hook only while pending), revocable redirect rules (per-lead generation; retarget/revoke/session bumps it, cancels waits, clears the story-made look and restores the own look), partitioned `[tag]` log lines with report sections, and the read-only F6 `[debug]` state snapshot (also `state`/`snapshot` in the file remote control). `ini_version = 5`.

0.10.5 fixes (from the 2026-12-16 0.10.3 log, which still had the skin hooks): the one-second re-dress after a story merge is now given to the ped the game actually dressed in the made story look (captured at the dress hook), not to `local_player()`, which in a story scene is not that ped ("the ped is NOT the local player"): the re-dress used to be skipped, so the made story look never took and the cutscene kept the old clothes. The re-dress is also logged by ped, and falls back to the local player if the captured ped is gone.
