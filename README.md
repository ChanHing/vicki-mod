# Vicki Mod Native

Standalone build line for **LarpSandwich Native** (Hustler engine,
v0.1.3 – **v0.1.9-beta** source-checked; **v0.1.6-beta** runtime-tested;
game build 1.0.2.1). Plays as Vicki (face, body, hair,
outfits) while Lucia's voice, phone, story and cutscenes stay.

This is **not** the VODKA / larp-more-better line. That line lives on branch
`0.10.0` (and `main`), its latest is `0.10.32`, and its files are
`VickyMod-0.10.32-windows.zip`, `vicki-mod.dll`, `vicki-mod.ini`,
`vicki-mod.log`. This branch has its own version series (`*-native`), its own
artifact names and its own notes:

- zip `VickyMod-Native-0.1.2-windows.zip`
- DLL `for-LarpSandwichNative/vicki-mod-native.dll`
- settings `vicki-mod-native.ini`, log `vicki-mod-native.log` (beside the DLL)
- tag `native-v0.1.2`

## Latest: 0.1.2-native

Release: `VickyMod-Native-0.1.2-windows.zip` — `for-LarpSandwichNative/vicki-mod-native.dll`,
`Install for LarpSandwich Native.cmd`, `README.txt`, `README-zh.txt`.

### Changes vs 0.1.1-native

- **New game face fix** — Vicki's face no longer stays off the player in a new
  game until a save is loaded. After the game rebuilds the player ped, the
  game's cached local-player pointer can keep naming the old ped, whose
  memory still reads as a Lucia-model ped already carrying Vicki's pieces;
  the person self-test reported OK on that old ped and self-heal never queued
  for the rebuilt one. The person pass, self-test and self-heal now follow the
  ped the dress hook dressed right after a build of the lead's model
  (`hook_ped`), while it is readable; a later dress of an abandoned ped of the
  same model does not take its place.
- **Loading screen no longer kills the pass** — the pass queued for the
  rebuilt ped used to time out across the loading screen (the every-frame
  hook is not called then, so its 4 s wall-clock timeout had already expired
  and the ped's MetaPed was not readable on the first frame back) and gave up
  for good. Time without frames is now left out of the pass's timeout and the
  pass keeps retrying until the ped's MetaPed is readable.
- Loading a save is unaffected: its outfit already carries Vicki's whole look.
- **Upstream v0.1.7–v0.1.9-beta source-checked** — the diff from v0.1.6-beta
  changes the mod loader (`mods.rs` unchanged), `larp.exe` layout
  (`prepare.rs` unchanged), window hotkeys and input layer structure not at
  all; the new upstream hooks (DualSense, lamps, record-set guard, record
  room) use RVAs unrelated to this mod's five hook locations. No DLL logic
  change was needed. Runtime verification of 0.1.2 is still pending on
  v0.1.6-beta / v0.1.9-beta.

## Changes in 0.1.1-native vs 0.1.0-native

- **Verified against LarpSandwich Native v0.1.5-beta** (also covers
  v0.1.3/v0.1.4). Upstream v0.1.5 changes the renderer, DLSS 5/openNR, game
  priority, RTX 30 frame generation and the launcher; the mod loader
  (`mods.rs`, `start.rs`), `larp.exe` layout (`system/program.rs`), import
  table (`system/imports.rs`), Hustler input layer (`hustler-input`) and
  window hotkeys (`system/window.rs`) are **unchanged**, and the new Hustler
  patches (`FOV_ASPECT_CALL 0x416323B`, priority class) do not overlap this
  mod's five hook sites. No DLL code change was needed beyond the version
  string — the 0.1.0 compatibility work still applies.
- **Mod folders** — `larp.exe` always loads `bin\mods\*.dll/.asi`, and when
  started from the launcher also the folder in `LARP_MODS_DIR` (the
  launcher's **Open Mods Folder** opens `LarpSandwich\mods`). The installer
  keeps using `bin\mods` because it works both with and without the launcher;
  files in either folder show up under the launcher's MODS tab.
- **VISE layout note** — current launchers place VISE as `xinput1_4.dll` +
  `vise_core.dll` beside `larp.exe` in `bin\` (older `mods\vise_loader.dll` /
  `bin\vise\vise_core.dll` are reported as WRONG FOLDER). This mod still
  coexists: input redirection patches imports of every loaded module,
  including modules loaded through VISE's `xinput1_4.dll` proxy, and its own
  imports are skipped so the menu reads real keys.
- README / changelog / dist notes updated for v0.1.5-beta.

## Install

- **LarpSandwich Native (Hustler, v0.1.3-beta – v0.1.9-beta)**: copy
  `for-LarpSandwichNative/vicki-mod-native.dll` into `bin\mods` beside
  `larp.exe`, or run `Install for LarpSandwich Native.cmd`. No renaming;
  `LARP_NO_MODS=1` turns mods off. Keep the name `vicki-mod-native.dll`.
  (`LarpSandwich\mods`, opened by the launcher's **Open Mods Folder**, also
  loads when the game is started from the launcher; `bin\mods` is the one
  that always works.)
- Start the game as usual; press **F5** (rebindable: `menu_key` in
  `vicki-mod-native.ini` or the **Menu key** row) to open the menu; **F6**
  writes a read-only state snapshot to the log.
- `vicki-mod-native.ini` and `vicki-mod-native.log` are written beside the DLL
  (`bin\mods`); the log rolls over at 2 MiB.
- **Other mods**: VISE runs alongside. `kerosene-protagonist-extra` overlaps
  this mod's face/body work — use one Vicky provider. Modmee's editor also uses
  F5 — rebind one of them. Kerosene can stay installed.
- Full usage: [dist/README.txt](dist/README.txt) (English),
  [dist/README-zh.txt](dist/README-zh.txt) (中文).

## Build

```sh
scripts/build.sh    # cargo-zigbuild + zig (cross linker, windows-gnu target)
```

Output: `dist/for-LarpSandwichNative/vicki-mod-native.dll`.
Source is in `source/`. Tests: `cd source && cargo test -p vicki-logic`.

## Documentation

- [docs/changelog.md](docs/changelog.md) — Native line release history
- VODKA / larp-more-better line: branch `0.10.0` (its `docs/changelog.md` has
  the full 0.9.x – 0.10.32 history)

## Licence

GPL-3.0-or-later (see LICENSE, as upstream requires). Based on upstream
[Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod) Alpha 5.1,
which contains code ported from Darner (hook mechanism, callhook, by TrustNo1
and Darner's contributors). The configurable menu key is ported from
[Sweet-Victory/protagonist-swap-mod](https://github.com/Sweet-Victory/protagonist-swap-mod)
alpha 2.2 (GPL-3.0-or-later).
