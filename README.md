# Vicki Mod Native

Standalone build line for **LarpSandwich Native** (Hustler engine,
**v0.1.5-beta** tested, game build 1.0.2.1). Plays as Vicki (face, body, hair,
outfits) while Lucia's voice, phone, story and cutscenes stay.

This is **not** the VODKA / larp-more-better line. That line lives on branch
`0.10.0` (and `main`), its latest is `0.10.32`, and its files are
`VickyMod-0.10.32-windows.zip`, `vicki-mod.dll`, `vicki-mod.ini`,
`vicki-mod.log`. This branch has its own version series (`*-native`), its own
artifact names and its own notes:

- zip `VickyMod-Native-0.1.1-windows.zip`
- DLL `for-LarpSandwichNative/vicki-mod-native.dll`
- settings `vicki-mod-native.ini`, log `vicki-mod-native.log` (beside the DLL)
- tag `native-v0.1.1`

## Latest: 0.1.1-native

Release: `VickyMod-Native-0.1.1-windows.zip` — `for-LarpSandwichNative/vicki-mod-native.dll`,
`Install for LarpSandwich Native.cmd`, `README.txt`, `README-zh.txt`.

### Changes vs 0.1.0-native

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

- **LarpSandwich Native (Hustler, v0.1.3-beta – v0.1.5-beta)**: copy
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
