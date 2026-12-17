# vicki-mod-opt

Optimization build of [Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod),
based on upstream **Alpha 5.1**, following the engineering practices of
[larpcity/larp](https://github.com/larpcity/larp).

## Latest version: 0.10.9

Release file: `VickyMod-0.10.9-windows.zip` — `for-Darner/vicki-mod.dll`,
`for-CNF/winmm.dll`, `Install for VODKA.cmd`, `README.txt`, `README-zh.txt`.

0.10.9 extracts the story-outfit merge rules into the unit-tested `vicki-logic`
crate (`cd source && cargo test -p vicki-logic`, 11 host tests); behaviour, log
lines and exports are unchanged. Full release history:
[docs/changelog.md](docs/changelog.md).

## Features

| Feature | What it does |
|---|---|
| **Pre-load** | `take()` loads every look of a character once, when she is taken; `put_on()` switches outfits via the pre-loaded pointer, skipping the `load_look()` disk read — switching drops from hundreds of ms to a few ms. |
| **Menu key fix** | The UI thread sets a 300 ms suppression window when it detects F5, so the game cannot read F5 in that period — fixes the first-person switch on F5 when using F5 as the menu key. |
| **Configurable menu key** | F5–F12, a letter, a digit, Numpad0–9, Insert/Delete/Home/End/Page Up/Down/Tab, or a virtual-key code (`menu_key` in the ini or the **Menu key** row). Default stays F5. |
| **A3 log** | One kept-open file handle with batched writes, a header with host/pid/CPUs/RAM facts, roll-over at 2 MiB, and `[tag]` partitions for mod/menu/settings/hook/wear/dress/story/redirect/wait/debug lines. |
| **Story outfits** | In cutscenes Vicki keeps her face, body and hair, and only the scene's garments (shoes included) are merged in, so animation lines up and she is still Vicki. On by default (`story_garments = on`). |
| **Three-state wardrobe, `Auto` by default** | The F5 wardrobe has `Off` / `Auto` / `On`. `Auto` (default) lets the game's wardrobe, barber, shops and Kerosene's Wardrobe dress Vicki and merges outfits onto her own face and body; `On` is raw pass-through and brings back Lucia in cutscenes. |
| **Kerosene wardrobe merge** | In `Auto`, an outfit carrying Lucia's own body from Kerosene's Wardrobe / Clothing, the game's wardrobe/shops or story costumes is composed with Vicki's base skin (face, body, freckles, hair, skin layers) plus those garments, instead of being replaced wholesale. Damaged/bodiless looks fall back to Vicki's full look. Do not pick Vicki in Kerosene's Wear Their Look / Model Changer. |
| **Outfit-merge rules** | `story_gate` refuses a merge when there are no garments, or when an outfit on Lucia's own body has no dress, fewer than 3 garments and no Vicki body; an outfit already carrying Vicki's base body merges even with one or two garments; composed looks get the unlisted extras (nails, piercings, accessories). Rules live in `vicki-logic` and are pinned by host tests. |
| **Bounded model wait + timeout** | A model or ped not streamed in yet is waited for on the every-frame hook: `model_wait_ms` (default 3000, 0–10000, 0 disables). Polled every 250 ms only while a wait is pending; on timeout the lead falls back to their own default look and a later request still retries. |
| **Revocable redirect rules** | Each lead's look redirect has a generation number. Changing look/character, turning the mod off or starting a session bumps it, cancels pending waits, clears the story-made look and restores the lead's own default look. |
| **All-or-nothing hook install** | Hooks are written together while other threads are suspended. If one patch fails part-way, the hooks already written are restored newest-first and read back (`same` vs stock) before threads resume; the log says nothing changed, N hooks were rolled back and verified, or `ROLLBACK FAILED: ... restart the game`. |
| **Settings hot reload** | `vicki-mod.ini` is re-read every 500 ms: `research`, `wardrobe`, `story_garments`, `mod` apply live; `lucia` / `lucia_body` apply at the next ped. Half-written or BOM-prefixed ini files are handled safely. |
| **Debug snapshot (F6)** | Writes a read-only `[debug]` state snapshot (settings, models, status, pending wait, rule generation, story look, player match, piece cache). `vicki-mod.keys` remote control accepts `state` / `snapshot` / `dump`. |
| **Unit-tested merge logic** | The pure outfit-merge rules live in `source/logic` (`vicki-logic`, no Windows dependency) and run as 11 host tests with `cd source && cargo test -p vicki-logic`. |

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

## Documentation

- [docs/changelog.md](docs/changelog.md) — release history (0.9.x – 0.10.9) and removed features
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
