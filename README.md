# Vicki Mod Tequila

Standalone build line for **Tequila v1.0.0** (its **Native PC renderer**
mode; source-checked; the main target since 0.2.0), and also for
**LarpSandwich Native** (Hustler engine, v0.1.3 – **v0.1.9-beta**
source-checked; **v0.1.6-beta** runtime-tested) and **Anachronic** (v1.0.1 /
**v1.0.2**, Hustler engine; source-checked); game build 1.0.2.1. Plays as
Vicki (face, body, hair, outfits) while Lucia's voice, phone, story and
cutscenes stay.

This is **not** the VODKA / larp-more-better line. That line lives on branch
`0.10.0` (and `main`), its latest is `0.10.32`, and its files are
`VickyMod-0.10.32-windows.zip`, `vicki-mod.dll`, `vicki-mod.ini`,
`vicki-mod.log`. The Tequila line lives on branch `tequila` (renamed from
`native` in 0.2.0; old tags `native-v0.1.0` – `native-v0.1.3` are unchanged),
with its own version series (`*-tequila`), its own artifact names and its own
notes:

- zip `VickyMod-Tequila-0.2.0-windows.zip`
- DLL `for-Tequila/vicki-mod-tequila.dll`
- settings `vicki-mod-tequila.ini`, log `vicki-mod-tequila.log` (beside the DLL)
- tag `tequila-v0.2.0` (pending)

## Latest: 0.2.0-tequila

Release package: `VickyMod-Tequila-0.2.0-windows.zip` — `for-Tequila/vicki-mod-tequila.dll`,
`Install for Tequila.cmd`, `README.txt`, `README-zh.txt`.

### Changes vs 0.1.3-native (last release of the old Native line)

- **Renamed to the Tequila line (`0.2.0-tequila`)** — Tequila (Native PC
  renderer) is now the main target; LarpSandwich Native and Anachronic stay
  supported with the same DLL. Everything named Native is renamed: zip
  `VickyMod-Tequila-0.2.0-windows.zip`, folder `for-Tequila/`, DLL
  `vicki-mod-tequila.dll`, settings `vicki-mod-tequila.ini`, log
  `vicki-mod-tequila.log`, installer `Install for Tequila.cmd`, branch
  `tequila`, tag `tequila-v0.2.0`. An existing `vicki-mod-native.ini` beside
  the DLL is copied to `vicki-mod-tequila.ini` once on first load, so
  Tequila players keep their settings; the old `vicki-mod-native.dll` should
  be deleted from `mods\` so only one copy loads.

- **Kerosene coexistence (`kerosene_compat = auto` / `on` / `off`)** — when
  Kerosene / ViceHook is loaded, the person pass yields while Kerosene rebuilds
  a look (Restore Character, Repair Automatically, Wear Their Look, wardrobe)
  instead of pushing Vicki's 28 face/body pieces into a half-applied look via
  the shared `DirectEquipItem` queue. Whole-look bursts (≥8 categories) trigger
  a 3 s yield; external MetaPed churn defers the pass by at least 350 ms; the
  settle window grows to 1.2 s (1.5 s for self-heal, 8 s cooldown), and the
  retry budget widens to 45 s / 150 tries. Vicki's face still comes back once
  Kerosene stops writing; the head (hair, colour, layers, headwear) and bones
  remain entirely with Kerosene / the game. `auto` detects the loaded module
  every 2 s, so Kerosene loading late is covered; `on` forces the pacing and
  `off` restores the original timing.
- **Tequila v1.0.0 (Native PC renderer) support** — Tequila's Native mode
  regenerates the program from the user's 1.0.2.1 copy: the original bytes
  stay where they are and two sections (`.pcdata`, `.pctext`, magic `HUSTLER2`)
  are appended, so every game RVA is unchanged. A full scan of Tequila
  1.0.0's patch table (150+ `larp-game` hook sites plus the engine's own
  detours) found **zero overlap** with this mod's five hook RVAs, and no
  patch within 0x80 bytes of them; the only shared engine address is the
  critical-section lock `0x4b40`, which Tequila spin-fixes but which this
  mod only calls by address (its trampoline preserves the semantics). Tequila
  loads `mods\*.dll` on its main thread before its own hooks, and the
  `tequila.exe` main module passes the mod's module-list + `code_ready`
  lookup, so the dress/build/session/every-frame hooks install as on Hustler.
  **Adapted hotkey path and conflict-free default key**: Tequila Native reads
  F5 as its on-foot toggle and F6/F8/F10 from the game window's messages (past
  an IAT-only shield), and Hustler hosts bind F5-F10; the default menu key is
  now **Home** (unbound in both), so no host hotkey collides with opening the
  menu. Old `vicki-mod-tequila.ini` files that still say `menu_key = F5` are
  moved to Home once (ini_version 11). 0.2.0-tequila also detects
  `tequila_native.dll` and places the same window-message shield it already
  used for Hustler (retried every 2 s if it cannot be placed yet), so a player
  who rebinds the menu key back to F5 still does not trigger Tequila's on-foot
  toggle when the menu opens. Tequila's **Classic** mode runs the console
  version (no 1.0.2.1 x64 image) and is not supported; the mod simply stays
  off there. Checked that this DLL carries none of Tequila's job-code address
  constants, so Tequila's job hooks stay on.
- **Fitness / body shape fix (muscle no longer freezes at Vicki's default)** —
  the game keeps the lead's workout result in the live MetaPed body-shape slot
  `1e047664` (Modmee's `shape_slot`: "fitness is part of the live appearance")
  and, when it rebuilds the body, in the body layers (`bodyuppers` /
  `bodylowers`). Both were lost: the person pass forced Vicki's snapshot body
  layers over the fit variant, and an outfit re-application put the look's
  stock default shape (`60b2aa8f` for Vicki, `9d40f390` for Lucia) over a fit
  shape. The mod now adopts a non-stock Vicki body-layer piece from the live
  ped into the snapshot, remembers the live `1e047664` piece, adopts a new
  non-default shape from the game (a workout rebuild), and puts the held fit
  shape back with `DirectEquipItem` when an outfit resets it to a stock
  default. The shape slot is never in the 28-piece person table, never
  forced, never removed; a fresh session adopts the shape from the rebuilt
  ped instead of restoring an old one. Log lines: `body shape 1e047664:...
  taken as the live fitness shape`, `the game changed the body shape
  (fitness) to ...: kept`, `the outfit reset the body shape to ...; the
  fitness shape ... put back`, `body layer ...:... from the game kept as
  Vicki's fitness body`.
- **Why this is the real conflict** (from `dist/for-Tequila/jianyi.txt`):
  this mod never writes hair, bones or body-shape controls, and its five hook
  RVAs do not overlap Kerosene's bodyshape/pose hooks. The overlap is the 28
  face/body MetaPed categories and the game's asynchronous equip queue;
  Kerosene's per-frame head/neck bone work (9.2 ms/frame in that log) plus our
  async face/body swaps during a driving pose is what can make hair/headwear
  look detached. The other findings in `jianyi.txt` (wrong `data\7952987A`
  Series X profile, 1.5 GB texture cap, texture streaming, experimental frame
  generation) are rendering-side, not a mod conflict. Note its suggested
  `mods\vicki-mod.ini` belongs to the VODKA line; the Tequila line reads
  `vicki-mod-tequila.ini`.
- Checked on this machine (`cargo check` clean, 14 `vicki-logic` tests pass);
  Windows runtime log for 0.2.0 is still pending.

## Install

- **Tequila v1.0.0 (Native PC renderer, main target)**: copy
  `for-Tequila/vicki-mod-tequila.dll` into `mods\` beside `tequila.exe` in
  the Tequila root folder, or run `Install for Tequila.cmd` (drag the Tequila
  root folder or `tequila.exe` onto it). The launcher's Mod Manager lists and
  toggles it — `mods\all-off.txt` and `LARP_NO_MODS=1` turn mods off.
  Tequila also reads `native\mods`, but the root `mods\` is the one the
  launcher manages and the one that always works. In Tequila's launcher pick
  **Experimental: Native PC renderer** (Classic runs the console version and
  the mod stays off). Delete any old `vicki-mod-native.dll` from `mods\`; an
  old `vicki-mod-native.ini` is copied to `vicki-mod-tequila.ini` once.
  `vicki-mod-tequila.ini` / `.log` are written beside the DLL (`mods\`).
  **Home** is the menu key (unbound in Tequila Native); if you rebind it to
  F5, the window-message shield keeps Tequila's F5 on-foot toggle from firing
  on that key or while the menu is open.
- **LarpSandwich Native (Hustler, v0.1.3-beta – v0.1.9-beta)**: copy
  `for-Tequila/vicki-mod-tequila.dll` into `bin\mods` beside
  `larp.exe`, or run `Install for Tequila.cmd`. No renaming;
  `LARP_NO_MODS=1` turns mods off. Keep the name `vicki-mod-tequila.dll`.
  (`LarpSandwich\mods`, opened by the launcher's **Open Mods Folder**, also
  loads when the game is started from the launcher; `bin\mods` is the one
  that always works.)
- **Anachronic (Hustler, v1.0.1 / v1.0.2)**: copy the same
  `for-Tequila/vicki-mod-tequila.dll` into `bin\mods` beside
  `bin\larp.exe` (or drag your Anachronic folder onto the same installer — it
  accepts both `Anachronic.exe` and `bin\larp.exe`). The launcher's **Mods**
  page lists and toggles it; `LARP_NO_MODS=1` disables all mods, and `mods`
  beside `Anachronic.exe` also loads when started from the launcher
  (`LARP_MODS_DIR`). `bin\mods` works with or without the launcher.
- Start the game as usual; press **Home** (rebindable: `menu_key` in
  `vicki-mod-tequila.ini` or the **Menu key** row) to open the menu; **F6**
  while the menu is open writes a read-only state snapshot to the log.
- `vicki-mod-tequila.ini` and `vicki-mod-tequila.log` are written beside the DLL
  (`mods\` or `bin\mods`); the log rolls over at 2 MiB.
- **Other mods**: VISE runs alongside. `kerosene-protagonist-extra` overlaps
  this mod's face/body work — use one Vicky provider. **Modmee Character
  Editor** also edits the leads' face/body (and defaults to F5 — this mod's
  Home default avoids the clash); 0.2.0-tequila detects `modmee.asi` and logs
  a one-line coexistence note — use one Vicki provider, not both at once.
  Kerosene can stay installed: 0.2.0-tequila auto-detects
  it and paces the person pass around its look rebuilds (`kerosene_compat = auto`,
  changeable in `vicki-mod-tequila.ini`); do not pick Vicki in Kerosene's Model
  Changer.
- Full usage: [dist/README.txt](dist/README.txt) (English),
  [dist/README-zh.txt](dist/README-zh.txt) (中文).

## Build

```sh
scripts/build.sh    # cargo-zigbuild + zig (cross linker, windows-gnu target)
```

Output: `dist/for-Tequila/vicki-mod-tequila.dll`.
Source is in `source/`. Tests: `cd source && cargo test -p vicki-logic`.

## Documentation

- [docs/changelog.md](docs/changelog.md) — Tequila line release history (Native line 0.1.0–0.1.3, renamed in 0.2.0)
- VODKA / larp-more-better line: branch `0.10.0` (its `docs/changelog.md` has
  the full 0.9.x – 0.10.32 history)

## Licence

GPL-3.0-or-later (see LICENSE, as upstream requires). Based on upstream
[Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod) Alpha 5.1,
which contains code ported from Darner (hook mechanism, callhook, by TrustNo1
and Darner's contributors). The configurable menu key is ported from
[Sweet-Victory/protagonist-swap-mod](https://github.com/Sweet-Victory/protagonist-swap-mod)
alpha 2.2 (GPL-3.0-or-later).
