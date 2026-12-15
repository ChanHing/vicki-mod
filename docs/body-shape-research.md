> **Status (0.9.16):** our own body-shape / thigh / muscle / height sliders were removed because they duplicated Kerosene's Body Shape controls and matrix size slots and overwrote each other; this document is kept as research history.

# Body shape and tattoo removal: research and port plan

> Researched 2026-12-14 from two third-party projects that run on the same game build
> (Xbox 1.0.2.1, `game_scarlett_master.exe`, PE timestamp 1794606036):
> - `ACDevkit/Kerosene` (GPL-3.0-or-later) — Body Shape (EXP), `src/bodyshape.cpp` (2015 lines).
> - `Everyone Is Mandy` LARP adaptation 20261209-3 (GPL-3.0-or-later) — `body_profile.h`,
>   `appearance/skin_layers.h`.
>
> Both credits chains are GPL-compatible with our upstream (Sweet-Victory/vicki-mod, Alpha 5.1).
> If code is ported, the credits below must be kept (see "Credits" at the end).

## What makes up Vicki's body — three separate mechanisms

| Part | How the game builds it | How each project changes it |
|---|---|---|
| Face / skin / tattoos | A stack of skin overlay layers composed at draw time | Mandy replaces the whole skin with her own 9 layers (no tattoos). This is a **skin-compose hook**. |
| Body shape / height | Named float controls (fat, muscle, breast, hips...) in a per-ped parameter store; the game builds the skeleton and fits clothes from them | Kerosene writes those controls with the game's own setter (no skeleton hook needed for shape). Mandy injects 12 fixed kit/control hashes (one fixed body). |
| Overall actor scale | `actor root offset scale` matrices | 0.9.1 and Mandy's height build wrote a **global** scale: it scaled scene actors too and broke cutscenes. Abandoned. |

## Why the Kerosene route is the right one for "slimmer + adjustable"

- Kerosene's body controls are **real continuous sliders**: 36 named controls (chest/belly/hips/
  legs/arms/back), each a float in `[-0.5, 1.5]`, with a "more" and often a "less" game control
  id. One slider drives both directions. There is also an overall Body Fat and Body Muscle that
  move every fat/muscle control, plus a Body Size (100–125%, floor = the character's own).
- It is **per-ped**: values are read from and written to the played character's own store, and
  restored when that ped is left. It never touches scene actors — so no cutscene scaling bug.
- Critically, shape is applied through the game's own setter, so the game rebuilds the skeleton
  and fits the clothes itself. "Slimmer" does not need any skeleton hook and does not change
  height, so it cannot reproduce the cutscene misalignment of 0.9.1 / Mandy's height build.
- Kerosene's separate skeleton hook (pose routine + copy/pose jobs) is only for **face shape,
  bounce, clothes fit and standing-straight-when-taller**. Per the user's decision, that part is
  **out of scope** for the first port. "Slimmer" needs none of it.

## Kerosene's mechanism (game build 1.0.2.1 only; RVAs from the preferred base)

All addresses are RVAs. Kerosene verifies the first bytes of each routine before using it.

- Game image check: PE timestamp `1794606036`, image size `0x0B06D000`.
- Local player ped: `game + 0xAB56E38` holds the current player's `CPed*`
  (same address Mandy uses; both verified on this build).
- Body-control store chain, from a ped:
  1. `ecs = *(u32 *)(ped + 0x9C)` (the ped's ECS handle).
  2. `entity = entityFromId(ecs)`, game RVA `0x04D9FA40`, signature
     `uintptr_t (*)(u32)`.
  3. Three component type indices are bytes at global RVAs `0x0ABC3B18`, `0x099A9FE8`,
     `0x0A95DF30`.
  4. `component(obj, type)`: for k in 0..6, byte at `obj + 0x18 + type*6 + k`;
     `0x1E` means empty; else pointer at `obj + 0xA0 + slot*8`.
  5. `x = component(entity, t3)`; `obj = *(x + 8)`; `a = component(obj, t1)`;
     `c = *(a + 0x18)`; `i = *(c + 0xC0 + t2)`; `store = *(c + 0x10 + i*8)`.
- The store: `+0x20` a list of 12-byte entries `{id u32, type u32, .., slot u16 at +0x0A}`,
  `+0x50` their count, `+0x68` the value frame (value = `*(float *)(frame + slot*4)`).
  Body controls have `type == 0x2DEEFADD`.
- The game's setter: `setParam(store, id, value)`, RVA `0x04F95310`,
  signature `void (*)(uintptr_t, u32, f32)`. Values are clamped to `[-0.5, 1.5]`.
- Application: the character's own values are read once (before anything of ours is on them)
  and kept as the base, in `bodyshape.ini`. A slider at `p` percent writes
  `base + (p/100) * range` to the control(s) for that slider; `0` writes nothing.
  Values are written again whenever the game puts its own back (Kerosene every frame; a
  control the game keeps resetting more than 45 times in 3 s is left to the game, to avoid
  twitching).
- Restore: on leaving the ped or unloading, every control we wrote is set back to its base.

### The 36 controls (id = game hash; "less" 0 means one input only)

Chest: `chest_fat` more FBC18785 less 47164EB7; `chest_muscle` F8CA1901;
`breast_size` 377B0101 / 48F90678; `breast_height` F9BC636E / 12B6DD5F;
`breast_spacing` B3E7142F / 36C800C8; `breast_round` 8A7D0C78 / B2EFCB7F;
`cleavage` F9DC7B4C / C7717EDF; `chest_height` A064C82B / 9B89A2B0.
Belly: `belly_fat` EFC858C0 / 74A5940E; `belly_muscle` 860A629A;
`belly_round` A1AEDE2A; `love_handles` B0C81E7F / 9FFEC641;
`love_handles_muscle` 3F088CD7.
Hips: `hip_fat` 0978BF99 / 596B89F1; `hip_muscle` FC1AAED3;
`hip_width` 6C83D62B; `hip_height` A64A2B22 / EE16A69C;
`butt_fat` B65F7951 / 1D70BFC2; `butt_muscle` 2267FEEB; `butt_size` 5A502AE2.
Legs: `thigh_fat` 525A6395 / 7636CA63; `thigh_muscle` 9E37DC2E;
`calf_fat` 4C92B04A / B3925C52; `calf_muscle` 798AA11F.
Arms: `shoulder_fat` 6D8264CA / FB039566; `shoulder_muscle` AB82DA7B;
`upper_arm_fat` C8A41369 / 5A7029E5; `upper_arm_muscle` 37657A6B;
`biceps` C0FD5915; `triceps` A981E727; `forearm_fat` 7E5F130B / 49C5AC98;
`forearm_muscle` 33C4E1EA.
Back: `back_fat` 722B3991 / E79422CF; `back_muscle` 083E8443;
`neck_fat` 334633C1 / EFC4DBFF; `neck_muscle` 97D111CF.

Matching the store's ids to these controls is what makes a slider possible; the "more"/"less"
pairs mean a single percent can raise or lower a body part around the character's own value.

## Tattoo removal — why it is a separate, higher-risk job

- Vicki's tattoos are skin **overlay layers**, not wardrobe components. Our catalogue
  (`wear-pieces.txt`) classifies pieces as g/b/h/v (garment/body/hair/Vicki's) and has no tattoo
  or skin-layer category, so there is no component hash to filter out through the look composer.
- Mandy removes tattoos by hooking the game's skin compose function and replacing the whole
  skin with her own 9 overlay hashes + opacity array:
  layers `98e8cd3b 187e3975 3f4a10c6 e56372e8 b36c4263 f2b00c3c 08d0f54b 954d48de b726a702`,
  opacity `35 16 40 40 40 70 12 12 12`, model `MANDY_MODEL 0x95460bfdb3907738`. That also changes
  the skin to Mandy's, which is **not** what "keep Vicki, remove tattoos" wants.
- To remove only the tattoos we would need to identify which overlay layers are the tattoos on
  Vicki's own skin and drop just those, which needs either the game's overlay ids for Vicki or a
  runtime capture of the compose inputs. That investigation needs the game running with logging;
  it cannot be completed offline. **Deferred to a separate, test-first task.**

## Port plan (what this change does)

1. **New `body` module** — port Kerosene's body-control core only (store chain, `dofsOf`,
   `setParam` wrapper, base read/restore, per-ped retry/fight detection) using safe reads/writes
   from `mem.rs` and `transmute`d game calls guarded by RVA signature checks. No skeleton hooks.
2. **`settings.rs`** — a `slim` master slider plus a few per-part sliders, stored in
   `vicki-mod.ini` (separate keys), all default `0` (off). No change to 0.9.4 behaviour unless a
   slider is moved. Body controls are restored to base when all sliders return to 0.
3. **`ui.rs`** — a Body Shape row in the F5 menu with left/right percent steps.
4. **`lib.rs`** — call the body tick on the existing 1 s worker loop (shape changes are not
   frame-critical; Kerosene's per-frame cadence was for fighting constant game resets, which we
   approximate by re-applying on a short interval and on settings changes).

## Risks and safeguards

- **Wrong game build / other mod hooked the routines** → signature check fails, the body module
  logs why and stays off. Never writes to an unverified address.
- **Game calls fault** → `mem.rs` reads/writes fail safely; game-call wrappers are wrapped so a
  fault is caught and the module switches itself off for the session (as Kerosene does with SEH;
  Rust equivalent: catch via a guarded call or fence the addresses before calling).
- **Cutscene misalignment** → none expected for shape only (no scale, no skeleton hook, height
  unchanged). Still must be tested in the first chapter and a seated cutscene before release.
- **Clothes fit** → the game fits clothes from the body controls itself, so a much slimmer body
  may leave loose clothes; Kerosene's separate Clothes Fit hook is out of scope. Keep slider
  ranges modest (master slim ≤ 100%) for the first release.

## Credits (must be kept if code is ported)

- Kerosene, `src/bodyshape.cpp` (GPL-3.0-or-later).
- Modmee Character Editor by Modmee (GPL-3.0-or-later, used with permission) — the method;
  built on research and data by **KLVS and Z-ROX** (GPL-3.0-or-later) — the body-control store
  chain, the setter and the bone look-up; control names from SixNG by holdmysocks (the library
  behind OpenVI by TheoBIET, GPL-3.0).
- Mandy / Everyone Is Mandy by MandyWave — the skin-layer/tattoo mechanism (research only).
