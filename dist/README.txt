Vicki Mod Native 0.1.0-native (LarpSandwich Native / Hustler build)
====================================================================

Play the whole game as Vicki in place of Lucia: her own face, freckles, tattoos,
hair and outfits, with Lucia's moves, voice, phone, missions and cutscenes
unchanged. Jason stays himself. Core features are those of the VODKA/lmb
0.10.32 build: person pass, three-state wardrobe (Off / Auto / On, default
Auto), pre-loaded looks, bounded model/ped wait, 4 all-or-nothing hooks, hot
config, stale local-player fallback.

This is a separate build line from VODKA / larp-more-better. Its names:
  DLL       for-LarpSandwichNative\vicki-mod-native.dll
  settings  vicki-mod-native.ini   (beside the DLL)
  log       vicki-mod-native.log   (beside the DLL)
  zip       VickyMod-Native-0.1.0-windows.zip

Install (LarpSandwich Native v0.1.3-beta+, Hustler engine, game build 1.0.2.1):
  1. Copy for-LarpSandwichNative\vicki-mod-native.dll into bin\mods beside
     larp.exe, keeping the name vicki-mod-native.dll. The launcher's MODS tab
     installs to the same place. No renaming; do not set LARP_NO_MODS=1.
  2. Quick install: drag your LarpSandwich folder (or its bin folder with
     larp.exe) onto "Install for LarpSandwich Native.cmd" in this package.
  3. LarpSandwich loads every mods\*.dll before any game code runs. Its larp.exe
     keeps the game's original code and addresses, so the mod's hooks and its
     module-list game lookup work there.
  4. The host reads keyboard and pads through its own input layer; while the
     menu is open, menu keys are hidden from that layer and from the game, and
     a window-message hook keeps the game window's key messages from the
     host's F5-F10 hotkeys while the menu is open or its menu key is pressed.
  5. Start the game as usual. F5 opens the menu (rebindable in the ini or the
     Menu key row); F6 writes a read-only state snapshot to the log.

Other mods:
  - VISE runs alongside; this mod keeps its own four hooks and does not require
    or use VISE.
  - kerosene-protagonist-extra overlaps this mod's face/body work: pick one
    Vicky provider.
  - Modmee character editor (VISE plugin) also uses F5: rebind one of them.
  - Kerosene can stay installed (do not pick Vicki in its Model Changer).

Changes in 0.1.0-native (first Native release, based on VODKA/lmb 0.10.32):
  - Game lookup works on larp.exe (original game bytes + two appended sections;
    module list + code_ready).
  - Menu-key hiding patches the imports of every loaded module (Hustler's own
    input layer included; this DLL excepted; log says "(in N modules)").
  - 300 ms key suppression follows the chosen menu key (was F5 only).
  - WH_GETMESSAGE hook on the host's first thread blanks key messages for the
    game window while the menu is open or for the menu key, so Hustler's
    F5/F6/F8/F9/F10 hotkeys do not fire.
  - Window class and WH_MOUSE_LL use this DLL's own module handle.
