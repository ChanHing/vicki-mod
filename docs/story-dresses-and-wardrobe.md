# Wardrobe default and the chapter-1 story-dress bug

This note records why the wardrobe stays ON by default, what caused the old
"story dress does not apply" bug (chapter 1, yacht), and how 0.9.3 prevents a
repeat. It is a design record: no gameplay change is needed for the default,
because the shipped default is already ON.

## 1. The wardrobe is `Auto` by default — shown as a distinct state

Since 0.9.4 the three values have three distinct names in both the F5 menu and
the ini; `Auto` is no longer disguised as "on":

| Value | Menu / ini | Behaviour |
|---|---|---|
| `Off` (0) | `Off` / `off` | Always the look picked in F5; the game's own outfits are replaced. |
| `Auto` (2) | `Auto` / `auto` | Game wardrobe/shops go on; a costume the *story* builds on Lucia's own body is merged onto Vicki (see below). **This is the default.** |
| `On` (1) | `On` / `full` | Every composed outfit with a body is let through unchanged — including story costumes, which then put the original Lucia's face and body back. This is the 0.9.2 behaviour the user rejected. |

`settings.rs` starts Lucia with `WARDROBE[0] = Auto` (numeric 2) and Jason with
`On` (numeric 1). The F5 row cycles `Off -> Auto -> On -> Off` with the arrow
keys, and the ini writes `off` / `auto` / `full` (`wardrobe_ini` and
`wardrobe_from_ini` in `settings.rs`). A fresh install is therefore immersive
by default: the game's wardrobe, barber and shops dress Vicki, and story
costumes can be merged.

**Backward compatibility.** Old ini files only had the word `on`, which meant
`Auto` for Lucia and `On` for Jason. The reader keeps that per-lead meaning for
`on` / `1`, so upgrading cannot silently flip an existing Lucia save into the
raw `On` state (which would break the yacht dress). New files use the explicit
`auto` and `full`, so the two states are distinguishable from then on.

`Auto` must stay the default: it is the only value that gives both an open
wardrobe and a Vicki who stays Vicki in cutscenes.

## 2. Root cause of the 0.5.0 yacht bug

Symptom: in chapter 1 on the yacht, the story changes Lucia into a dress; with
the old mod the dress did not appear — Vicki kept the look picked in F5.

The cause is in `wears.rs::worn_under`, in the guard that decides whether to let
a game-composed outfit through or replace it with the worn look. Two facts
about a story outfit matter:

1. it is **composed** (the game builds it at runtime, kind 3) or a ready-made
   **kind 4** look;
2. it is built on **Lucia's own body** — the code calls this `hers`
   (`lucias_body(pieces)`).

The guard is:

```rust
let bodiless = pieces.is_some() && of > 0 && !hers && held * 3 < of * 2;
let through = match mode {
    Wardrobe::On => !bodiless,
    _          => !hers && !bodiless,   // Off and Auto
};
```

For a story dress, `hers` is true, so in `Auto` (the default) `through` is
false. The old builds had no alternative path, so the code fell through to the
last line and replaced the outfit with the worn look:

```rust
(filed != self.filed).then(|| self.look.load() as u64)
```

That is the bug: **the story's dress was classified as "Lucia's own body, so
replace it", and Vicki's fixed look was put on instead.** The same mechanism
is described in the code for the repeated-dress case: the game asks again and
again to put one piece (e.g. back to the orange bikini) onto whatever the lead
wears, because the lead is never allowed to wear what it asked for — a flicker
the log records as thousands of requests.

Nothing was broken in the game or in the look files: the mod simply never let
the story's garment reach the character.

## 3. How 0.9.3 prevents a repeat

0.9.3 (Alpha 5.1 base) adds `story_garments`, **on by default**, and a
`story_merge` path in `wears.rs`. A story costume built on Lucia's own body is
no longer discarded; its garments are merged onto Vicki's base skin — Vicki's
face, hair and body with the scene's clothes (shoes included). This is exactly
the yacht case, and it is why the wardrobe default must stay `Auto`: the merge
branch is gated on `mode == Wardrobe::Auto`. Three merge routes exist:

- **kind 3 composed on Lucia's body** (`story && hers && mode == Auto`): merged
  at a dress. This covers a costume the game assembles in the scene.
- **kind 3 flashback outfit** (prison-window coffee shop / bank, holding the
  grey hoodie `eaba8bc0`): merged, with Vicki's own hair kept.
- **kind 4 ready-made look** whose id is in `STORY_OUTFITS` (currently only the
  prison outfit `0x9147f2fe`): merged, files asked for first.

The log makes every case visible. Look for `story garments:` lines in
`vicki-mod.log`; a costume that is seen but not merged is written out as
`not merged in this build, would keep [...]`, with its id and pieces, so the
reason is never silent again. That observability is itself part of the fix.

### Residual risk — how it could still happen

Two gates can still stop a particular story dress from being merged:

1. **kind 3 merge needs a full-body garment.** `story_merge` is called with
   `need_full = true` on a first sighting, and returns without merging when the
   costume has no dress or jumpsuit whose component hash is in
   `dress-pieces.txt` (25 entries). A two-piece outfit (top + skirt) with no
   listed full-body piece would not be merged — deliberately, so Vicki is not
   left nearly naked. A yacht dress of that kind needs its hash added to the
   list.
2. **kind 4 merge is allow-listed.** Only ids in `STORY_OUTFITS` are merged.
   If the yacht costume is a ready-made kind 4 look, its id must be added there.

Both are data, not guesswork: the log line for an unmerged costume gives the
exact id, hash and kept pieces. Until that line is captured for the yacht
scene, the honest status is: the mechanism that caused the 0.5.0 bug is gone,
and the specific yacht costume has not yet been confirmed against the lists.

## 4. What to do at the next yacht test

1. Install 0.9.4 and leave the wardrobe alone — F5 should show it **Auto**.
2. Play through the chapter-1 yacht dress change.
3. Send `vicki-mod.log`. In it:
   - a `story garments:` line with the costume's id/hash means it was seen;
   - `merged` / a made look means the fix worked;
   - `not merged ... would keep [...]` means the id or hash is not in the lists
     yet — add it to `STORY_OUTFITS` or `dress-pieces.txt` and rebuild.

Do not switch the wardrobe to the literal `On` value to "force" the dress:
that is 0.9.2, and it brings back the original Lucia in cutscenes.
