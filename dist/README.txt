Vicki Mod 0.10.32 (alpha 5.1 + optimizations)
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
          are back; a damaged/bodiless look is
          replaced or healed by Vicki's full look, fixing the transparency.
        - With Wardrobe = Auto (default), an outfit with Lucia's own body from
          Kerosene's Wardrobe / Clothing, the game's wardrobe, shops or story
          costumes is no longer replaced as a whole: its garment pieces are
          merged onto Vicki's base skin (Vicki's face, body, freckles, skin
          layers and hair stay).
        - Body shape, height and muscle stay with Kerosene's Body Shape. Do NOT
          pick Vicki in Kerosene's Model Changer while using this mod (a model
          change replaces the body Vicki's look is built on). Kerosene 0.13.1+'s
          Wear Their Look keeps a look's face and body, and this mod's person
          pass puts Vicki's own face, hair and body back on the ped, so it is
          safe to use.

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

  Skin: removed in 0.10.4
      The whole skin module is gone: the compose_skin / collect_decals /
      apply_decor hooks, the mandy / filter / auto tattoo routes, the F5 Skin
      row, and the per-frame MetaPed diagnostic. Why: Vicki's tattoos live in
      the game's native layers (her model composes with two native layers and
      no overlay layers; other characters compose 9-19), so neither Mandy's
      layer injection nor decal filtering could ever remove them, and the
      per-frame component traversal only produced log lines. The investigation
      is recorded in docs/skin-routes.md. Old ini keys (skin / tattoo_keys /
      skin_model) are ignored and removed from the file.

  Running with Kerosene
      Since 0.10.0 the outfit hooks are back on and Kerosene's composed
      outfits are merged onto Vicki's base skin (Vicki's face, body,
      freckles, hair and skin layers stay) instead of the two mods fighting
      over the dress routine. Body shape, muscle and height are left to
      Kerosene's own Body Shape panel (our duplicate sliders were removed in
      0.9.16).
      vicki-mod.ini records "ini_version = 4"; an older file is rewritten once
      without the removed keys (the body-shape keys in 0.9.16, the skin keys
      in 0.10.4).

  Changing vicki-mod.ini while the game runs (NEW in 0.9.11)
      The file is read again every half second, so a saved change takes effect
      within about a second — no restart, no re-install. When the values really
      changed the log writes one "settings: ..." line; that is how you know it
      was picked up. The wardrobe / story-garment switches and mod
      on/off are live. The exceptions are "lucia = <id>" and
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
  Coexists with Kerosene: both can be installed together. With Kerosene
  0.13.x (ViceHook 0.13.0+), a clothes change rebuilds the whole look through
  the game's own outfit builder; the person pass waits for the piece burst to
  settle and then puts Vicki's person pieces back, so the two mods no longer
  fight.

  VODKA 0.8.x: the launcher no longer loads proxy DLLs sitting beside
  vodka.exe (0.8.1 fixed the launcher startup crash on them); keep this mod
  in the mods folder, as the install script does. The game build this mod
  hooks is still GTA VI 1.0.2.1, which VODKA 0.8.x and Kerosene 0.13.x both
  target.

larp-more-better (v0.8.1+, larp-launcher.exe + bin\larp.exe):
  1. Make a "mods" folder next to larp-launcher.exe (the install root, one
     level above bin) and copy for-Darner\vicki-mod.dll into it, keeping the
     name vicki-mod.dll. No renaming to winmm.dll and no launcher toggle are
     needed; do not set LARP_NO_MODS=1.
  2. The engine's own mod loader reads root\mods, bin\mods and
     %LOCALAPPDATA%\larp\mods (first name wins), after the game image is
     mapped and before its code runs. vicki-mod.ini and vicki-mod.log are
     written beside the DLL.
  3. Quick install: drag your larp-more-better folder (the one with
     larp-launcher.exe, or its bin folder with larp.exe) onto
     "Install for larp-more-better.cmd" in this package.
  The game build this mod hooks is still GTA VI 1.0.2.1, which
  larp-more-better v0.8.1 targets as well; Kerosene can stay installed.

Other mods:
  - VISE (VI Script Extender): loads .asi / .dll mods from the mods folders
    and runs alongside this mod; this mod keeps its own four hooks and does
    not require or use VISE.
  - kerosene-protagonist-extra: its Protagonist Mod can play Vicky with its
    own face / skin / body-shape set and repairs story dress-ups itself. That
    overlaps this mod's person pass — pick one Vicky provider (this mod, or
    its Vicky option), or test the pair before relying on it.
  - Modmee character editor (VISE plugin): its editor is on F5 by default, the
    same key as this mod's menu. Rebind this mod's menu key (menu_key in
    vicki-mod.ini or the Menu key row) if both are installed.

  Auto log summary (NEW in 0.10.1): extract-log.bat/ps1 now ends with an == auto summary ==
      section that says whether the hooks were placed, the transparency check, whether the
      wardrobe merge triggered, and a PASS/FAIL/WARN verdict, so a report can be judged before
      it is sent.
 Since 0.10.0 the
  outfit hooks are back and Kerosene's clothing changes are merged onto Vicki
  (see the 0.10.0 section above).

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

0.10.6 (from the beautyLu analysis, adapted): models or peds that are still streaming in are waited for up to model_wait_ms (default 3000; 0 = off) on the frame hook instead of being given up at once; redirect rules are revocable (each target/look change, mod off or new session drops pending retries and clears the story-made look, then restores the own look); log lines carry a [tag] partition (e.g. [wear], [story], [wait], [redirect], [debug]); F6 writes a read-only state snapshot to the log.
0.10.7 (mask fix): a game/Kerosene-wardrobe outfit that already carries Vicki's own base body (e.g. a mask added to her look) is merged even with one or two garments and no full-body piece, so the mask and its other pieces show; the 3-garment minimum only applies to outfits built on Lucia's own body.
0.10.8 (install hardening): hook placement is all-or-nothing: if one patch fails part-way, the hooks already written are rolled back newest-first and read back against stock before the game's threads resume, so a failed install leaves the game unchanged (the log says "rolled back and verified", or "ROLLBACK FAILED ... restart the game" if a restore itself failed); no menu or every-frame work starts after a refused install.
0.10.9 (refactor, no behaviour change): the story-outfit merge rules (sort_story, full_body, has_vicki_body, carries_vicki_body, story_gate, compose_story) moved to the new vicki-logic crate (source/logic), unit-tested on the host with `cargo test -p vicki-logic` (11 tests covering the 0.10.2 nails, 0.10.5 three-garment refusal and 0.10.7 Vicki-body merge); the DLL calls the same rules and its behaviour, logs and exports are unchanged. The two piece lists now live in source/logic/data/.
0.10.32 (stale local-player pointer): after a save transfer or a Kerosene rebuild the game's cached local-player pointer can name a ped that is not of Lucia's model; the mod then waited 3000 ms for "the local player ped to be one of Lucia's model" and gave up, leaving the game's own look. Each lead now remembers the ped of its model last seen by the dress hook and uses it while the cached pointer disagrees (same model check as before, never another model's ped; refreshed on every dress event, cleared on a new session).
0.10.31 (VODKA hotfix): VODKA maps the game image as a renamed module (larp-image-<hash>.dll), so the GetModuleHandleW("game_scarlett_master.exe") fast path missed and the mod stayed off (no F5 menu). find_game() now also walks the loader's module list (Toolhelp) and accepts the game by code_ready (the game's code at the hook sites); the log buffer is flushed every 250 ms and a 10 s line marks a lookup still running. VODKA keeps F5-F10 (F5 force on-foot): under VODKA set menu_key = Home in vicki-mod.ini.
0.10.30 (performance, built on 0.10.29): the live MetaPed look is read in blocks (about 60% fewer ReadProcessMemory calls per look) and once per tick, reused by the self-test, self-heal, face-off check and pass; the game lookup asks the loader (GetModuleHandleW) before scanning memory; the menu thread polls the pad every fourth frame and caches the game window handle; settings::reload() skips an unchanged ini (mtime + length).
0.10.29 (low-risk hardening + cleanup): the queued person pass no longer falls back to the game's cached local-player pointer (with the player switched to Jason before the pass ran, that pointer named his ped); the log header no longer repeats the mod name; ~1,600 lines of dead watch/datapatch/research code removed; 11 host tests; release builds with strip = "symbols".
0.10.28 (fast face restore): when a chapter transition dresses the ped in another characters whole look, the pass no longer waits for the burst to settle - with Vicki face anchors off the ped it runs at once and the face snaps back in about a second (was ~6 s).
0.10.27 (never touches another character): the self-heal and self-test only look at a ped of the leads own model - with the player switched to Jason the old fallback fed them his ped and Vicki face/body pieces were put onto it (the flicker and broken model reported). Now his ped is never touched.
0.10.26 (refused pieces): a person piece the game will not take onto a ped (the lipstick on stand-in and rapidly re-dressed peds - DirectEquipItem accepts it but it never shows on that peds live list) is left off that ped after three failed attempts for 30 s, so the pass converges instead of re-queueing it on every pass and giving up after 25 s.
0.10.25 (self-heal for a lost face): when the person-pass queue is empty and the ped the mod follows is missing Vicki face anchors after a quiet look, a pass is queued for it (at most once per 5 s per ped) - heals a face broken by a whole look that bypassed the dress hook, and the abandoned ped a stale local-player pointer names.
0.10.24 (old instrumentation swept): dress-wrapper pre-hook, research add-a-piece/finish/merge/from-state hooks, watch caller log, insist counter and research ini key removed (ini_version 9). Only 4 hooks: dress entry, build entry, session start, every-frame; no dress call intercepted or pre-logged.
0.10.23 (no dress interception): removed the repeated-request de-dupe in the dress hook (plus WEARS_LAST/WEARS_SKIPPED/WEARS_RUN state): every dress call from the game or Kerosene now reaches the game untouched. Head stays fully left to Kerosene/game.
0.10.22 (head fully surrendered): all head handling removed from the mod — no hair guard, no hair/colour fill, no hair layer stripping, no headwear/bandana lists, no last-head state. Kerosene/game own the whole head; the person pass keeps only Vicki's face and body (28 pieces). kind-1 choices outside those categories are dropped; selftest only reports lost face anchors. 10 host tests.
0.10.21 (structural hair guard, subtraction): the person pass owns no hairstyle any more. Vicki's face/body (28 non-head pieces) are enforced as before; an existing main hair or hair colour is never replaced or taken off (player/Kerosene wins); an EMPTY hair/colour window is filled with the last worn hair/colour (else shipped 49ac91c5/2ad6cf0d) so the opening or a look rebuild is never bald and the colour returns; foreign strands/caps/alt-hair/beard layers are stripped (fixes half hair); headwear is left alone. Removed: hair adoption into snapshot, snapshot hair/colour, seed_stage_expected, person_diff_no_hair, dual-gender force-equip of kind-1 choices, hair_own and pass_grace_ms (ini_version=8). Keeps 0.10.20 batch asset requests + pass_hand_ms. 17 host tests.
0.10.20 (fast face restore): the person pass requests every missing person asset in one batch (was one per 500 ms, so 28 pieces took ~55 s to stream in after the mod was toggled off/on), and does not hand a piece to DirectEquipItem again until it lands or pass_hand_ms (new ini knob, default 1500 ms) has passed, so the game's outfit queue is not flooded by 300 ms retries. Head root fix unchanged. 20 host tests.
0.10.19 (head root fix): the root fix now covers every head-worn category — hair, hair colour, strands/caps, althair/beard, hair accessories, hats, helmets, bandanas, headphones, masks, shades, goggles and piercings — all left to the game / Kerosene / the player. Vicki's face (head, eyes, eyecaps, lashes, brows, brow colour, teeth, skin layers, lipstick) and body stay under the pass, so her face is never replaced. 20 host tests.
0.10.18 (root fix): the person pass never touches hair, hair colour or any hair layer (strands/caps/althair/beard) — the game, Kerosene and the player own the whole hairstyle. There is no 'expected hair' to force back on, so the bald window, the shipped double bun, the lost hair colour and the hair that cannot be changed are removed at their source; the pass still enforces Vicki's face and body. hair_own=on (default) is the root fix; hair_own=off restores the full 0.10.17 behaviour from the ini. 19 host tests.
0.10.17 (bald window): fixes the bald-then-double-bun sequence when a composed look swaps the hairstyle. Before a snapshot exists, an empty hair category (old hair off, chosen one not landed) no longer makes the pass force the shipped double bun (49ac91c5) into the gap — with hair_own on the hair is left to the game and the snapshot adopts whichever hair lands. hair_own=off restores the old fixed behaviour. 17 host tests.
0.10.16 (maintenance): person-pass knobs are now hot-configurable in vicki-mod.ini (read every second, no rebuild): hair_own (on/off), pass_settle_ms (250), pass_grace_ms (300), pass_retry_ms (300). A read-only selftest (selftest=on, selftest_ms=2000) logs broken invariants (double bun locked in, two hairs, lost face anchor, leftover hair layers) without ever touching the ped, so it cannot conflict with Kerosene. Automatic rollback / menu undo were left out on purpose (they would write to the ped). ini_version=6. 16 host tests.
0.10.15 (task hair): the hairstyle and hair colour on Vicki's own face are captured from the live ped, so a task look with a different hair colour can no longer fail snapshot capture, fall back to the seed, and force the shipped double bun (49ac91c5) back on. Before a snapshot exists the seed never forces its hair over a chosen one; a colour changed in a composed look is adopted too. 16 host tests.
0.10.14 (hairstyle): the hairstyle on Vicki's own face is adopted as hers, so a hair changed in the barber or Kerosene is kept instead of forcing the shipped double bun (49ac91c5) back on every tick. 15 host tests.
0.10.13 (hairstyle): a hairstyle the player picks in the barber or Kerosene is put on by the person pass even when the game's own equip fails (dual gender keys); its strands and caps ride with it. The pass no longer treats its own DirectEquipItem calls as player choices, and waits for a composed look to settle before restoring Vicki's pieces. 13 host tests.
0.10.11 (compatibility): verified against VODKA 0.8.1 and Kerosene 0.13.5 (both current, both on GTA VI 1.0.2.1 — the game executable this mod hooks is unchanged, so the MetaPed addresses hold). Notes: with Kerosene 0.13.x, a clothes change rebuilds the whole look through the game's own outfit builder; the person pass waits for the piece burst to settle (350 ms of quiet) and then re-applies Vicki's person pieces, so the two mods no longer fight. Kerosene 0.13.1+'s Wear Their Look keeps a look's face and body and is now safe to use (the person pass puts Vicki's own face, hair and body back); Model Changer still is not (a model change replaces the body the look is built on). VODKA 0.8.x's launcher ignores proxy DLLs beside vodka.exe; the mod stays in the mods folder.
0.10.10 (new direction, Kerosene-style): the offline story-outfit composition is retired. The game's own outfits (story costumes, the wardrobe, shops, Kerosene) now pass through as they are, and the every-frame person pass fixes Vicki's person categories on the live ped instead: her 30 person categories (body, head, face, hair, brows, lashes, hair colour, ...) captured from her live ped, one piece per category; wrong pieces are taken off (RemoveMetaPedItem) and missing ones put on (BuildItemKey + DirectEquipItem), additions before removals so hair is never left off; extra hair layers (alt/proxy hair, beards) are taken off only. Single pieces the player chooses (barber hairstyles, hair colours, makeup) are kept instead of being reverted. The pure rules live in vicki-logic (11 host tests). The old merge code, the whitelists and the two piece lists are gone.
