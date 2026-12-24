# vicki-mod-opt

Optimization build of [Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod),
based on upstream **Alpha 5.1**, following the engineering practices of
[larpcity/larp](https://github.com/larpcity/larp). Plays as Vicki (face, body,
hair, outfits) while Lucia's voice, phone, story and cutscenes stay.

## Two build lines

This fork ships two separate build lines with their own branches, version
series and artifact names:

| Line | Host | Branch | Latest | Release / files |
| --- | --- | --- | --- | --- |
| VODKA / larp-more-better | VODKA, larp-more-better v0.8.1+ (Hustler) | `0.10.0` (same as `main`) | `0.10.32` | [v0.10.32](https://github.com/ChanHing/vicki-mod/releases/tag/v0.10.32) · `VickyMod-0.10.32-windows.zip` · `vicki-mod.dll` / `vicki-mod.ini` / `vicki-mod.log` |
| LarpSandwich Native | LarpSandwich Native v0.1.3 – v0.1.9-beta, Anachronic v1.0.1 / v1.0.2 (Hustler, game build 1.0.2.1) | `native` | `0.1.3-native` | [native-v0.1.3](https://github.com/ChanHing/vicki-mod/releases/tag/native-v0.1.3) · `VickyMod-Native-0.1.3-windows.zip` · `for-LarpSandwichNative/vicki-mod-native.dll` / `vicki-mod-native.ini` / `vicki-mod-native.log` |

- **VODKA / larp-more-better** is the line documented below: person pass,
  three-state wardrobe, pre-loaded looks, bounded model/ped wait, 4
  all-or-nothing hooks, hot config, stale `local_player` fallback. Runs
  alongside Kerosene.
- **LarpSandwich Native / Anachronic** is a standalone `-native` line (no
  Kerosene): new-game Vicki face fix (follows the rebuilt player ped via
  `hook_ped` instead of the stale cached pointer, with a guard against
  abandoned same-model peds), loading-screen pause excluded from the person-pass
  timeout, upstream v0.1.6 → v0.1.9 source-checked, and idempotent IAT refresh
  for Anachronic's late-loaded `hustler_game.dll`. Both hosts use the same
  `vicki-mod-native.dll` in `bin\mods`. See the `native` branch README and
  [docs/changelog.md](https://github.com/ChanHing/vicki-mod/blob/native/docs/changelog.md)
  for details.

## Latest: 0.10.32

Release: `VickyMod-0.10.32-windows.zip` — `for-Darner/vicki-mod.dll`,
`for-CNF/winmm.dll`, `Install for VODKA.cmd`, `Install for larp-more-better.cmd`,
`README.txt`, `README-zh.txt`.

### Changes vs 0.10.31

- **Stale local-player pointer (transferred saves / Kerosene rebuilds).** After a
  save is imported or transferred, the game's cached `local_player()` pointer can
  name a ped that is not of Lucia's model. The mod used to wait 3000 ms for
  "the local player ped to be one of Lucia's model" and give up, leaving the
  game's own look. Each lead now remembers the ped of its model last seen by the
  dress hook (same `of_lead_model` check as before, never another model's ped;
  refreshed on every dress event, cleared on a new session) and `player_ped()`
  falls back to it while `local_player()` disagrees.
- **0.10.31 (in the same release).** VODKA maps the game image as a renamed
  module (`larp-image-<hash>.dll`), so `GetModuleHandleW("game_scarlett_master.exe")`
  missed and the mod stayed off (no F5 menu). `find_game()` now also walks the
  loader's module list (Toolhelp) and accepts the game by `wears::code_ready`;
  the log flushes every 250 ms and a 10 s line marks a lookup still running.
  Under VODKA set `menu_key = Home` in `vicki-mod.ini` (VODKA keeps F5–F10).
- Note: a save transferred from another setup can carry a look with no head or
  body (invisible Lucia). Kerosene's Restore Character / failsafe repairs it —
  save again right after `Lucia restored: head, body ok`.

> README keeps only the latest release and its diff from the previous version.
> Every older version (0.9.x – 0.10.31) is archived in
> [docs/changelog.md](docs/changelog.md).

## Install

- **VODKA**: copy `for-Darner/vicki-mod.dll` into the `mods` folder beside
  `vodka.exe` (launcher → **Mods → Open folder**), enable it, start the game.
  No renaming to `winmm.dll` is needed. Runs alongside Kerosene.
- **larp-more-better v0.8.1+**: copy `for-Darner/vicki-mod.dll` into the `mods`
  folder next to `larp-launcher.exe` (or run `Install for larp-more-better.cmd`).
  Runs alongside Kerosene.
- `vicki-mod.ini` and `vicki-mod.log` are written beside the DLL (the log rolls
  over at 2 MiB). Open the menu with F5 (rebindable: `menu_key` in the ini or the
  **Menu key** row); F6 writes a read-only state snapshot to the log.
- **Other mods**: VISE runs alongside fine. Modmee's editor also uses F5 —
  rebind one of them. `kerosene-protagonist-extra`'s Protagonist Mod overlaps
  this mod's face/body work — use one Vicky provider or test the pair first.
- Full usage: [dist/README.txt](dist/README.txt) (English),
  [dist/README-zh.txt](dist/README-zh.txt) (中文).

## Features

- **Person pass** — the game's own outfits (story costumes, wardrobe, shops,
  Kerosene) pass through untouched; the every-frame hook fixes Vicki's face and
  body categories on the live MetaPed ped (28 pieces), one piece per category,
  additions before removals. Head and hair stay fully with the game / Kerosene /
  the player.
- **Three-state wardrobe (`Off` / `Auto` / `On`, default `Auto`)** — `Auto` lets
  the game/Kerosene dress her while the person pass keeps her face and body.
- **Pre-load** — every look is loaded once when the character is taken, so
  switching looks is a pointer swap (no disk read on the game thread).
- **Bounded model/ped wait** — `model_wait_ms` (default 3000, 0 disables):
  models or peds still streaming in are waited for on the frame hook, with
  revocable redirect rules (generation-checked) and a fallback to the own look.
- **Safe hooks & hot config** — 4 hooks placed all-or-nothing with rollback and
  read-back; `vicki-mod.ini` hot-reloads and skips unchanged files; log lines
  carry `[tag]` partitions; 11 host tests in `source/logic` (`vicki-logic`).
- **Removed**: body-shape/height/muscle sliders (Kerosene Body Shape owns them),
  skin/tattoo routes, offline story-outfit merge, watchdog — details in the
  changelog.

## Build

```sh
scripts/build.sh    # cargo-zigbuild + zig (cross linker, windows-gnu target)
```

Source is in `source/`. Tests: `cd source && cargo test -p vicki-logic`.

## Documentation

- [docs/changelog.md](docs/changelog.md) — full archive of release notes
  (0.9.x – 0.10.32), removed features and earlier history
- [docs/story-dresses-and-wardrobe.md](docs/story-dresses-and-wardrobe.md) — the
  three-state wardrobe, why `Auto` is the default, chapter-1 yacht bug, what to
  check in the log
- [docs/body-shape-research.md](docs/body-shape-research.md) — Kerosene
  body-control mechanism and port research
- [docs/skin-routes.md](docs/skin-routes.md), [docs/optimization-from-mandy-mod.md](docs/optimization-from-mandy-mod.md),
  [docs/optimization-directions-0.9.md](docs/optimization-directions-0.9.md),
  [docs/optimization-directions.md](docs/optimization-directions.md) — historical notes

## Licence

GPL-3.0-or-later (see LICENSE, as upstream requires). Based on upstream
[Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod) Alpha 5.1,
which contains code ported from Darner (hook mechanism, callhook, by TrustNo1
and Darner's contributors). The configurable menu key is ported from
[Sweet-Victory/protagonist-swap-mod](https://github.com/Sweet-Victory/protagonist-swap-mod)
alpha 2.2 (GPL-3.0-or-later).
