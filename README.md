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

- zip `VickyMod-Tequila-0.2.1-windows.zip`
- DLL `for-Tequila/vicki-mod-tequila.dll`
- settings `vicki-mod-tequila.ini`, log `vicki-mod-tequila.log` (beside the DLL)
- tag `tequila-v0.2.1`

## Latest: 0.2.1-tequila

Release package: `VickyMod-Tequila-0.2.1-windows.zip` — `for-Tequila/vicki-mod-tequila.dll`,
`Install for Tequila.cmd`, `README.txt`, `README-zh.txt`. See
[docs/changelog.md](docs/changelog.md) for the full release history (0.1.0 – 0.2.0).

### Changes vs 0.2.0-tequila

- **Mosaic skin fix after a Kerosene whole-look rebuild** — in the 0.2.0 runtime
  log (17:58:38–18:01:15, outfits filed under `0x7901081f`), Vicki's skin
  turned into a mosaic and only returned to normal after a save reload.
  Kerosene's whole-look rebuild (≥8 categories) landed on a ped that already
  wore Vicki's face and left her face/body items attached with another
  wardrobe's 12-byte MetaPed key (or with their textures no longer resident).
  The person pass compares only `(category, item)`, so it reported "already
  hold Vicki's person pieces" while the wrong keys were still on the ped.
  Once the ped is quiet, the mod now puts the snapshot's known-good keys back
  (requesting the asset first when not resident), bounded to 12 s and spaced
  by 400 ms so it never fights Kerosene's rebuild; `keep_fitness` no longer
  overwrites a snapshot key with a live key for the same item. Log lines:
  `Kerosene rebuilt the look under Vicki's face; ... putting Vicki's own keys
  back`, `Vicki's face/body keys are back in place`.
- Checked on this machine (`cargo check` clean, 14 `vicki-logic` tests pass);
  Windows runtime log for 0.2.1 is pending.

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
