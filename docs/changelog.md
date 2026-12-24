# Vicki Mod Native — release history

Release notes for the **Native build line** (LarpSandwich Native / Hustler).
The VODKA / larp-more-better line is separate: branch `0.10.0`, latest
`0.10.32`, with its own full history (0.9.x – 0.10.32) in that branch's
`docs/changelog.md`.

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
