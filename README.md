# vicki-mod-opt

Optimization build of [Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod),
based on upstream **Alpha 5.1**, following the engineering practices of
[larpcity/larp](https://github.com/larpcity/larp).

## Latest version: 0.10.32

Release file: `VickyMod-0.10.32-windows.zip` — `for-Darner/vicki-mod.dll`,
`for-CNF/winmm.dll`, `Install for VODKA.cmd`, `Install for larp-more-better.cmd`,
`README.txt`, `README-zh.txt`.

0.10.32 fixes the stale local-player pointer: the game's cached
`local_player()` pointer can lag behind after a save transfer or a Kerosene
rebuild and name a ped that is not of Lucia's model. The mod used to give up
(`[wait] gave up after 3000 ms waiting for the local player ped to be one of
Lucia's model`) and leave the game's own look on. Now the ped the dress hook
last saw that is still a ped of Lucia's model is remembered per lead (only
when it passes the same `of_lead_model` check), and `player_ped()` falls
back to it while `local_player()` disagrees; it is refreshed on every dress
event and cleared when a session starts. Together with 0.10.31's VODKA game
lookup and 250 ms log flush, this covers the transferred-save case.

0.10.31 is a hotfix for VODKA hosts: VODKA maps the game image as a renamed
module (`larp-image-<hash>.dll`), so 0.10.30's `GetModuleHandleW(
"game_scarlett_master.exe")` fast path missed and the mod never got to its
hooks (no menu on F5). `find_game()` now also walks the loader's module list
(Toolhelp) and accepts the game by its code at the hook sites
(`wears::code_ready`), whatever the module is called. The log buffer is
flushed every 250 ms so startup lines appear at once, and a 10 s progress
line marks a lookup that is still running.

0.10.30 is the performance iteration on top of 0.10.29: the live MetaPed look
is read in blocks (about 60% fewer `ReadProcessMemory` calls) and read once
per tick and reused by the self-test, self-heal, face-off check and pass; the
game lookup asks the loader (`GetModuleHandleW`) before scanning memory; the
menu thread polls the pad every fourth frame and caches the game window
handle; `settings::reload()` skips an unchanged `vicki-mod.ini` (mtime +
length).

0.10.29 is the low-risk base: the queued person pass no longer falls back to
the game's cached local-player pointer (with the player switched to Jason
before the pass ran, that pointer named his ped), the log header no longer
repeats the mod name, ~1,600 lines of dead watch / datapatch / research code
are removed, the release builds with `strip = "symbols"`, and the host tests
are now 11. The install docs and the larp-more-better v0.8.1 support from the
0.10.28 package are unchanged.

0.10.11 is a compatibility release: verified against **VODKA 0.8.1** and
**Kerosene 0.13.5** (both current; both run GTA VI 1.0.2.1, the game executable
this mod hooks, so the MetaPed addresses hold). With Kerosene 0.13.x a clothes
change rebuilds the whole look through the game's own outfit builder; the person
pass waits for the piece burst to settle and re-applies Vicki's person pieces.
Kerosene 0.13.1+'s Wear Their Look now keeps a look's face and body and is safe
to use with this mod; Model Changer still is not.

0.10.10 replaced the offline story-outfit composition with a Kerosene-style
**live MetaPed person pass**: the game's own outfits (story costumes, the
wardrobe, shops, Kerosene) are let through as they are, and the live ped's
person categories (body, head, face, hair, brows, lashes, hair colour, …) are
fixed on the ped itself — one piece per category, added before the old one is
taken off, so hair is never left off. Single pieces the player chooses
(hairstyles, hair colours, makeup) are kept — the hairstyle and hair colour on
Vicki's own face are adopted as hers (a change made in the barber or Kerosene),
so neither the shipped double bun nor the shipped colour is forced back inside
a task look; a chosen hairstyle is put on by the pass itself if the game's own
equip fails, with its strands and caps.

0.10.16 adds two maintenance features, both driven by `vicki-mod.ini` (read
again every second — no restart or rebuild): `pass_settle_ms` / `pass_retry_ms`
(and `pass_hand_ms` from 0.10.20) set the person-pass timings, and `selftest`
(`selftest_ms`) enables a **read-only** check that logs a lost face anchor, an
empty hair/colour window, two hairs or leftover hair layers. The self-test
never changes the ped, so it cannot conflict with Kerosene. Automatic rollback
/ a menu undo key were deliberately left out because both would write to the
ped and fight Kerosene's whole-look rebuilds.

0.10.19–0.10.20 left every head-worn category to the game / Kerosene / the
player and sped up the face restore: the pass requests all missing person
assets in one batch (instead of one every 500 ms) and does not hand a piece to
`DirectEquipItem` again for `pass_hand_ms` (default 1500 ms) while the game is
still applying it, so the outfit queue is not flooded.

0.10.21 replaced the old "expected hair" machinery with a structural hair
guard; its log then showed that Kerosene's bandana/headwear script removes the
main hair on the live look and that any head ownership still fights it.
0.10.28 restores a swapped face fast: when the game (a chapter
transition) dresses the ped in another character's whole look, the pass
no longer waits for the burst to settle - with Vicki's face anchors off
the ped it runs at once, so the face snaps back in about a second
instead of ~6 s.

0.10.27 stopped the mod from ever touching another character's ped: the 0.10.25
self-heal (and the self-test) read the ped through a fallback that accepted any
ped when the local player is another character, so with the player switched to
Jason the self-heal put Vicki's face/body pieces onto his ped - the flicker and
the broken model reported. They now only ever look at a ped of the lead's own
model.

0.10.26 stopped the re-queue loop for a person piece the game will not take onto a ped
(the lipstick on stand-in and rapidly re-dressed peds): a piece still missing three seconds
after a pass added it counts as refused; after three refusals it is left off that ped for
30 s, so the pass converges instead of giving up after 25 s and restarting on the next
outfit event.

0.10.25 added a **self-heal**: the person pass only ever ran on a queued dress event, so a
whole look that reaches the live MetaPed list without the dress hook (a script native, a
Kerosene rebuild) left the ped's face broken with nothing queued, and the game's cached
local-player pointer can go stale after the player ped is replaced (the self-test then
reported an abandoned ped for hours). Now, when the queue is empty, the ped the mod follows
is missing Vicki's face anchors and its look has been quiet for `pass_settle_ms`, a pass is
queued for that ped — at most once per 5 s per ped.

0.10.24 removed the leftover old instrumentation: the dress-wrapper pre-hook,
the add-a-piece / finish-state / merge-states / dress-from-state research hooks,
the `watch` caller log, the withdrawn insist counter and the `research` ini key
(`ini_version` 9). Only four hooks remain (dress entry, build entry, session
start, every-frame); no dress call is intercepted or pre-logged. The only ped
writes are the person pass's 28 face/body pieces — the head stays with the
game / Kerosene.

0.10.23 removed the last dress-hook interception: the repeated-request
de-dupe (identical non-kind-3 request within 1 s answered "done" without the
call) and its `WEARS_LAST` / `WEARS_SKIPPED` / `WEARS_RUN` state are gone, so
Kerosene's and the game's calls always reach the game untouched.

0.10.22 removed **all** head handling from the mod: hair, hair colour, hair
strands/caps, althair/beard and headwear (hats, bandanas, ...) are completely
left to the game / Kerosene / the player — no hair guard, no fill, no layer
stripping, no last-hair state, no headwear lists. The person pass keeps only
Vicki's face and body (28 pieces); a kind-1 choice outside those categories is
dropped untouched, and the read-only self-test only reports lost face anchors.
`hair_own` / `pass_grace_ms` stay gone (`ini_version` 8). 10 host tests.
Full release history:
[docs/changelog.md](docs/changelog.md).

## Features

| Feature | What it does |
|---|---|
| **Pre-load** | `take()` loads every look of a character once, when she is taken; `put_on()` switches outfits via the pre-loaded pointer, skipping the `load_look()` disk read — switching drops from hundreds of ms to a few ms. |
| **Menu key fix** | The UI thread sets a 300 ms suppression window when it detects F5, so the game cannot read F5 in that period — fixes the first-person switch on F5 when using F5 as the menu key. |
| **Configurable menu key** | F5–F12, a letter, a digit, Numpad0–9, Insert/Delete/Home/End/Page Up/Down/Tab, or a virtual-key code (`menu_key` in the ini or the **Menu key** row). Default stays F5. |
| **A3 log** | One kept-open file handle with batched writes, a header with host/pid/CPUs/RAM facts, roll-over at 2 MiB, and `[tag]` partitions for mod/menu/settings/hook/wear/dress/story/redirect/wait/debug lines. |
| **Person pass** | The game's own outfits pass through untouched; the every-frame hook reads the live ped's MetaPed components and fixes Vicki's face and body person categories on the ped — one piece per category, additions before removals. The whole hairstyle (hair, colour, strands, caps, althair, beard) is left to the game / Kerosene / the player and is never touched by the pass. On by default (`story_garments = on`). |
| **Three-state wardrobe, `Auto` by default** | The F5 wardrobe has `Off` / `Auto` / `On`. `Auto` (default) lets the game's wardrobe, barber, shops and Kerosene's Wardrobe dress Vicki; the person pass keeps Vicki's own face and body on the ped and leaves the whole hairstyle to the game. `On` is raw pass-through (person pass still runs); `Off` puts the look picked in F5 in place. |
| **Live MetaPed person pass** | Following Kerosene's `metaped.cpp`: the ped's ECS handle → its MetaPed object (component count, per-category item and piece key), and the game's own `BuildItemKey` / `IsMetaPedAssetResident` / `RequestMetaPedAsset` / `DirectEquipItem` / `RemoveMetaPedItem` to put Vicki's person pieces on and wrong ones off — no offline look composition any more. |
| **Bounded model wait + timeout** | A model or ped not streamed in yet is waited for on the every-frame hook: `model_wait_ms` (default 3000, 0–10000, 0 disables). Polled every 250 ms only while a wait is pending; on timeout the lead falls back to their own default look and a later request still retries. |
| **Revocable redirect rules** | Each lead's look redirect has a generation number. Changing look/character, turning the mod off or starting a session bumps it, cancels pending waits, clears the story-made look and restores the lead's own default look. |
| **All-or-nothing hook install** | Hooks are written together while other threads are suspended. If one patch fails part-way, the hooks already written are restored newest-first and read back (`same` vs stock) before threads resume; the log says nothing changed, N hooks were rolled back and verified, or `ROLLBACK FAILED: ... restart the game`. |
| **Settings hot reload** | `vicki-mod.ini` is re-read every 500 ms: `wardrobe`, `story_garments`, `mod` apply live; `lucia` / `lucia_body` apply at the next ped. Half-written or BOM-prefixed ini files are handled safely. |
| **Debug snapshot (F6)** | Writes a read-only `[debug]` state snapshot (settings, models, status, pending wait, rule generation, story look, player match, piece cache). `vicki-mod.keys` remote control accepts `state` / `snapshot`. |
| **Unit-tested person rules** | The pure person-pass rules (Vicki's 30 person pieces, face anchors, per-category diff with additions before removals, head categories never touched, snapshot keeps only face/body) live in `source/logic` (`vicki-logic`, no Windows dependency) and run as 11 host tests with `cd source && cargo test -p vicki-logic`. |

Removed / not ported: skin routes and the per-frame MetaPed diagnostic (tattoos
live in the game's native layers), the body-shape / thigh / muscle / height
sliders (Kerosene's Body Shape owns those controls), A1 datapatch, the
watchdog, and the global body scale. Details in
[docs/changelog.md](docs/changelog.md).

## Build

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
`vicki-mod.log` are written beside the DLL. No renaming to `winmm.dll` is
needed. It runs alongside Kerosene.

**larp-more-better (v0.8.1+)**: create a `mods` folder next to
`larp-launcher.exe` (the install root, one level above `bin`) and copy
`for-Darner/vicki-mod.dll` into it. No renaming and no launcher toggle are
needed (leave `LARP_NO_MODS` unset); the engine loads it after the title image
is mapped and before the title code runs, and writes `vicki-mod.ini` /
`vicki-mod.log` beside the DLL. `Install for larp-more-better.cmd` does this
for you. It runs alongside Kerosene.

**Other mods**:
- **VISE** (VI Script Extender): loads `.asi` / `.dll` mods from the mods
  folders and runs alongside this mod; this mod keeps its own four hooks and
  does not require or use VISE.
- **kerosene-protagonist-extra**: its Protagonist Mod can play Vicky with its
  own face / skin / body-shape set and repairs story dress-ups itself. That
  overlaps this mod's person pass — pick one Vicky provider (this mod, or its
  Vicky option), or test the pair before relying on it.
- **Modmee character editor** (VISE plugin): its editor is on F5 by default,
  the same key as this mod's menu. Rebind this mod's menu key (`menu_key` in
  `vicki-mod.ini` or the Menu key row) if both are installed.

## Documentation

- [docs/changelog.md](docs/changelog.md) — release history (0.9.x – 0.10.32) and removed features
- [docs/story-dresses-and-wardrobe.md](docs/story-dresses-and-wardrobe.md) — the three-state wardrobe, why `Auto` is the default, the chapter-1 yacht bug, how `story_merge` prevents a repeat, and what to check in the log
- [docs/body-shape-research.md](docs/body-shape-research.md) — Kerosene body-control mechanism, why shape is safe for cutscenes, the port plan, risks and credits
- [docs/skin-routes.md](docs/skin-routes.md) — historical: the two tattoo-removal routes that are gone now
- [docs/optimization-from-mandy-mod.md](docs/optimization-from-mandy-mod.md) — directions learned from the Mandy LarpMod experimental build
- [docs/optimization-directions-0.9.md](docs/optimization-directions-0.9.md) — 0.9.0 optimization directions
- [docs/optimization-directions.md](docs/optimization-directions.md) — historical: 0.5.0-era directions

## Licence

GPL-3.0-or-later (see LICENSE, as upstream requires). Based on upstream
[Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod) Alpha 5.1,
which contains code ported from Darner (hook mechanism, callhook, by TrustNo1
and Darner's contributors). The configurable menu key is ported from
[Sweet-Victory/protagonist-swap-mod](https://github.com/Sweet-Victory/protagonist-swap-mod)
alpha 2.2 (GPL-3.0-or-later).
