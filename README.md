# Vicki Mod Native

Standalone build line for **LarpSandwich Native** (Hustler engine, v0.1.3-beta+,
game build 1.0.2.1). Plays as Vicki (face, body, hair, outfits) while Lucia's
voice, phone, story and cutscenes stay.

This is **not** the VODKA / larp-more-better line. That line lives on branch
`0.10.0` (and `main`), its latest is `0.10.32`, and its files are
`VickyMod-0.10.32-windows.zip`, `vicki-mod.dll`, `vicki-mod.ini`,
`vicki-mod.log`. This branch has its own version series (`*-native`), its own
artifact names and its own notes:

- zip `VickyMod-Native-0.1.0-windows.zip`
- DLL `for-LarpSandwichNative/vicki-mod-native.dll`
- settings `vicki-mod-native.ini`, log `vicki-mod-native.log` (beside the DLL)
- tag `native-v0.1.0`

## Latest: 0.1.0-native

Release: `VickyMod-Native-0.1.0-windows.zip` — `for-LarpSandwichNative/vicki-mod-native.dll`,
`Install for LarpSandwich Native.cmd`, `README.txt`, `README-zh.txt`.

### First Native release (based on VODKA/lmb 0.10.32)

- **Game lookup** — LarpSandwich loads `bin\mods\*.dll` before any game code
  runs, and its `larp.exe` is the game's original bytes plus two sections at
  the end (original code, data and RVAs kept). The module-list + `code_ready`
  lookup finds it; the file-name / PE-header fast path misses as expected.
- **Input hidden while the menu is open** — Hustler's input layer
  (`hustler_game.dll`) reads keyboard and pads through its own imports rather
  than the game's, so `iat` redirects `GetAsyncKeyState`, `XInputGetState` and
  `GetRawInputData` in **every** loaded module (this DLL's own imports
  excepted; log adds `(in N modules)`).
- **Host hotkeys kept out** — a `WH_GETMESSAGE` hook on the host's first thread
  blanks key messages for the game window while the menu is open or for the
  menu key itself, so Hustler's F5–F10 window hotkeys do not fire. The 300 ms
  post-toggle suppression now follows the chosen menu key (was F5 only).
- **Own module handle** — the menu window class and the picker's
  `WH_MOUSE_LL` hook use this DLL's module handle (`GetModuleHandleExW` from an
  address), not the host exe's.
- **Same core as 0.10.32** — person pass, three-state wardrobe, pre-loaded
  looks, bounded model/ped wait, resilient hooks, hot config, stale
  `local_player()` fallback; details in [docs/changelog.md](docs/changelog.md).

## Install

- **LarpSandwich Native (Hustler, v0.1.3-beta+)**: copy
  `for-LarpSandwichNative/vicki-mod-native.dll` into `bin\mods` beside
  `larp.exe` (the launcher's MODS tab installs to the same place), or run
  `Install for LarpSandwich Native.cmd`. No renaming; `LARP_NO_MODS=1` turns
  mods off. Keep the name `vicki-mod-native.dll`.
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
