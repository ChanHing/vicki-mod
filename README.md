# vicki-mod-opt

Optimization project for [Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod),
following the engineering practices of [larpcity/larp](https://github.com/larpcity/larp/releases)
latest stable **v1.3.0**.

## Current version: 0.9.14 (upstream Alpha 5.1 + preload + configurable menu key + A3 log + story outfits + 3-state wardrobe + body shape + thigh + muscle + height sliders + skin routes; wardrobe hooks off for Kerosene; ini hot reload; MetaPed diagnose)

Release file: `VickyMod-0.9.14-windows.zip` (for-Darner/vicki-mod.dll, for-CNF/winmm.dll, README.txt, README-zh.txt)

Upstream check (2026-12-15): [Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod)
still ends at **Alpha 5.1** (2026-12-13, commit `6ca8e71`), but the same author's successor
project [Sweet-Victory/protagonist-swap-mod](https://github.com/Sweet-Victory/protagonist-swap-mod)
is at **alpha 2.2** (2026-12-11). Worked through it: what is worth taking for a Vicki-only build
is the **configurable menu key** (in 0.9.12); the rest (312-character roster, skeleton swap,
moves for either lead, VODKA installer) is either already here in another form or belongs to a
many-character mod. See "What is in our build".

### Based on: upstream Alpha 5.1 (2026-12-12)

Alpha 5.1 is a scheme-level rework over 5.0: per-lead outfit management, a roster of all
characters, Swap places, wardrobe guards fixing the invisible-Vicki bug, watch.rs
outfit-registry observation, and the base skin composed by the game's own composer.
New in 5.1 are **story garments**: the game's composed story outfit is merged into the
look piece by piece (`wear-pieces.txt` / `dress-pieces.txt`) instead of being replaced
outright. The datapatch memory-patch scheme and the lipstick rule are gone upstream.

### What is in our build

| Item | What it does |
|---|---|
| **Pre-load** | `take()` loads every look of a character once, when she is taken; `put_on()` switches outfits via the pre-loaded pointer, skipping the `load_look()` disk read — switching drops from hundreds of ms to a few ms. |
| **F5 fix** | The UI thread sets a 300 ms suppression window when it detects F5, so the game cannot read F5 in that period — fixes the first-person switch on F5 (a conflict with the WorldSmith trainer, which binds F5 to a camera toggle). |
| **A3 log** | One kept-open file handle with batched writes, a header carrying the machine's facts (host/pid/CPUs/RAM), and a roll-over at 2 MiB (vicki-mod.log.1). |
| **Story outfits** (from Alpha 5.1) | Story animations (sitting, hand actions) are calibrated for the story outfit's shoe height, so forcing Vicki's heeled looks (11-14) left a seated pose floating and hands above objects. 0.9.2 simply let the game dress her, which also reverted her face to the original Lucia. 0.9.3 uses Alpha 5.1's piece lists: in a cutscene she keeps Vicki's face, body and hair, and only the scene's garments (shoes included) are merged in — the animation lines up and she is still Vicki. On by default (`story_garments = on`). |
| **Three-state wardrobe, `Auto` by default** (0.9.4) | The F5 wardrobe now shows three distinct states — `Off` / `Auto` / `On` — instead of disguising `Auto` as "on". The default is **`Auto`** (`wardrobe = auto` in the ini): the game's wardrobe, barber and shops dress Vicki **and** story costumes are merged onto her own face and body, so chapter-1 yacht dresses and cutscenes keep working. `On` (ini `full`) is the raw pass-through that brings back the original Lucia in cutscenes — available, but not the default and not recommended. Old ini files saying `on` are still read as `Auto` for Lucia, so upgrading cannot silently break story dresses. |
| **Body Shape — slimmer slider** (0.9.5–0.9.8, experimental) | An F5 **Body shape** slider (0–20% slim, in **1% steps**, default **13%**) makes Vicki slimmer using the game's **own body-control store and setter** (port of Kerosene's Body Shape core, GPL-3.0-or-later; credits in `docs/body-shape-research.md`). 0.9.7 fixed the slider direction (it was making her fatter); 0.9.8 moved the butt control into the thigh slider and widened coverage to 8 controls (belly, hips, chest, love handles, shoulders, upper arm, forearm, calf). Values are written relative to her own base, read once and restored at 0%. Re-applied every 500 ms, so a cutscene that resets the game's values is corrected within half a second. **Height, face and skeleton are untouched** — no global scale, no skeleton hook — so it cannot reproduce the 0.9.1 cutscene misalignment. Wrong game build or a hooked routine → signature check fails, the module stays off. |
| **Thigh — thigh + butt slider** (0.9.8, experimental) | An F5 **Thigh** slider (0–20%, 1% steps, default **17%**) drives the thigh and butt fat controls only, independent of Body shape: her thighs and butt can be slimmer (or more natural) than the rest of her body. |
| **Skin — two tattoo-removal routes** (0.9.6, experimental, **not working yet**) | An F5 **Skin** setting cycles `off → diagnose → mandy → filter`. Port of Mandy's skin-composer hook (GPL-3.0-or-later). **diagnose** (default) writes each distinct skin layer set and each decal tag set to `vicki-mod.log`. What the logs show: Vicki's model `0x6b13b6b43f959856` composes with `sets[0]=` (no overlay layers) and only two native layers, while other characters compose 9–19 native layers — so her tattoos are in the game's **decal** system (`collect_decals 0x37437d0`), not in the composer. Three hooks are placed (`0x27bf6c0`, `0x37437d0`, `0x3745230`), but the decoration hook's ped never matched the local player's, so every decal logged `[other]` and no key could be attributed to Vicki; **as of 0.9.10 neither route removes tattoos**. 0.9.10 makes that diagnosable instead of silent: `wears::code_ready` no longer waits for the disabled wardrobe hooks (a co-installed Kerosene could otherwise keep the skin hooks from ever being placed), the first eight decoration calls log `ped` vs `local`, each decal line carries `after model=…`, and when the decoration hook never runs at all, decals are tagged `[unwatched]` and filter falls back to every ped instead of doing nothing. |
| **Wardrobe hooks off — Kerosene compatibility** (0.9.9) | Kerosene's MetaPed path hooks the game's dress routine and re-applies a look every second; our `wears.rs` hooks the same routine and replaces the look. Both at once fight over the look (double dressing, flicker, outfit override cleared). Since the tattoo routes do not work yet there was nothing to gain from keeping our hooks, so `wears::install` places **no** wardrobe patch. Body shape, the thigh slider and the skin hooks are independent of it and stay on. The wardrobe code is kept and still compiled (`#[allow(dead_code)]`) so it can be switched back on. |
| **Settings file version** (0.9.9) | `vicki-mod.ini` now carries `ini_version = 2`. An older file (no version line, `slim = 0` from the 0.9.4-era default) is migrated once to the current defaults (slim 13%, thigh 17%) and rewritten, so upgrading no longer needs the ini deleted — the earlier "the slider does nothing until I touch it once" was exactly that old `slim = 0` overriding the new default. |
| **Muscle slider** (0.9.14, from Kerosene 0.10.0's body-shape table) | A new F5 **Muscle** row (0–20%, 1% steps, default 0% natural) drives the game's own muscle controls (chest, belly, love handles, hips, butt, thigh, calf, shoulders, arms incl. biceps/triceps, back, neck). The Body Shape slider's fat coverage also grew to Kerosene's full fat table (back and neck fat added). Values are relative to the character's own, re-applied every 500 ms. |
| **Height slider** (0.9.14, Kerosene's "size" mechanism) | A new F5 **Height** row (100% = her own height, up to 125%, 1% steps, default 100%) scales her body through the game's own entity matrices: rows 1–2 of the ped's entity matrix (+0x40) and three more matrices the ped owns (+0x28→+0x160/+0x1E0, +0x38→+0x50) hold "size − 1" in their spare w slots (+0x1C/+0x2C), written every tick because the game puts its own back. Her own size is read once and is the floor (never shorter than she is), cap 1.25×. **Known limitation**: without Kerosene's pose-hook "standing" fix a taller body stands on slightly bent knees; kept modest on purpose. |
| **MetaPed component log — Kerosene-compatible** (0.9.13) | `skin = diagnose` now also writes one `metaped: ped=… comps=N cat:item …` line to `vicki-mod.log`, once per change, read-only. It is the same look model Kerosene uses (`ped+0x9C` ECS → `0x00FE83B0` MetaPed → `+0x160` count / `+0x168` blocks → definition `+0x50` item / `+0x54` category), so tattoos show up as items in their own categories instead of skin-composer layers. No hook, no write, and the accessor's first bytes are checked first (`89 C8 25 00 00 3E 00`); runs cleanly beside Kerosene. Gives the hashes for a later `RemoveMetaPedItem` (`0x019E50C0`) remover. |
| **Settings hot reload** (0.9.11) | The ini has always been re-read by the main loop; 0.9.11 makes that safe to rely on while testing. It is read every 500 ms, so a saved edit applies in about a second with the game running: `slim`, `thigh`, `skin`, `tattoo_keys`, `skin_model`, `wardrobe`, `story_garments`, `mod` go live, and the log writes one `settings: ...` line when the values really changed. Only `lucia = <character>` and `lucia_body = theirs` wait for a new ped (scene change or reload). Two hardenings: a file caught half-written (editors that truncate before writing, e.g. Notepad) is skipped for that tick instead of being read as an old ini and resetting the sliders over the user's text, and a BOM saved by an editor is stripped so `mod = ...` is not read as `\uFEFFmod`. Save from one place at a time — the F5 menu rewrites the whole file on any change. |
| **Configurable menu key** (0.9.12, from upstream 2.2) | A new **Menu key** row in the menu: press Enter, then the key you want (Escape keeps the old one); `menu_key` in the ini takes F1–F12, a letter, a digit, Numpad0–9, Insert/Delete/Home/End/Page Up/Down/Tab, or a virtual-key code like `0x77`. Default stays F5. This is the clean fix for the F5 / WorldSmith trainer camera-toggle conflict: with a key of one's own the 300 ms hide is not needed (and is applied only while F5 is the menu key). A menu key that the picker also uses (a letter, a digit, Space, Backspace, Page Up/Down) types into the picker's search instead of closing the menu, as upstream does. |

Not ported: A1 datapatch acceleration (upstream abandoned the memory-patch scheme),
the watchdog (upstream fixed the invisible bug with wardrobe guards). The 0.9.1 global
**body scale** was dropped: its actor-root anchor scales scene characters too and
breaks cutscenes, so Vicki keeps her native height instead.

### Build

```sh
scripts/build.sh    # needs cargo-zigbuild + zig (zig acts as the cross linker, windows-gnu target)
```

Source in `source/` (upstream Alpha 5.1 + the changes above).

## Usage

See [dist/README.txt](dist/README.txt) (English) and
[dist/README-zh.txt](dist/README-zh.txt) (中文使用说明) — install, the F5 menu,
and removing the mod.

**VODKA**: in the launcher open **Mods → Open folder** (the `mods` folder beside
`vodka.exe`), copy `for-Darner/vicki-mod.dll` in, refresh the list and make sure
it is enabled, then start the game as usual. `vicki-mod.ini` and
`vicki-mod.log` are written beside the DLL. No renaming to `winmm.dll` is needed.
It runs alongside Kerosene: our wardrobe hooks are off since 0.9.9 and the
MetaPed log is read-only.

## Documentation

- [docs/story-dresses-and-wardrobe.md](docs/story-dresses-and-wardrobe.md) — the three-state wardrobe and why `Auto` is the default, the root cause of the 0.5.0 chapter-1 yacht "story dress does not apply" bug, how story_merge prevents a repeat, and what to check in the log
- [docs/body-shape-research.md](docs/body-shape-research.md) — the Kerosene body-control mechanism, why shape (unlike scale) is safe for cutscenes, the port plan, the tattoo-removal investigation, risks and credits
- [docs/skin-routes.md](docs/skin-routes.md) — the two tattoo-removal routes (Mandy's layers vs. filtering Vicki's own), why skin and face cannot be split in Mandy's build, the diagnose step, and how to set `tattoo_keys` / `skin_model`
- [docs/optimization-from-mandy-mod.md](docs/optimization-from-mandy-mod.md) — optimization directions learned from the Mandy LarpMod experimental build (body profile injection, structured logging, secondary-protagonist detection, more)
- [docs/optimization-directions-0.9.md](docs/optimization-directions-0.9.md) — optimization directions from 0.9.0 (performance / stability / compatibility / features / engineering, with a priority table)
- [docs/optimization-directions.md](docs/optimization-directions.md) — historical: directions from the Alpha 4.0 era (mostly done in 0.5.0)

## Licence

GPL-3.0-or-later (see LICENSE, as upstream requires). This build is based on
upstream [Sweet-Victory/vicki-mod](https://github.com/Sweet-Victory/vicki-mod) Alpha 5.1,
which contains code ported from Darner (the hook mechanism, callhook, by TrustNo1 and
Darner's contributors). Our changes (Pre-load / F5 fix / A3 log) are released under
GPL-3.0-or-later as well.

The configurable menu key (0.9.12) is ported from the same author's successor project
[Sweet-Victory/protagonist-swap-mod](https://github.com/Sweet-Victory/protagonist-swap-mod)
alpha 2.2 (GPL-3.0-or-later): its `menu_key` setting, `key_name` / `key_allowed`, the menu's
"Menu key" capture and the picker-key precedence, fitted to this build's modules. Its 2.x
notes on skeleton swap, moves and story characters were read for the comparison only — no code
from those features is included.
