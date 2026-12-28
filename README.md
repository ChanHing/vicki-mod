# Vicki Mod Native

Standalone build line for **LarpSandwich Native** (Hustler engine,
v0.1.3 – **v0.1.9-beta** source-checked; **v0.1.6-beta** runtime-tested)
and **Anachronic** (v1.0.1 / **v1.0.2**, Hustler engine; source-checked),
game build 1.0.2.1. Plays as Vicki (face, body, hair, outfits) while Lucia's
voice, phone, story and cutscenes stay.

This is **not** the VODKA / larp-more-better line. That line lives on branch
`0.10.0` (and `main`), its latest is `0.10.32`, and its files are
`VickyMod-0.10.32-windows.zip`, `vicki-mod.dll`, `vicki-mod.ini`,
`vicki-mod.log`. This branch has its own version series (`*-native`), its own
artifact names and its own notes:

- zip `VickyMod-Native-0.1.3-windows.zip`
- DLL `for-LarpSandwichNative/vicki-mod-native.dll`
- settings `vicki-mod-native.ini`, log `vicki-mod-native.log` (beside the DLL)
- tag `native-v0.1.3`

## Latest: 0.1.3-native

Release: `VickyMod-Native-0.1.3-windows.zip` — `for-LarpSandwichNative/vicki-mod-native.dll`,
`Install for LarpSandwich Native.cmd`, `README.txt`, `README-zh.txt`.

### Changes vs 0.1.2-native

- **Anachronic support merged into this line** — Anachronic v1.0.1 / v1.0.2
  uses the same Hustler engine, game build (`b99f876b…`, 1.0.2.1) and five
  hook sites, with no overlap against its upstream hooks; the same DLL covers
  it with no separate build line or file names.
- **Late Hustler input layer** — Anachronic maps `hustler_game.dll` only when
  the title starts, after the mod's first IAT pass. `iat::install()` is
  idempotent and is now re-applied for the first minute (only logging when the
  set of redirected imports changes), so the menu keys stay hidden from the
  input layer however late it arrives.
- Core 0.1.2-native new-game face fix and loading-screen pass fix are unchanged.
- Runtime verification of 0.1.3 on Anachronic / v0.1.9-beta is still pending.

## Install

- **LarpSandwich Native (Hustler, v0.1.3-beta – v0.1.9-beta)**: copy
  `for-LarpSandwichNative/vicki-mod-native.dll` into `bin\mods` beside
  `larp.exe`, or run `Install for LarpSandwich Native.cmd`. No renaming;
  `LARP_NO_MODS=1` turns mods off. Keep the name `vicki-mod-native.dll`.
  (`LarpSandwich\mods`, opened by the launcher's **Open Mods Folder**, also
  loads when the game is started from the launcher; `bin\mods` is the one
  that always works.)
- **Anachronic (Hustler, v1.0.1 / v1.0.2)**: copy the same
  `for-LarpSandwichNative/vicki-mod-native.dll` into `bin\mods` beside
  `bin\larp.exe` (or drag your Anachronic folder onto the same installer — it
  accepts both `Anachronic.exe` and `bin\larp.exe`). The launcher's **Mods**
  page lists and toggles it; `LARP_NO_MODS=1` disables all mods, and `mods`
  beside `Anachronic.exe` also loads when started from the launcher
  (`LARP_MODS_DIR`). `bin\mods` works with or without the launcher.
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
