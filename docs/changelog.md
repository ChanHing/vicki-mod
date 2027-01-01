# Vicki Mod Tequila — release history

Release notes for the **Tequila build line**: **Tequila v1.0.0 (Native PC
renderer)** is the main target since 0.2.0, with **LarpSandwich Native and
Anachronic** (Hustler engine) still supported. Up to `0.1.3-native` the line
was called the Native line (branch `native`, tags `native-v0.1.0` –
`native-v0.1.3`, files `vicki-mod-native.*`); `0.2.0-tequila` renamed it to
the Tequila line (branch `tequila`, files `vicki-mod-tequila.*`) and an old
`vicki-mod-native.ini` is copied to the new name once. The VODKA /
larp-more-better line is separate: branch `0.10.0`, latest `0.10.32`, with
its own full history (0.9.x – 0.10.32) in that branch's
`docs/changelog.md`.

## 0.2.1-tequila

Fix for Vicki's skin turning into a mosaic during a Kerosene whole-look rebuild
(the `vicki-mod-tequila.log` 17:58:38–18:01:15 episode, outfits filed under
`0x7901081f`, which cleared only after a save reload). Package
`VickyMod-Tequila-0.2.1-windows.zip`; tag `tequila-v0.2.1`.

- **Key repair after a Kerosene rebuild**: a whole-look rebuild (≥8 categories)
  landing on a ped that already wore Vicki's face could leave her 28 face/body
  items attached with another wardrobe's 12-byte MetaPed key or with their
  textures no longer resident. The person pass only compares (category, item),
  so it reported "already hold Vicki's person pieces" while the skin rendered
  as a mosaic. Once the ped is quiet, the mod now re-equips the snapshot's
  known-good keys (requesting the asset first when it is not resident), bounded
  to 12 s and spaced by 400 ms so it never fights Kerosene. `keep_fitness` no
  longer overwrites a snapshot key with a live key for the same item, so the
  good key survives the rebuild. Log lines: `Kerosene rebuilt the look under
  Vicki's face; ... face/body pieces have another key or no texture ...: putting
  Vicki's own keys back`, `Vicki's face/body keys are back in place`.
- Checked on this machine (`cargo check` clean, 14 `vicki-logic` tests pass);
  Windows runtime log for 0.2.1 is pending.

## 0.2.0-tequila

Renamed to the Tequila line (Tequila is now the main target), fitness / body
shape fix (working out changes Vicki's body), Kerosene anti-conflict
adaptation (prompted by the `jianyi.txt` report in `dist/for-Tequila`,
Kerosene 0.15.0-alpha + Vicki Mod, hair misalignment while driving) and
Tequila v1.0.0 (Native PC renderer) support. Package
`VickyMod-Tequila-0.2.0-windows.zip`; tag `tequila-v0.2.0`.

- **Tequila line rename**: zip `VickyMod-Tequila-0.2.0-windows.zip`; dist
  folder `for-Tequila/`; DLL `vicki-mod-tequila.dll`; settings
  `vicki-mod-tequila.ini`; log `vicki-mod-tequila.log`; installer
  `Install for Tequila.cmd` (Tequila root `mods\` first, still accepts
  LarpSandwich / Anachronic `bin\mods`); window title and log header
  `Vicki Mod Tequila`; version `0.2.0-tequila`; branch `tequila`; tags
  `tequila-v*`. On first load, if `vicki-mod-tequila.ini` is missing and
  `vicki-mod-native.ini` is beside the DLL, the old file is copied over once
  (so existing users keep `menu_key`, looks, `kerosene_compat`, ...).
- **Fitness / body shape fix**: the game keeps the lead's workout result in
  the live MetaPed body-shape slot `1e047664` and in the body layers
  (`bodyuppers` / `bodylowers`). The person pass forced Vicki's snapshot body
  layers back over the fit variant, and an outfit re-application put the
  look's stock default shape over a fit shape, so muscle never changed. The
  mod now adopts a non-stock Vicki body-layer piece from the live ped, adopts
  a new non-default live shape (a workout rebuild), and puts a held fit shape
  back with `DirectEquipItem` (250 ms limit) when an outfit resets it to a
  stock default (`9d40f390` / `60b2aa8f` / `8595c4c1`); `1e047664` is never in
  the 28-piece person table, never forced, never removed. A fresh session
  takes the shape from the rebuilt ped. Log lines: `body shape 1e047664:...
  taken as the live fitness shape`, `the game changed the body shape
  (fitness) to ...: kept`, `the outfit reset the body shape to ...; the
  fitness shape ... put back`, `body layer ...:... from the game kept as
  Vicki's fitness body`. Unit tests: 14 in `vicki-logic`.

- **Tequila v1.0.0 (Native PC renderer)** (source-checked against
  `recompdev/tequila` commit `4d90112`, release `v1.0.0`,
  build `e5ae11a553eb-20261230034931`): Tequila Native's
  `system/program.rs` makes `native\tequila.exe` from the user's 1.0.2.1
  copy without moving a byte of the original (two sections `.pcdata` /
  `.pctext` are appended, magic `HUSTLER2`, entry points at `tequila_start`
  in `tequila_native.dll`), so every game RVA is unchanged. Full-text scan of
  Tequila's patch tables (`larp-game`'s 150+ hook sites and the engine's
  detours) found zero occurrences of this mod's five hook RVAs
  (`0x2778520`, `0xdc3fb0`, `0x26738d0`, `0x21f1fe4`, `0xc4ce10`) and none
  within 0x80 bytes; the only shared engine function is the critical-section
  lock `0x4b40`, which Tequila detours for its spin fix but which this mod
  only calls by address (the detour preserves its semantics). Tequila loads
  `mods\*.dll` (`mods\all-off.txt` / `LARP_NO_MODS=1` disable) on its main
  thread before its own hooks; the `tequila.exe` main module passes the
  module-list + `code_ready` lookup, so all four places install as on
  Hustler. Tequila Classic runs the console version (no 1.0.2.1 x64 image)
  and is not supported — the mod stays off there.
- **Default menu key F5 → Home** (ini_version 10 → 11): F5 is the WorldSmith
  trainer's camera toggle, a live Hustler hotkey (F5-F10) and Tequila Native's
  on-foot toggle, so the default could only work by suppressing the host's key.
  The default is now **Home**, which neither Hustler hosts nor Tequila Native
  bind. Old ini files still carrying the old default `menu_key = F5` are moved
  to Home once on load (set `menu_key = F5` again in-game or in the file to
  keep F5; the window-message shield still protects it). The menu's Menu key
  row and the ini header note this.
- **Tequila adaptation**: `is_tequila()` detects `tequila_native.dll`; the
  log names `Tequila Native PC renderer`. Tequila Native handles F5 as its
  on-foot toggle (and F6 cursor lock / F8 camera auto-center / F10 settings)
  inside the game window's message procedure, which an IAT-only key shield
  cannot see. The same `WH_GETMESSAGE` shield used for Hustler's hotkeys is
  now placed for Tequila too (retried every ~2 s until it succeeds), as a
  second line behind Home: a player who rebinds the menu key to F5 still
  opens/closes the menu without toggling Tequila's on-foot mode; menu keys
  remain hidden through the IAT pass as well (`tequila-input` uses
  `GetAsyncKeyState` through its own imports). The DLL's bytes carry none of
  Tequila's job-code guard constants, so Tequila's job-system hooks are not
  turned off.
- **Modmee coexistence note** (0.2.0-tequila): Modmee Character Editor is a
  VISE plugin that also writes the lead's face/body and defaults to F5; a
  light module check (`modmee`) logs one line once so a player does not run
  two Vicki providers at the same time. No behavioral change: this mod keeps
  its Vicki look; Home avoids Modmee's F5. Modmee's broad sliders, body/hair/
  makeup/tattoo editors and custom-clothing tools are deliberately not
  absorbed (Kerosene / the game own hair and bones, and this line is a
  dedicated Vicki swap, not a general editor).

- **Finding**: the report's guess that both mods edit hair and bones is not
  what this DLL does. Since 0.10.22 the mod never adds, removes or replaces
  hair, hair colour, hair layers or headwear, and since 0.9.16 it has no
  body-shape/height/bone controls; its five hook RVAs
  (`0x2778520`, `0xdc3fb0`, `0x26738d0`, `0x21f1fe4`, `0xc4ce10`) do not
  overlap Kerosene 0.15.0's bodyshape/pose hooks (`0x04DA4DB0`, `0x04DA5740`,
  `0x048ADB00`, `0x048AB3F0`, setter `0x04F95310`). The real overlap is the
  28 Vicki face/body MetaPed categories and the shared game equip queue
  (`DirectEquipItem` `0x019E4E60`, used by both mods, applied asynchronously):
  Kerosene's Restore Character / Repair Automatically / Wear Their Look /
  wardrobe rebuilds the look, this mod's person pass and self-heal immediately
  re-equip Vicki's 28 pieces, and Kerosene's per-frame head/neck bone work
  (9.2 ms/frame in that log) makes a face/body swap during a driving pose show
  up as hair/headwear misalignment. The report's other findings (wrong Series X
  `data\7952987A` profile, 1.5 GB texture cap, 7486 finer / 6775 coarser
  stream events, experimental `frame_generation_unlock`) are rendering-side,
  not a mod conflict. Its `mods\vicki-mod.ini` hint is for the VODKA line; this
  line reads `vicki-mod-tequila.ini`.
- **Adaptation** (`kerosene_compat = auto` / `on` / `off`, default `auto`):
  - Loaded-module detection (Toolhelp, case-insensitive `kerosene` or
    `vicehook`), cached for 2 s so late module loads are covered. `on` forces
    the rules, `off` restores the original timing.
  - Whole-look bursts (≥8 MetaPed categories changed externally in one tick)
    yield the person pass for 3 s, so Restore Character / failsafe finishes
    before Vicki's face/body are re-applied.
  - Own equip/remove writes are marked for 400 ms, separating our async batch
    from external changes. While Kerosene is active, any external MetaPed churn
    within 350 ms defers a due pass; settle grows from 250 ms to 1.2 s
    (1.5 s for self-heal, self-heal cooldown 5 s → 8 s), and pass retry budget
    widens from 25 s / 90 tries to 45 s / 150 tries.
  - The head and bones stay entirely with Kerosene / the game in every mode;
    Vicki's face still recovers once Kerosene stops writing.
- Checked on this machine (`cargo check` clean, 14 `vicki-logic` tests pass);
  Windows runtime log for 0.2.0 is still pending. Compatibility scope in the
  docs: Tequila v1.0.0 Native PC renderer (main target), LarpSandwich Native
  v0.1.3–v0.1.9-beta, Anachronic v1.0.1/v1.0.2.

## 0.1.3-native

Anachronic support folded into the Native line (no separate branch, DLL or
naming); version `0.1.3-native`, tag `native-v0.1.3`, zip
`VickyMod-Native-0.1.3-windows.zip`.

- **Anachronic v1.0.1 / v1.0.2**: source-checked against
  `Anachronic-1.0.2-source.zip`. Same Hustler engine, game build `b99f876b…`
  (1.0.2.1) and five hook sites, with no overlap against its upstream hooks;
  its converted program keeps the original game's code and RVAs, so the
  `code_ready` lookup and all hooks apply unchanged. `bin\mods` loads
  `*.dll` before any game code runs (also listed/toggleable on the launcher's
  **Mods** page; `LARP_MODS_DIR` / `LARP_NO_MODS=1` as in LarpSandwich Native).
- **Late input layer**: Anachronic maps `hustler_game.dll` only when the title
  starts, after this DLL's first IAT pass. `iat::install()` is idempotent and
  is now repeated for the first minute (every 2 s; logs `IAT refresh:` only
  when the set of redirected imports changes), so `GetAsyncKeyState` /
  `XInputGetState` / `GetRawInputData` are hidden from the late input layer
  too. Core 0.1.2-native new-game face fix and loading-screen pass fix are
  unchanged.
- Checked on this machine (`cargo check` clean, 11 host tests pass); runtime
  verification on Anachronic / LarpSandwich Native v0.1.9-beta is pending.

## 0.1.2-native

Fix for the Vicki face not loading in a new game (loading a save worked):
the new game stayed on the game's own face until a save was loaded.

- After a new game rebuilds the player ped, the game's cached local-player
  pointer can keep naming the old ped. That old ped's memory still read as a
  ped of Lucia's model carrying Vicki's 46 pieces, so the person self-test
  reported OK on it and the self-heal never queued a pass for the new ped.
  The person pass, self-test and self-heal now follow the ped the dress hook
  dressed right after a build of the lead's model (`hook_ped`, kept apart from
  the cached-pointer fallback) while it is readable. A later dress event on an
  abandoned ped of the same model does not take over a readable followed ped;
  only the first dress after a build of the lead's model (or a dress of the
  cached local player) does, so the guard cannot be hijacked by ghost peds.
  Diagnostics came from LarpSandwich Native v0.1.6-beta (the v0.1.5-beta
  compatibility notes of 0.1.1 still apply).
- The pass queued for the rebuilt ped used to time out the moment the game
  came back from the loading screen: the every-frame hook is not called
  while the game loads, so the wall-clock 4 s timeout had already expired,
  and the ped's MetaPed was not readable on the first frame back; the pass
  gave up for good. Time without frames (loading screens, long freezes) is
  now left out of the pass's timeout (start and due time shift forward by the
  pause), and the pass retries until the ped's MetaPed is readable. Once the
  pass gives up, the self-test / self-heal now watch the rebuilt ped and
  queue a pass for it.
- Loading a save was unaffected because the save's outfit already carries
  Vicki's whole look (kind 3), person pieces included.
- Upstream **v0.1.7-beta – v0.1.9-beta** checked against the v0.1.6-beta
  source diff: the mod loader (`crates/hustler-pc/src/mods.rs`), `larp.exe`
  image preparation (`crates/larp-loader/src/prepare.rs`) and upstream
  hook-site RVAs are unchanged/added without overlap with this mod's five
  sites (APPLY_OUTFIT, BUILD_PED, CREATE_PLAYER, EVERY_FRAME_SITE/TARGET);
  new upstream patches are DualSense, lamps, record-set guard and record-room
  allocator. No DLL change needed; compatibility is source-level, runtime
  test of 0.1.2 still pending.
- Version `0.1.2-native`, tag `native-v0.1.2`, zip
  `VickyMod-Native-0.1.2-windows.zip`. Checked on this machine (`cargo check`
  clean, 11 host tests pass); needs a Windows run for the new-game log.

## 0.1.1-native

Compatibility refresh for LarpSandwich Native **v0.1.5-beta**; the DLL logic
is unchanged from 0.1.0 (only the version string differs).

- Checked upstream v0.1.5-beta (commit `b6d1064f`, after v0.1.4/v0.1.3): the
  mod loader (`mods.rs`, `start.rs`), `larp.exe` construction
  (`system/program.rs`, `system/imports.rs`), Hustler input layer
  (`hustler-input`) and window hotkeys (`system/window.rs`) are unchanged, so
  the game lookup, module-wide import redirection and `WH_GETMESSAGE` hook
  still apply. v0.1.5's new Hustler patches (`FOV_ASPECT_CALL 0x416323B` in
  `wide.rs`, `SetPriorityClass` for `LARP_GAME_PRIORITY` in `threads.rs`) do
  not touch this mod's five hook sites (create player, apply outfit, build
  ped, every-frame site/target).
- Mod folders: `larp.exe` always loads `bin\mods`; the launcher additionally
  passes `LARP_MODS_DIR` for `LarpSandwich\mods` (its **Open Mods Folder**
  target). The installer keeps copying to `bin\mods`, which works with or
  without the launcher. Docs updated.
- VISE note: current launchers expect VISE as `xinput1_4.dll` +
  `vise_core.dll` beside `larp.exe` in `bin\`; the old
  `mods\vise_loader.dll` / `bin\vise\vise_core.dll` layout is flagged WRONG
  FOLDER. Coexistence is unchanged: import redirection walks every loaded
  module (skipping this DLL), which covers imports resolved through the
  `xinput1_4.dll` proxy.
- Version `0.1.1-native`, tag `native-v0.1.1`, zip
  `VickyMod-Native-0.1.1-windows.zip`. Built and checked on this machine
  (`cargo check` clean, 11 host tests pass).

## 0.1.0-native

First release of the Native line, based on the VODKA/lmb 0.10.32 code:

- LarpSandwich Native loads `bin\mods\*.dll` before any game code runs and
  builds `larp.exe` from the game's original bytes with two sections appended
  at the end (original sections, bytes and RVAs unchanged; module named
  `larp.exe`). `find_game()`'s module-list path accepts the image by
  `wears::code_ready` alone, so the game is found; the fast path by file name
  and PE `size_of_image` misses as expected.
- Hustler's input layer (`hustler_game.dll`) reads the keyboard and Xbox pads
  through its own imports, not the game's. `iat::install()` now walks every
  loaded module (Toolhelp) and redirects `user32!GetAsyncKeyState`,
  `xinput1_4!XInputGetState` and `user32!GetRawInputData` to ours in each
  (skipping this DLL's own imports, so the menu still reads real keys; user32
  API-set names `ext-ms-win-ntuser-*` are accepted). The log line keeps its
  text and appends `(in N modules)` when more than one module was patched.
- The 300 ms post-toggle key suppression is now for the current `menu_key`
  (was only F5).
- Under Hustler (`hustler_game.dll` present), the UI thread installs a
  `WH_GETMESSAGE` hook on the thread that loaded the DLL (the host's first
  thread). While the menu is open, and for the menu key itself, key messages
  (`WM_KEYDOWN`/`WM_KEYUP`/`WM_CHAR`) for the game window are blanked to
  `WM_NULL`, so the host's window-message hotkeys (F5 force on-foot, F6 cursor
  lock, F8 auto-center, brackets) do not fire. The log reports whether the
  hook was placed; if it failed, menu keys are still hidden from Hustler's
  input via the patched imports.
- The menu window class and the picker's `WH_MOUSE_LL` hook use this DLL's own
  module handle (`GetModuleHandleExW` from an address) instead of the host
  exe's.
- **Separate naming from the VODKA / lmb line**: branch `native`, version
  `0.1.0-native`, tag `native-v0.1.0`, zip `VickyMod-Native-0.1.0-windows.zip`,
  DLL `vicki-mod-native.dll`, settings `vicki-mod-native.ini`, log
  `vicki-mod-native.log`, window title `Vicki Mod Native`. The VODKA / lmb
  branches (`0.10.0`, `main`) stay at `0.10.32` untouched.
- Install: copy `for-LarpSandwichNative/vicki-mod-native.dll` into `bin\mods`
  beside `larp.exe` (no renaming; `LARP_NO_MODS=1` disables mods).
- Built and checked on this machine (`cargo check` clean, 11 host tests pass);
  awaiting a run on Windows with the LarpSandwich launcher for the log.
