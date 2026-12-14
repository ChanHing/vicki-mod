# vicki-mod-opt

Optimization project for [Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod),
following the engineering practices of [larpcity/larp](https://github.com/larpcity/larp/releases)
latest stable **v1.3.0**.

## Current version: 0.9.4 (upstream Alpha 5.1 + preload + F5 fix + A3 log + story outfits + 3-state wardrobe)

Release file: `VickyMod-0.9.4-windows.zip` (for-Darner/vicki-mod.dll, for-CNF/winmm.dll, README.txt, README-zh.txt)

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
| **A3 log** | One kept-open file handle with batched writes, a header carrying the machine's facts (host/pid/CPUs/RAM), and a roll-over at 2 MiB (vicki-mod.log.1). |
| **Story outfits** (from Alpha 5.1) | Story animations (sitting, hand actions) are calibrated for the story outfit's shoe height, so forcing Vicki's heeled looks (11-14) left a seated pose floating and hands above objects. 0.9.2 simply let the game dress her, which also reverted her face to the original Lucia. 0.9.3 uses Alpha 5.1's piece lists: in a cutscene she keeps Vicki's face, body and hair, and only the scene's garments (shoes included) are merged in — the animation lines up and she is still Vicki. On by default (`story_garments = on`). |
| **Three-state wardrobe, `Auto` by default** (0.9.4) | The F5 wardrobe now shows three distinct states — `Off` / `Auto` / `On` — instead of disguising `Auto` as "on". The default is **`Auto`** (`wardrobe = auto` in the ini): the game's wardrobe, barber and shops dress Vicki **and** story costumes are merged onto her own face and body, so chapter-1 yacht dresses and cutscenes keep working. `On` (ini `full`) is the raw pass-through that brings back the original Lucia in cutscenes — available, but not the default and not recommended. Old ini files saying `on` are still read as `Auto` for Lucia, so upgrading cannot silently break story dresses. |

Not ported: A1 datapatch acceleration (upstream abandoned the memory-patch scheme),
the watchdog (upstream fixed the invisible bug with wardrobe guards). The 0.9.1 global
**body scale** was dropped: its actor-root anchor scales scene characters too and
breaks cutscenes, so Vicki keeps her native height instead.

### Build

```sh
scripts/build.sh    # needs cargo-zigbuild + zig (zig acts as the cross linker, windows-gnu target)
```

Source in `source/` (upstream Alpha 5.1 + the changes above).

## Usage

See [dist/README.txt](dist/README.txt) (English) and
[dist/README-zh.txt](dist/README-zh.txt) (中文使用说明) — install, the F5 menu,
and removing the mod.

## Documentation

- [docs/story-dresses-and-wardrobe.md](docs/story-dresses-and-wardrobe.md) — the three-state wardrobe and why `Auto` is the default, the root cause of the 0.5.0 chapter-1 yacht "story dress does not apply" bug, how story_merge prevents a repeat, and what to check in the log
- [docs/optimization-from-mandy-mod.md](docs/optimization-from-mandy-mod.md) — optimization directions learned from the Mandy LarpMod experimental build (body profile injection, structured logging, secondary-protagonist detection, more)
- [docs/optimization-directions-0.9.md](docs/optimization-directions-0.9.md) — optimization directions from 0.9.0 (performance / stability / compatibility / features / engineering, with a priority table)
- [docs/optimization-directions.md](docs/optimization-directions.md) — historical: directions from the Alpha 4.0 era (mostly done in 0.5.0)

## Licence

GPL-3.0-or-later (see LICENSE, as upstream requires). This build is based on
upstream [Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod) Alpha 5.1,
which contains code ported from Darner (the hook mechanism, callhook, by TrustNo1 and
Darner's contributors). Our changes (Pre-load / F5 fix / A3 log) are released under
GPL-3.0-or-later as well.
