# Skin routes: removing Vicki's tattoos without losing her face

> **Historical (0.10.4).** The skin module described here (`skin.rs`, the composition/decal
> hooks and the mandy/filter/auto routes) was removed in 0.10.4: Vicki's tattoos live in the
> game's native layers, so no mod-side route could remove them. This file is kept for the
> investigation and the findings.

Vicki has tattoos baked into her skin overlays. The user wants them gone but wants her to stay
Vicki — her face, freckles, hair, body shape and story outfits must all remain. Two independent
routes are implemented in `skin.rs`, plus a diagnose mode to make route B precise. All are ported
from the Mandy LARP adaptation layer (GPL-3.0-or-later) and are **experimental**.

## Why "just use Mandy's skin" cannot keep Vicki's face

Reading Mandy's adaptation source (`appearance/skin_layers.h`, `appearance/appearance.h`,
`larp_appearance.h`) shows that her skin is not a standalone texture she can lend us:

1. **The skin swap is gated on the face swap.** `compose_skin` only substitutes her layers when
   `copy->face_replaced` is true — i.e. only after the head has been replaced by Mandy's head kit.
   It is one operation: face and skin change together. There is no "skin only" path in her build.
2. **Her skin textures are loaded by her own streaming flow.** `resolve_face()` pulls `MANDY_SKIN`,
   `MANDY_UPPER`, `MANDY_LOWER` and 15 surface materials out of the title catalog, and
   `skin_resident()` streams their keys into a private bank (`stream.skin_bank`) with a request at
   `game+0x2eaeb0`. That bank and its `face_bank_list` are Mandy-mod state; the bare game does not
   have them. A DLL that only swaps the nine layer keys but not the bank will not find the textures.
3. **The nine layers are Mandy's UV/material set.** `mandy_layers[]` (9 keys) + `mandy_opacity[]`
   are composed with `MANDY_MODEL`. Dropping them onto Vicki's model with her bank is not a
   guaranteed match.

So route A is offered as an experiment, not a promise. Route B — filtering Vicki's *own* overlay
layers — is the one that provably keeps her identity, because it only removes layers and leaves the
rest of her composition (face, tone, hair) untouched.

## The hook

`compose_skin` at `game+0x27bf6c0`, entry bytes `41 57 41 56 41 55 41 54 56 57 55 53`
(12 bytes, same build as Mandy: game 1.0.2.1, PE timestamp 1794606036). If those bytes differ the
hook is not placed and the rest of the mod runs unchanged.

Signature (Windows x64, first four in registers, rest on the stack):

```
void *compose_skin(const LayerValues *sets, const LayerValues *strengths,
                   const LayerValues *native, const LayerValues *opacity,
                   void *banks, uint64_t model, void *result);
```

`LayerValues = {u32 capacity, u32 count, const u32 *data}`; `data` is an array of overlay keys. A
tattoo is one (or a few) of these keys. The hook's `before` callback sees `sets`/`strengths` in
RCX/RDX and `native`/`opacity` in R8/R9; `model` is the 6th stack argument (`Regs.ret + 0x30`).

## The three modes (F5 > Skin)

| Mode | ini | Effect |
|---|---|---|
| off | `skin = off` | Hook placed but changes nothing. |
| **diagnose** (default) | `skin = diagnose` | Log each distinct `(model, layer keys)` once to `vicki-mod.log`. Does not change appearance. |
| route A | `skin = mandy` | Replace the four layer descriptors with Mandy's nine keys + opacities; keep the game's bank/result. |
| route B | `skin = filter` | Remove the keys in `tattoo_keys` from `sets`/`native` (values stay aligned); keep everything else. |

`skin_model` (16-digit hex) limits a route to one composer `model` hash — set it from the diagnose
log so route A/B never touch Jason or NPCs. `0` (default) means all characters.

## What to do at the game (to finish route B)

1. Install 0.9.6, leave F5 > Skin at **diagnose** (the default). Play a bit so Vicki is on screen
   in a few outfits, then close the game.
2. Open `vicki-mod.log` and find lines like:
   `skin: layers base=... model=6b13b6b43f959856 sets[n]=a,b,c... native[n]=...`
   - Note the `model=` value for Vicki (the one whose layers change with her outfits). Put it in
     `vicki-mod.ini` as `skin_model = <that 16-digit hex>` and restart.
   - Compare the key lists across her looks: tattoos are the keys present in every tattooed look.
   - Send me the log; I will identify the exact tattoo keys and put them in `tattoo_keys`.
3. Set `skin = filter`, restart, and confirm: tattoos gone, face/tone/hair/outfits unchanged, and
   cutscenes still show Vicki (story_merge is untouched by this hook).
4. Optionally try `skin = mandy` to see whether the nine-layer substitution looks right on this
   build without Mandy's bank. If it shows blank/wrong textures, that confirms section 1 above —
   stay on route B.

Zero-risk fallback: set `skin = off` (or `0`) — identical to 0.9.5 behavior.

## Credits

Skin composer hook, Mandy's layer/opacity tables and the diagnosis approach are ported from the
Mandy LARP adaptation layer, GPL-3.0-or-later. The composer hook technique follows Darner's
`callhook` (TrustNo1 and Darner's contributors), GPL-3.0-or-later, as used throughout this mod.
