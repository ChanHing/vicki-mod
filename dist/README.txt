Vicki Mod 0.9.0 (alpha 5.0 + optimizations)
=========================================

Play the whole game as Vicki in place of Lucia: her own face, freckles, tattoos,
hair and outfits, with Lucia's moves, voice, phone, missions and cutscenes
unchanged. Jason stays himself.

Based on the upstream Alpha 5.0, with three optimizations on top:

  Pre-load (performance)
      Alpha 5.0 loaded a look's files from disk on every outfit switch (in the
      game's main thread — slow). This build pre-loads every look of a character
      once, when she is taken, so switching outfits is a pointer swap, not a
      disk read: instant, no stutter.

  F5 fix (stability)
      Alpha 5.0 had a race: the game could see the F5 press that opens the menu
      before the menu's thread noticed it, and switch to first person (the game
      binds F5 to a camera toggle). This build hides F5 from the game for 300 ms
      after the menu's thread detects it.

  Log (A3)
      One kept-open log file with batched writes, a header carrying the machine's
      facts (host, pid, logical CPUs, RAM), and a roll-over at 2 MiB
      (vicki-mod.log.1) — a long session never leaves an unbounded log, and every
      report carries its context.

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

Updating from alpha 4.x: replace the old file. Your old vicky-swap.ini is not
read any more; the settings file is vicki-mod.ini.

HOW TO USE
----------

1. Start the game and load your save. Vicki is there at once.
2. Save the game, then load that save once. The game's wardrobe only fully
   works on her after one load.
3. Dress her, one of two ways:
   - Wardrobe On (F5): use the in-game wardrobe and shops as usual.
   - Outfit (F5): one of Vicki's own outfits. Wardrobe then switches itself off.
4. To keep an outfit, save it at the in-game wardrobe, then save the game.

THE F5 MENU
-----------

F5 opens it (Xbox controller: RB + D-pad Right). Up/Down choose a row,
Left/Right change it, F5 closes it.

  Outfit      Vicki's own outfits (switching is instant with this build).
  Wardrobe    On: the game's wardrobe and shops dress her; Off: she stays in
              the outfit above.
  Swap places On: the real Vicki is shown as Lucia in story scenes.
  Mod         On, or Off (Lucia as the game has her).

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
Sweet-Victory/vicki-mod (https://github.com/Sweet-Victory/vicki-mod), Alpha 5.0,
which contains code ported from Darner (the hook mechanism, callhook, by
TrustNo1 and Darner's contributors). The complete source of this build is in
the vicki-mod-opt project.
