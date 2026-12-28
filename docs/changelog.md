# Vicki Mod Native — release history

Release notes for the **Native build line** (LarpSandwich Native / Anachronic,
Hustler engine). The VODKA / larp-more-better line is separate: branch
`0.10.0`, latest `0.10.32`, with its own full history (0.9.x – 0.10.32) in
that branch's `docs/changelog.md`.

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
