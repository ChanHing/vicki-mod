Vicki Mod Native 0.1.3-native (LarpSandwich Native / Anachronic, Hustler)
========================================================================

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
  zip       VickyMod-Native-0.1.3-windows.zip

Install (LarpSandwich Native v0.1.3-beta - v0.1.9-beta, or Anachronic v1.0.1 /
v1.0.2; Hustler engine, game build 1.0.2.1):
  1. Copy for-LarpSandwichNative\vicki-mod-native.dll into bin\mods beside
     larp.exe (Anachronic: beside bin\larp.exe), keeping the name
     vicki-mod-native.dll. No renaming; do not set LARP_NO_MODS=1.
  2. Quick install: drag your LarpSandwich or Anachronic folder (or its bin
     folder with larp.exe) onto "Install for LarpSandwich Native.cmd" in this
     package. It copies to bin\mods, which larp.exe always loads (also without
     the launcher). LarpSandwich's Open Mods Folder opens LarpSandwich\mods
     and Anachronic's launcher Mods page lists bin\mods; both are loaded when
     started from the launcher (LARP_MODS_DIR). Files in either folder are
     listed on the launcher's MODS / Mods tab.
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
    or use VISE. Current launchers want VISE as xinput1_4.dll + vise_core.dll
    beside larp.exe in bin\ (older mods\vise_loader.dll is flagged WRONG
    FOLDER). Input hiding covers modules that come through that proxy too.
  - kerosene-protagonist-extra overlaps this mod's face/body work: pick one
    Vicky provider.
  - Modmee character editor (VISE plugin) also uses F5: rebind one of them.
  - Kerosene can stay installed (do not pick Vicki in its Model Changer).

Changes in 0.1.3-native vs 0.1.2-native:
  - Anachronic v1.0.1 / v1.0.2 support merged into this line: same Hustler
    engine, game build and five hook sites, no separate DLL or naming.
  - Anachronic maps hustler_game.dll only when the title starts, after the
    mod's first IAT pass. iat::install() is idempotent and is now repeated for
    the first minute (only logging when the redirected set changes), so menu
    keys are hidden from the late input layer too.
  - Core 0.1.2-native fixes unchanged; runtime verification pending.

Changes in 0.1.2-native vs 0.1.1-native:
  - New game: Vicki's face no longer stays off the player until a save is
    loaded. After the game rebuilds the player ped, the person pass, self-test
    and self-heal now follow the ped the dress hook last dressed (the new
    player ped), not the game's cached local-player pointer (which can keep
    naming the old ped, whose memory still reads as Vicki already). A later
    dress event on an abandoned ped of the same model does not take over the
    followed ped; only the dress right after a build of the lead's model does.
    The pass also no longer times out across a loading screen or freeze and
    gives up before the rebuilt ped's MetaPed is readable.
  - Loading a save works as before (its outfit already carries Vicki's look).
  - Upstream v0.1.7-v0.1.9-beta checked against the source diff: mod loader
    and larp.exe image preparation unchanged; new upstream hooks (DualSense,
    lamps, record-set guard, record room) do not overlap this mod's five
    hook sites. No DLL change needed.

Changes in 0.1.1-native vs 0.1.0-native:
  - Checked against LarpSandwich Native v0.1.5-beta: mod loader, larp.exe
    layout, imports, Hustler input and window hotkeys are unchanged; new
    Hustler patches (FOV aspect at 0x416323B, game priority) do not touch this
    mod's hook sites. DLL logic unchanged (version string only).
  - Notes updated for the two mod folders (bin\mods always; LarpSandwich\mods
    when started from the launcher) and VISE's new bin\xinput1_4.dll layout.

0.1.0-native (first Native release, based on VODKA/lmb 0.10.32):
  - Game lookup works on larp.exe (original game bytes + two appended sections;
    module list + code_ready).
  - Menu-key hiding patches the imports of every loaded module (Hustler's own
    input layer included; this DLL excepted; log says "(in N modules)").
  - 300 ms key suppression follows the chosen menu key (was F5 only).
  - WH_GETMESSAGE hook on the host's first thread blanks key messages for the
    game window while the menu is open or for the menu key, so Hustler's
    F5/F6/F8/F9/F10 hotkeys do not fire.
  - Window class and WH_MOUSE_LL use this DLL's own module handle.
