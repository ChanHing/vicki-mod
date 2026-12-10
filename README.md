# vicki-mod-opt

Optimization project for [Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod),
following the engineering practices of [larpcity/larp](https://github.com/larpcity/larp/releases)
latest stable **v1.3.0**.

## Current version: 0.9.0 (upstream Alpha 5.0 + three ported optimizations)

Release file: `VickyMod-0.9.0-windows.zip` (for-Darner/vicki-mod.dll, for-CNF/winmm.dll, README.txt, README-zh.txt)

### Based on: upstream Alpha 5.0 (2026-12-10)

Upstream 5.0 is a scheme-level rework: per-lead outfit management, a roster of all
characters, Swap places, wardrobe guards fixing the invisible-Vicki bug, watch.rs
outfit-registry observation, and the base skin composed by the game's own composer
(the datapatch memory-patch scheme and the lipstick rule are gone upstream).

### The three optimizations ported into our 0.9.0

| Item | What it does |
|---|---|
| **Pre-load** | `take()` loads every look of a character once, when she is taken; `put_on()` switches outfits via the pre-loaded pointer, skipping the `load_look()` disk read — switching drops from hundreds of ms to a few ms. |
| **F5 fix** | The UI thread sets a 300 ms suppression window when it detects F5, so the game cannot read F5 in that period — fixes the first-person switch on F5 (a conflict with the WorldSmith trainer, which binds F5 to a camera toggle). |
| **A3 log** | One kept-open file handle with batched writes, a header carrying the machine's facts (host/pid/CPUs/RAM), and a roll-over at 2 MiB (vicki-mod.log.1). |

Not ported: A1 datapatch acceleration (upstream abandoned the memory-patch scheme),
the watchdog (upstream fixed the invisible bug with wardrobe guards).

### Build

```sh
scripts/build.sh    # needs cargo-zigbuild + zig (zig acts as the cross linker, windows-gnu target)
```

Source in `source/` (upstream Alpha 5.0 + the changes above).

## Usage

See [dist/README.txt](dist/README.txt) (English) and
[dist/README-zh.txt](dist/README-zh.txt) (中文使用说明) — install, the F5 menu,
and removing the mod.

## Documentation

- [docs/optimization-directions-0.9.md](docs/optimization-directions-0.9.md) — optimization directions from 0.9.0 (performance / stability / compatibility / features / engineering, with a priority table)
- [docs/optimization-directions.md](docs/optimization-directions.md) — historical: directions from the Alpha 4.0 era (mostly done in 0.5.0)

## Licence

GPL-3.0-or-later (see LICENSE, as upstream requires). This build is based on
upstream [Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod) Alpha 5.0,
which contains code ported from Darner (the hook mechanism, callhook, by TrustNo1 and
Darner's contributors). Our changes (Pre-load / F5 fix / A3 log) are released under
GPL-3.0-or-later as well.
