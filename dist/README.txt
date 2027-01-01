Vicki Mod Tequila 0.2.1-tequila (Tequila Native PC renderer / LarpSandwich Native / Anachronic)
==============================================================================================

Play the whole game as Vicki in place of Lucia: her own face, freckles, tattoos,
hair and outfits, with Lucia's moves, voice, phone, missions and cutscenes
unchanged. Jason stays himself. Core features are those of the VODKA/lmb
0.10.32 build: person pass, three-state wardrobe (Off / Auto / On, default
Auto), pre-loaded looks, bounded model/ped wait, 4 all-or-nothing hooks, hot
config, stale local-player fallback.

This is a separate build line from VODKA / larp-more-better. Its names:
  DLL       for-Tequila\vicki-mod-tequila.dll
  settings  vicki-mod-tequila.ini   (beside the DLL)
  log       vicki-mod-tequila.log   (beside the DLL)
  zip       VickyMod-Tequila-0.2.1-windows.zip

Install (Tequila v1.0.0 in its Native PC renderer mode is the main target;
game build 1.0.2.1; LarpSandwich Native v0.1.3-beta - v0.1.9-beta and
Anachronic v1.0.1 / v1.0.2 are also supported):

Tequila v1.0.0 (Native PC renderer, main target):
  - Copy for-Tequila\vicki-mod-tequila.dll into the mods folder beside
    tequila.exe in the Tequila root folder (or drag the Tequila root folder /
    tequila.exe onto "Install for Tequila.cmd" in this package). The launcher's
    Mod Manager also lists and toggles it; mods\all-off.txt and LARP_NO_MODS=1
    turn mods off. Tequila reads native\mods too, but the root mods folder is
    the one the launcher manages and the one that always works.
  - In the Tequila launcher choose Experimental: Native PC renderer (Native).
    Classic runs the console version of the game and is NOT supported: this
    mod finds no 1.0.2.1 x64 game image there and stays off.
  - Tequila Native rebuilds the game program from your 1.0.2.1 copy with the
    original bytes untouched (two sections appended, HUSTLER2), so all game
    addresses are the same. Tequila's own hooks do not overlap this mod's
    hook sites. Home is the menu key (unbound in Tequila Native), so opening
    the menu does not trigger Tequila's F5 on-foot toggle. If you rebind the
    menu key to F5, the window-message shield still stops the toggle on that
    key and while the menu is open. vicki-mod-tequila.ini / .log are written
    beside the DLL in mods\.
  - Upgrading from the Native line: delete the old vicki-mod-native.dll from
    mods\; an existing vicki-mod-native.ini is copied to vicki-mod-tequila.ini
    once on first load, so your settings are kept.

LarpSandwich Native v0.1.3-beta - v0.1.9-beta / Anachronic v1.0.1 / v1.0.2
(Hustler):
  1. Copy for-Tequila\vicki-mod-tequila.dll into bin\mods beside
     larp.exe (Anachronic: beside bin\larp.exe), keeping the name
     vicki-mod-tequila.dll. No renaming; do not set LARP_NO_MODS=1.
  2. Quick install: drag your LarpSandwich or Anachronic folder (or its bin
     folder with larp.exe) onto "Install for Tequila.cmd" in this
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
     host's hotkeys (Hustler F5-F10; Tequila Native's F5 on-foot toggle, F6
     cursor lock, F8 auto-center, F10 settings) while the menu is open or its
     menu key is pressed.
  5. Start the game as usual. Home opens the menu (rebindable in the ini or the
     Menu key row); F6 while the menu is open writes a read-only state snapshot
     to the log.

Other mods:
  - VISE runs alongside; this mod keeps its own four hooks and does not require
    or use VISE. Current launchers want VISE as xinput1_4.dll + vise_core.dll
    beside larp.exe in bin\ (older mods\vise_loader.dll is flagged WRONG
    FOLDER). Input hiding covers modules that come through that proxy too.
  - kerosene-protagonist-extra overlaps this mod's face/body work: pick one
    Vicky provider.
  - Modmee character editor (VISE plugin) also uses F5 and edits the leads'
    face/body: the default Home menu key avoids the F5 clash, and 0.2.0-tequila
    detects modmee.asi and logs a one-line note. Use one Vicki provider at a
    time (do not keep a Modmee whole look and this mod active together).
  - Kerosene can stay installed (do not pick Vicki in its Model Changer).
    0.2.0-tequila detects Kerosene / ViceHook and paces Vicki's person pass
    around its look rebuilds; see kerosene_compat in vicki-mod-tequila.ini
    (auto / on / off, default auto). Change vicki-mod-tequila.ini, not
    vicki-mod.ini (that file belongs to the separate VODKA line).

Changes in 0.2.1-tequila vs 0.2.0-tequila:
  - Mosaic skin fix after a Kerosene whole-look rebuild (the 0.2.0 log's
    17:58:38-18:01:15 episode, outfits filed under 0x7901081f). A rebuild of
    >=8 categories landing on a ped that already wore Vicki's face could leave
    her 28 face/body items with another wardrobe's 12-byte MetaPed key or with
    their textures no longer resident; the person pass compares only
    (category, item), so it thought everything was in place while the skin
    showed as a mosaic until a save reload. Once the ped is quiet the mod puts
    Vicki's known-good keys back (requesting the asset first when not resident),
    bounded to 12 s and spaced by 400 ms. keep_fitness no longer adopts a live
    key for the same item, so the good key survives the rebuild. Log lines:
    "Kerosene rebuilt the look under Vicki's face; ... putting Vicki's own keys
    back" and "Vicki's face/body keys are back in place".

Changes in 0.2.0-tequila vs 0.1.3-native:
  - Renamed to the Tequila line (Tequila is now the main target): zip
    VickyMod-Tequila-0.2.0-windows.zip, folder for-Tequila\, DLL
    vicki-mod-tequila.dll, settings vicki-mod-tequila.ini, log
    vicki-mod-tequila.log, installer "Install for Tequila.cmd", window title
    "Vicki Mod Tequila". LarpSandwich Native / Anachronic stay supported with
    the same DLL. Delete the old vicki-mod-native.dll; an old
    vicki-mod-native.ini beside the DLL is copied to vicki-mod-tequila.ini
    once on first load (settings kept).
  - Kerosene anti-conflict adaptation. The head (hair, colour, layers,
    headwear) and bones were already left to Kerosene / the game; the shared
    surface is Vicki's 28 face/body MetaPed categories and the game's
    asynchronous DirectEquipItem queue, which both mods use. With Kerosene
    detected, a whole-look rebuild (>=8 categories) yields the person pass for
    3 s, external MetaPed churn defers a due pass by at least 350 ms, settle
    grows to 1.2 s (self-heal 1.5 s / 8 s cooldown), and the retry budget
    widens to 45 s / 150 tries. Vicki's face still recovers when the ped is
    quiet. kerosene_compat = off restores the previous timing.
  - Tequila v1.0.0 (Native PC renderer) support: detects tequila_native.dll,
    logs "Tequila Native PC renderer", and leaves Tequila's own hooks untouched
    (no RVA overlap; Tequila's job hooks stay on). Tequila's F5 on-foot
    toggle / F6 cursor lock / F8 auto-center are read from the game window's
    key messages; the window-message shield still blocks them while the menu
    is open or the menu key is pressed. See the Tequila section above for
    install; Classic mode is not supported.
  - Default menu key is now Home instead of F5, which is a live hotkey on
    Hustler hosts (F5-F10) and Tequila Native (F5 on-foot toggle) and the
    WorldSmith trainer's camera toggle. Home is unbound in both hosts. Existing
    ini files (including an old Native 0.1.x vicki-mod-native.ini copied over)
    with menu_key = F5 are moved to Home once (ini_version 11); rebind in the
    menu or the ini if you prefer F5.
  - Fitness / body shape fix: working out now changes Vicki's body. The game
    keeps fitness in the live MetaPed body-shape slot 1e047664 and switches
    the body layers (bodyuppers/bodylowers) to the fit variant; the person
    pass used to force Vicki's snapshot body layers back and an outfit
    re-application overwrote a fit shape with the look's stock default. The
    mod now adopts a non-stock Vicki body variant from the live ped, adopts a
    new non-default shape from the game, and puts a held fit shape back when
    an outfit resets it to a stock default (1e047664 is never in the 28-piece
    person table, never forced, never removed). See the log lines "body
    shape 1e047664:...", "the game changed the body shape (fitness)",
    "the outfit reset the body shape".
  - Runtime verification on Windows is pending.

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
