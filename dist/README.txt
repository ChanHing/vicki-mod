Vicki Mod 0.10.3 (alpha 5.1 + optimizations)
=========================================

Play the whole game as Vicki in place of Lucia: her own face, freckles, tattoos,
hair and outfits, with Lucia's moves, voice, phone, missions and cutscenes
unchanged. Jason stays himself.

Based on the upstream Alpha 5.1, with optimizations on top:

  Kerosene wardrobe compatibility + transparency fix (NEW in 0.10.0, direction A+D)
      0.9.9 switched all outfit hooks off to avoid fighting Kerosene, which left
      a save with a damaged look showing an invisible character (clothes and
      weapon only). 0.10.0 goes back to the 0.9.8 outfit hooks and makes
      Kerosene's clothing changes apply to Vicki:
        - The 0.9.8 dress / build / repeat filter / session / every frame hooks
          are back (with the 0.9.6 skin hooks); a damaged/bodiless look is
          replaced or healed by Vicki's full look, fixing the transparency.
        - With Wardrobe = Auto (default), an outfit with Lucia's own body from
          Kerosene's Wardrobe / Clothing, the game's wardrobe, shops or story
          costumes is no longer replaced as a whole: its garment pieces are
          merged onto Vicki's base skin (Vicki's face, body, freckles, skin
          layers and hair stay).
        - Body shape, height and muscle stay with Kerosene's Body Shape. Do NOT
          pick Vicki in Kerosene's Wear Their Look or Model Changer while using
          this mod (both would fight over Lucia's look).

  Pre-load (performance)
      Alpha 5.1 loaded a look's files from disk on every outfit switch (in the
      game's main thread — slow). This build pre-loads every look of a character
      once, when she is taken, so switching outfits is a pointer swap, not a
      disk read: instant, no stutter.

  F5 fix (stability)
      F5 is hidden from the game for 300 ms after the menu's thread detects it. The
      first-person switch on F5 is a conflict with the WorldSmith trainer (it binds
      F5 to a camera toggle); this build keeps the key from leaking through before
      the menu opens.

  Log (A3)
      One kept-open log file with batched writes, a header carrying the machine's
      facts (host, pid, logical CPUs, RAM), and a roll-over at 2 MiB
      (vicki-mod.log.1) — a long session never leaves an unbounded log, and every
      report carries its context.

  Story outfits (from Alpha 5.1)
      Story animations (sitting, hand actions) are calibrated for the story
      outfit's shoe height. With the player's own look (looks 11-14, high
      heels) forced on, a seated pose floats above the seat and hands reach
      above objects. 0.9.2 merely let the game's outfit dress her, which also
      reverted her face and body to the original Lucia. 0.9.3 uses Alpha 5.1's
      piece lists (wear-pieces.txt / dress-pieces.txt): in a cutscene she keeps
      Vicki's face, body and hair, and only the scene's garments — shoes
      included — are merged in. The animation lines up and she is still Vicki.
      On by default (story_garments = on in vicki-mod.ini).

  Body shape, height and muscle: removed (NEW in 0.9.16)
      0.9.14 had added Height / Muscle / Body shape / Thigh sliders here, but
      they did exactly what Kerosene's own Body Shape already does (same fat
      and muscle controls, same entity-matrix size slots). With Kerosene
      installed the two mods kept overwriting each other, so all of those
      sliders were removed: use Kerosene's Body Shape panel instead. Vicki's
      face, body, hair and outfits from this mod are unchanged. Old ini keys
      (slim / thigh / muscle / height) are ignored and removed from the file.

  Skin: two tattoo-removal routes (NEW in 0.9.6, experimental)
      Vicki's tattoos live in the game's decals system (game+0x37437d0),
      not in the skin composer. F5 > Skin cycles off / diagnose / mandy /
      filter:
        diagnose  (default) logs "skin: layers" and "skin: decals tags"
                  lines to vicki-mod.log. Run once so we can see Vicki's
                  real layer and decal keys.
        mandy     (route A) injects Mandy's nine tattoo-free skin layers.
        filter    (route B) drops the keys in tattoo_keys from the ini
                  (both skin layers and decal tags), keeping Vicki's own
                  skin tone and non-tattoo decorations.
      Both routes keep Vicki's face, body, hair and story outfits — this
      only touches the skin/decoration overlays. Use skin_model (from the
      diagnose log) to keep a route off other characters. See
      docs/skin-routes.md. Off = as before.
      NOTE: as of 0.9.10, none of the tattoo-removal routes (mandy/filter)
      work yet — the diagnose data is still being collected. The hooks are
      in place but the tattoo keys have not been identified.
      0.9.10 adds two clues to the diagnose log:
        skin: apply_decor call N: ped=0x.. local=0x.. same=yes/no  (first 8)
        skin: decals [unwatched/Vicki/other] after model=0x.. tags[..]
      If the decoration hook never ran (no apply_decor call lines), decals are
      tagged [unwatched] and filter stops caring whose they are: fill
      tattoo_keys in the ini, switch to filter, and the effect is visible.

  Running with Kerosene, and the settings file (NEW in 0.9.9)
      The outfit hooks this build used to place are switched OFF. Kerosene's
      MetaPed path and ours hook the same dress routine and would fight over
      the look (double dressing, flicker, a cleared outfit override), so this
      build now only places the skin hooks. Body shape, muscle and height are
      left to Kerosene's own Body Shape panel (our duplicate sliders were
      removed in 0.9.16).
      vicki-mod.ini records "ini_version = 3"; an older file is rewritten once
      without the removed body-shape keys.

  Changing vicki-mod.ini while the game runs (NEW in 0.9.11)
      The file is read again every half second, so a saved change takes effect
      within about a second — no restart, no re-install. When the values really
      changed the log writes one "settings: ..." line; that is how you know it
      was picked up. Skin, the wardrobe / story-garment
      switches and mod on/off are live. The exceptions are "lucia = <id>" and
      "lucia_body = theirs": those build a new ped, so they show after a scene
      change or a reload.
      Two hardenings came with this: a file caught half-written (editors that
      empty the file before writing it) is skipped for that tick instead of
      being taken as an old ini and resetting the sliders over your text, and a
      file saved with a BOM no longer loses its first line (mod = ...).
      Change it in one place at a time: the F5 menu rewrites this whole file on
      any change, so an unsaved edit sitting in Notepad is overwritten the
      moment the menu touches anything.

  Menu key: F5, or a key of your own (NEW in 0.9.12, from protagonist-swap 2.2)
      A new "Menu key" row at the bottom of the menu. Press Enter (or A), then
      the key you want; Escape (or B) keeps the old one. The file takes it too:
      menu_key = F8, or a letter, a digit, Numpad0-9, Insert, Delete, Home, End,
      PageUp, PageDown, Tab, or a virtual-key code like 0x77. F5 stays the
      default.
      Why: F5 is also the WorldSmith trainer's camera toggle. The 0.9.x builds
      only hid F5 from the game for 300 ms when the menu read it — a workaround.
      A key of your own removes the conflict (the 300 ms hide now applies only
      while F5 is the menu key). If the key you pick is one the character list
      also uses to type, it types there while the list is open and does not
      close the menu.

  Wardrobe: three states, AUTO by default (NEW in 0.9.4)
      The F5 wardrobe now shows three clear states instead of two:
        Off    Vicki stays in the look picked in F5; game outfits are replaced.
        Auto   The game's wardrobe, barber and shops dress her, AND the story's
               own costumes (such as the chapter-1 yacht dress) are merged onto
               Vicki's face, hair and body. This is the default (wardrobe = auto).
        On     Every game outfit goes on as-is; in cutscenes this brings back
               the original Lucia (the 0.9.2 behaviour). Not recommended.
      Old ini files that say "on" are still read as Auto for Lucia, so updating
      cannot silently break story dresses.

INSTALL
-------

CNF (larp):
  1. Copy for-CNF\winmm.dll into CNF's bin folder, next to larp.exe.
  2. Start CNF as usual (series-x.cmd or series-s.cmd).

Darner (official darner.exe):
  1. Open %LOCALAPPDATA%\darner (or your own DARNER_HOME).
  2. Make a folder "mods" in it if there is none.
  3. Copy for-Darner\vicki-mod.dll into the mods folder.
  4. Start Darner as usual.

Both files are the same mod; for CNF it has to be named winmm.dll.

VODKA (vodka.exe + launcher):
  1. Open the VODKA launcher, go to Mods and click "Open folder" — that is the
     mods folder beside vodka.exe (create it if necessary).
  2. Copy for-Darner\vicki-mod.dll into it; keep the name vicki-mod.dll
     (VODKA loads DLLs from mods directly — no renaming to winmm.dll needed).
  3. Back in the launcher, refresh the Mods list and make sure vicki-mod.dll
     is enabled. Close the game before switching mods on or off; the launcher
     applies the change on the next launch.
  4. Start the game as usual. vicki-mod.ini and vicki-mod.log are written in
     the mods folder (beside the DLL).
  Quick install: drag your VODKA folder (the one with vodka.exe) onto
  Install for VODKA.cmd in this package; or follow the steps above by hand.
  Coexists with Kerosene: both can be installed together.  Tattoo auto-discovery (NEW in 0.10.1): set Skin to "auto" in F5 (or skin=auto in the ini).
      The mod finds every decal key on Vicki by itself (tattoos, makeup and scars alike — the
      keys carry no kind), writes them to tattoo_keys in the ini, and drops them — no
      hand-collected hashes needed. The decoration hook must identify her for this
      (skin=diagnose first if it never has).
  Auto log summary (NEW in 0.10.1): extract-log.bat/ps1 now ends with an == auto summary ==
      section that says whether the hooks were placed, the transparency check, whether the
      wardrobe merge triggered, and a PASS/FAIL/WARN verdict, so a report can be judged before
      it is sent.
 Since 0.10.0 the
  outfit hooks are back and Kerosene's clothing changes are merged onto Vicki
  (see the 0.10.0 section above); the MetaPed log is read-only.

Updating from alpha 4.x: replace the old file. Your old vicky-swap.ini is not
read any more; the settings file is vicki-mod.ini.

HOW TO USE
----------

1. Start the game and load your save. Vicki is there at once.
2. Save the game, then load that save once. The game's wardrobe only fully
   works on her after one load.
3. Dress her, one of three ways:
   - Wardrobe Auto (F5, the default): use the in-game wardrobe and shops as usual.
   - Kerosene: with Wardrobe on Auto (default), use Kerosene's Wardrobe to pick
     clothes or hairstyles for Lucia as usual; they are merged onto Vicki. Do not
     enable Kerosene's Wear Their Look for Vicki.
   - Outfit (F5): one of Vicki's own outfits. Wardrobe then switches itself off.
4. To keep an outfit, save it at the in-game wardrobe, then save the game.

THE MENU (F5 BY DEFAULT)
------------------------

F5 opens it (Xbox controller: RB + D-pad Right). Up/Down choose a row,
Left/Right change it, F5 closes it. To use a key of your own, the "Menu key"
row at the bottom.

  Outfit      Vicki's own outfits (switching is instant with this build).
  Wardrobe    Off / Auto / On (arrow keys cycle). Auto (default): the wardrobe,
              shops and Kerosene dress her and outfits are merged onto her;
              Off: she stays in the outfit above; On: raw pass-through (Lucia
              returns in cutscenes).
  Skin        off / diagnose / mandy / filter (arrow keys cycle). diagnose
              (default) logs her skin layers and decals; mandy and filter are two
              ways to remove tattoos while she stays Vicki. NOTE: as of 0.9.9
              none of the tattoo-removal routes work yet — the diagnose data is
              still being collected. See docs/skin-routes.md.
  Swap places On: the real Vicki is shown as Lucia in story scenes.
  Mod         On, or Off (Lucia as the game has her).
  Menu key    F5, or the key that opens this menu. Enter, then press the key
              you want (Escape keeps F5); also menu_key in vicki-mod.ini.

Your choices are kept in vicki-mod.ini next to the mod file.

REMOVING THE MOD
----------------

A save made as Vicki keeps her look as the player's outfit. Before removing
the mod: open F5, set Mod to Off, save the game, load that save once, save
again, quit. Then delete the mod file.

REPORTING A PROBLEM
-------------------

Send vicki-mod.log (next to the mod file). It opens with the machine's facts
and says whether the mod found the game, placed its hooks, pre-loaded the
looks, and every time it dressed her.

LICENCE
-------

GPL-3.0-or-later (see LICENSE, as the upstream mod requires). Based on
Sweet-Victory/vicki-mod (https://github.com/Sweet-Victory/vicki-mod), Alpha 5.1,
which contains code ported from Darner (the hook mechanism, callhook, by
TrustNo1 and Darner's contributors). The complete source of this build is in
the vicki-mod-opt project.
