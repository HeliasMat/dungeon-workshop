# Films on a real DS game

A film of the Workshop can be played by Pokémon Mystery Dungeon: Explorers
of Sky itself, as one of its own cutscenes: exported to the game's script
language (`scene_player export-ds`), put in a copy of your own ROM
(`tools/ds/patch_rom.py`), and played in an emulator. What exports and what
does not: `tools/ds/LIMITS.md`.

The export is the library `ds_export` (`ds_export/src/lib.rs`: `film`,
`dungeon`, `table`), which `scene_player export-ds` calls; what each word
becomes on the DS is declared with the word (`film_core/src/ds.rs`), and
the Python side, what puts it in the ROM, is `tools/ds/`.

## Writing a film for the DS

A line `for ds` before the first scene (the Script's **DS Mode** writes it)
says the film is for the DS, played as a new game starts; `for ds scene`, in
place of a scene of a game going on (the hero and partner chosen). Then what
the DS can't play is told as you write, from the same table `scene_player
export-ds --table` prints (`film_core/src/ds.rs`): a word the DS has nothing for
(`E-DS-WORD`, with how to write it: a `fight` as blows of `attack`), a word
that exports with a loss (`R-DS-LOSS`: what is lost), more than 21 Pokémon at
once in a scene (`E-DS-ACTORS`: who the export leaves out), more species in
a scene than their sprites have room for (`R-DS-SPRITES`, below), a place that is
neither a map of Sky's nor a decor of yours (`E-DS-PLACE`; a decor is a
`R-DS-LOSS`, below), the hero or the partner before the player
chose them (`E-DS-HERO`), a zoom or a frame wider than the screen
(`R-DS-ZOOM`: Sky has no zoom), a Pokémon or form the ROM has no sprite for
(`R-DS-SPECIES`), what the export leaves out (`R-DS-LEFT`: an engine's
command with no DS operation, not on an item). In DS Mode the completion offers only what
exports, and the Wiki shows each word's DS badge.

### The DS Report

What the export would do with the film is told in the Workshop as you
write, without exporting: `ds_export::report` (the export with nothing
written, about a second) runs on a thread of the Script's a moment after
each change, in DS Mode or while the DS Report is open. Each of its notes
is on a line of the film, of a kind (bubble, item, pose, species, crowd,
camera, weather, decor, engine command…), with how much is lost:

- **changed** (a yellow diamond): played, with less or otherwise (a bubble
  as a box line, the nearest pose, a pan instead of a zoom);
- **left out** (an orange triangle): not played (a weather Sky lacks, an
  engine's step);
- **not possible** (a red cross): a word the DS has nothing for (`zoom`,
  `aura`), its way round given;
- and **added** (a green plus, no loss): a Pokémon SpriteCollab adds, put in
  the ROM.

The same note is told once: an engine's steps of one line make one note,
a word the DS lacks is not told again by its steps or its item, and a
word's own loss gives way to a note of its own on the line.

- **In the Script's margin** (DS Mode): the worst a line loses, a mark
  just left of the text; pointed at, each note and what the DS does
  instead. With DS Mode off and the DS Report open, the marks are faint.
- **The DS Report** (View › Add Panel › DS Report): the notes by kind, with
  how many; a click on one goes to its line.
- **The status** under the Script (DS Mode), in one line: "on DS: 92% as
  written, 12 changed, 3 left out, 4 new Pokémon added" (each line that
  plays counted once, by the worst it loses).

- **DS Preview** (a checkbox over the Scene): the film played as the DS
  would show it, from the same report: each line it leaves out (a zoom, a
  word it lacks) not played, each bubble said in the box; the lines
  stay where they are, so the Script and the Timeline still agree. Not
  shown (yet): the crowd's trim, the nearest poses, a pan instead of a
  frame wider than the screen, the still decor.

`scene_player export-ds` prints the same notes, a line each (`line 28: a
line in a bubble (changed); on DS: a line of Sky's box that closes by
itself`), and the Emulator's making log shows them.

Nothing is lost in silence, and no Pokémon becomes another:

- **A line said in a bubble** (`who (bubble[, face]): …`, `bubble`, `think`,
  `shout`) is a line of Sky's box, its face as the brackets say, closing by
  itself after the bubble's time (`message_SetWaitMode(frames, 0)`, as Sky's
  endings time theirs). One at a time: no two bubbles side by side. With
  the mega patch the box is see-through while it shows (below, "What the
  mega patch gives a film"), lighter than a line said.
  `chatter`: Sky's emotes over the crowd (!, ?, laughing, joy, sweat).
- **A Pokémon or form SpriteCollab adds** (numbered past Sky's 1,155: 2000 +
  its Pokédex number, variants from 5000) **is put in the ROM** when the data
  has its sheets (`data/extra/sprites`, `sprites.txt`, its faces in
  `data/extra/portraits`): a monster of the game's own, its name, its sprite
  and its portraits (below, "Pokémon of SpriteCollab's"). Without its sheets,
  or where putting it in fails, a form is drawn as its base species
  (`pichu_spiky` as Pichu), a Pokémon Sky lacks as a stand-in, Unown “?”, its
  name said in its lines (no portrait); told by the export, and by DS Mode
  (`R-DS-SPECIES`) when the data has no sheets. `patch_rom.py` refuses a
  species neither in the ROM's `monster.md` nor put in, instead of letting
  it alias.
- **A pose a species' Sky sprite lacks** (Nod, Sit, Rotate...): the nearest
  one every sprite has (as the film words' `nearest`: a hop, its sleep, its
  attack), told once a species and pose.
- **More than 21 at once** from a scene's start: the idle are left out first,
  then those only acting where they stand, then those moving, never one who
  speaks or is framed among a few; every order to them goes, but their
  lines are still said, without an actor (their name in the words, their
  portrait by set-portrait-monster with the mega patch), and the export
  names each one left out.

### Species in a scene

Sky loads each species a scene shows once, its whole ground sprite, as the
scene starts: about 930 KB of them with GroundSpriteRoom (below, on by
default), 704 KB without (tools/ds/LIMITS.md, "Species in a scene"). Sky's
own species take 3-80 KB (about 40 on average, so about 21 of them); those
SpriteCollab adds 57-77 KB (about 13). Past the room a sprite is drawn as a
magenta square; the export never lets that happen in silence
(`film_core/src/ds/room.rs`, `ds_export/src/writer/scene.rs`):

- **a scene split**: when a moment splits the scene so that the species
  before it and those from it each fit, it becomes two DS scenes there (the
  most even such split), a fade between, the second on the same place and
  view, who goes on put where they stood (standing), the hero and the
  partner in both;
- **else the least needed left out**: the species no line names first,
  then those only acting, moving, speaking, the fewest lines first (never
  the hero nor the partner), each Pokémon of them out of the scene, its
  lines said without it (its portrait alone, as above);
- **`--squares`** (`scene_player export-ds --squares`) keeps them all,
  those past the room as squares.

Each is a note of the DS Report ("Sprites' room": the species, their KB and
the room's, what was done). As you write, `R-DS-SPRITES` says it on the
scene's line, with how to keep them all: split the scene yourself, have some
leave in one scene and the others arrive in the next, or use fewer new
species. Each species' size is your ROM's (`data/extra/ds_ground_sizes.txt`,
written by `python tools/ds/ground_sizes.py <rom>`, which `watch.py` runs
once; SpriteCollab's added as `add_monsters.py` makes their sprites),
else a guess on the safe side (Sky's 56 KB; SpriteCollab's from their
sheets' cells, else 80 KB). `DW_PATCHES=-GroundSpriteRoom` counts Sky's
room alone.

## Items and riders

**An item the film shows** (`hold`, `give`, `drop`, `throw`, `eat`, `put
object <item>`, `trackpath` on an item) is an object of the scene's on DS,
as Sky's cutscenes show things: one of 28 objects of Sky's table no scene
of the story uses (`ds_export::sky::ITEM_SLOTS`, `tools/ds/add_items.py`),
its sprite made Sky's own icon of the item (a picture of the film's own:
that picture, brought to 16 colours). `export-ds` writes a line `//
ds-export item OBJECT_N<slot> item <id>` (`picture <file>`, the file
beside the export) and the object in the scene's layout; `patch_rom.py`
and the fast copy write the slot's sprite.

- held: at the holder's hands, drawn in front of him, given each of his
  moves at his pace;
- given, thrown: up, across, down into the other's hands (or where it
  lands): an arc in three steps, the script waiting for them;
- dropped: down to the ground; eaten: hidden when it goes (no bites);
- on a path: its object's routine (`def n for object`), straight legs
  between its points (the curve lost), looping if it loops; a second path
  of the same item is another object of the same icon, put where it starts.

**A rider** (`ride`, `carry`, `lift`, `boost`) is put on his mount, drawn in
front of it, and given each of its moves, the same path at the same pace,
turned as it goes, until he gets off. How far it goes, and what is lost
(the arcs, the seat's exact point, a swimmer's rising and sinking):
`tools/ds/LIMITS.md` ("Items and riders").

## Motion

What moves on DS moves as Sky's own scenes move their actors, one move
at a time (an actor given a new move while busy makes the script wait for
it, seen):

- `tremble`, `shiver`, `cry`, a strain (`boost`, `lift`): its pain looped
  and Sky's own shiver, a pixel right and back every two frames, eight
  times (half a second; Sky shakes its frightened ones so, in routines of
  their own, `m26a0615`), then the pain stays looped until `off`;
- `hurt`, a blow struck: knocked back the way he looks (from who struck),
  shaken three times, his pain;
- `jump`, `hop` on the spot, `laugh`, `high_five`: Sky's hop, up and down
  at its pace (`CORO_JUMP_…` rise 10 pixels at 2 a frame), 6 pixels at
  least; a jump to a place, getting off or out, a leap onto a mount: up,
  across in the air, down: the arc in three straight legs;
- `stagger`: his lost balance and a stumble, 4 pixels one way, 6 the
  other, 2 back;
- `vanish` and `appear` by a fade or a vision: a blink in three steps
  (`SetBlink`, as Sky fades its actors), then hidden or steady; by smoke: a
  pop under the cloud, as in the game. Who goes as a scene opens (put, then
  gone at once: a Gyarados put in the sea and diving) is hidden from the
  start, never seen on the first frames;
- `use`, `attack`: the move's own effect on the target, as a dungeon shows
  it (Thunderbolt's bolt, Ember's flame, Leaf Storm's leaves; at a place,
  its own as it strikes, on its user): Sky's scripts play the game's
  effects by the same numbers. Without the game's tables, its type's.
  What the move throws (Ember's flame, Water Gun's jet, Razor Leaf's
  leaves, Bubble's bubbles) first flies from the user to the target at the
  move's own speed (2, 3 or 6 pixels a frame), as in a dungeon; `moveshot`
  too. Approximated: a straight line (a lob's arc flies flat) and the
  effect drawn its first way (a dungeon turns it to where it goes);
  `&` moves still play one after another;
- `daytime`: Sky's tints (the screen multiplied by the evening's or the
  night's colour), one light to another through the day's, half the time
  each;
- `transition wipe` and `iris`: a fade (Sky's scenes go only to black or
  white, and its boss wipe).

A shake's, a blink's or a shot's flight time is taken off the film's next waits, so the
film keeps its length. How each was found: `tools/ds/LIMITS.md` ("Motion").

## Pokémon of SpriteCollab's

A film may cast a Pokémon of a later generation (`grookey`) or a form
(`pichu_spiky`) that SpriteCollab adds and the data has imported: on DS it
is itself. `export-ds` writes its sheets in SpriteBot's layout beside the
export (`x.exps.monster<species>/sprite/AnimData.xml`, `<Anim>-Anim.png`,
`<Anim>-Shadow.png`, `portrait/<Face>.png`: `spritecollab::export`) and a
line `// ds-export monster <species> <instead> <folder> <name>`; then
`patch_rom.py` (`tools/ds/add_monsters.py`, with skytemple_files):

- takes one of the monster list's 34 spare entries (537 to 551, 581 to
  599: never shown by the game, each with a name of its own), gives it the
  numbers of its base species or Pikachu's, and its name in every language;
- makes its sprite from the sheets as SkyTemple's sprite import does
  (`import_sheets`, `split_wan`), adds the three parts to
  `MONSTER/monster.bin`, `m_ground.bin` and `m_attack.bin`, its sizes in
  the game's table;
- puts each face in the portraits (`FONT/kaomado.kao`), so its lines show it;
- casts the film's actors of it as that monster.

Its poses are the ones its sheets have (each by its name: a pose they lack
plays the nearest, as for Sky's own). One that can't be put in (no spare
entry left, sheets SkyTemple can't read) is told and drawn as `<instead>`,
its base species or the stand-in. Only the species the film casts are put
in, so the ROM stays small. What it costs and how far it goes:
`tools/ds/LIMITS.md` ("Species the ROM lacks").

**A species of Sky's from the community's sheet.** Sky's `SetAnimation`
plays no group 8, 9 or 12 (Swing, Double, Rotate) nor the community's own
past 34, so `pikachu pose double` would play an attack. When a film poses a
Pokémon of Sky's with such an animation and SpriteCollab's clone
(`sources/spritecollab/sprite/<dex>/`, `DUNGEON_SPRITECOLLAB`) has it, the
export draws that Pokémon from the community's sheet in this film, nothing
to write (`film::ds::community_sheets`): its actors get the number
4000 + its Pokédex number, put in the ROM as above (`spritecollab::export_sheet`,
the data's faces of the species). Only what the film needs is kept
(walking, standing, the seven groups every sprite has, the poses it asks),
each in a group Sky plays: its own where it can, else a free one of 13 to
32 (Double in 13). The export's report says so (“drawn from the community's
sheet”); `check` no longer remarks the pose lost.


## A place of your own

A scene may be in a decor made with the Workshop (a `.decor`, built): the
export makes it a map of Sky's own. Beside `x.exps`, `export-ds` writes
`x.exps.decor<level>.lower.png` and `.upper.png` (8-bit indexed: index =
palette × 16 + colour, colour 0 clear, each tile of 8 pixels in one palette
of 16 colours, 16 palettes shared by both layers), `.walls.txt` (its walls,
a tile a character), and a line `// ds-export map LEVEL_DECOR_<level> ...`;
the decor is padded right and down to whole chunks (3 × 3 tiles, 24
pixels). `patch_rom.py` makes the game's files of them (`MAP_BG/dwmap0.bpc`,
`.bpl`, `.bma`, with skytemple_files), points a level no story scene plays
(`T00P04A`, then `T00P04A2`, `T00P03`, `T00P02`: four decors a film) at
them, and the scenes' `LEVEL_DECOR_<level>` becomes that level. Positions
are the decor's pixels, as in the film.

What is lost (`R-DS-LOSS` on the scene's line): the decor is still, its
animated tiles and changing colours as they first are; a tile of more
colours than its palette holds (a shadow, a blend) takes its palette's
nearest; the top screen is black (`--tall` should show the place there, a screen
above, when it is 384 pixels tall or more: not tried with a decor). Too many different tiles for
the DS (1024 a layer) and `patch_rom.py` stops, and says it.

## A core for the Emulator space

The Workshop's **Emulator** space runs DS games through a **libretro core**:
a small library that is the emulator itself (`emulator/`, a minimal libretro
frontend, loads it). No core comes with the Workshop; you choose and fetch
one yourself:

1. Go to libretro's build server, `https://buildbot.libretro.com/nightly/`,
   then your system (`windows/x86_64`, `linux/x86_64`, `apple/osx/...`),
   `latest/`.
2. Take `melonds_libretro` (`.dll.zip`, `.so.zip` or `.dylib.zip`), or
   `desmume_libretro`. melonDS is the one tried: it plays Explorers of Sky
   without BIOS or firmware files (it uses its own FreeBIOS and boots the
   game directly).
3. Unzip it anywhere of yours, and in the Emulator space click **Choose a
   Core…** (or start the Workshop with `WORKSHOP_LIBRETRO_CORE=<the file>`).
   It is remembered in the Workshop's settings
   (`%APPDATA%\dungeon_workshop\settings.txt`, `~/.config/dungeon_workshop/`
   elsewhere).

Both are GPL-licensed programs of their own; they are never bundled with or
committed to this project.

## Playing a film on DS

1. Open the film in the Film space.
2. In the Emulator space, click **Play This Film on DS**, or **From Scene
   n** to start at the scene the Script's cursor is in. The first time, it
   asks for your Explorers of Sky `.nds` (only read, never changed) and for
   armips (`SKYTEMPLE_ARMIPS_EXEC`), which SkyTemple's patch for more actors
   is assembled with; both are remembered.
3. It runs `python tools/ds/watch.py <film> --prepare` (Python 3 with
   `skytemple_files`): the export (`scene_player export-ds --partial`: what
   does not export is left out, and said), then the film put in a copy of
   the cached base, `target/ds/workshop_play.nds`. The Script's text is
   exported as it is now, saved or not.
4. The copy is loaded, the core's ready state over it (the New Game menu,
   waiting), the film's Pokémon written in its memory, and A pressed for
   New Game: the film starts at once. Then the keys are yours (X is A: it
   closes each line of dialogue).

The first click makes the base and the core's ready state (about 10 s, more
for each new Pokémon of SpriteCollab's); then a click takes about 3 s.

### The loop, in one command

    python tools/ds/watch.py <film> [--scene n] --headless

exports the film, puts it in the cached base, plays 20 s of it from the
ready state without a window (melonDS through the `emulator` program, else
py-desmume) and writes `target/ds/watch/sheet.png` (a shot every 30 frames);
about 6 to 9 s in all. Without `--headless`, the Workshop opens and plays it
in its Emulator space. `--frames`, `--every`, `--period` (A every n
frames), `--out` and `--rom` as its help says. Given an `.exps` (a script
written by hand, to try Sky's operations), it plays it as it is.

How the base and the ready state work (`tools/ds/ds_cache.py`):

- **The base** (`target/ds/cache/<rom hash>/base/base.nds`) is your ROM with
  what every film needs, done once: SkyTemple's ActorAndLevelLoader, 64
  spare actors, the new game's event playing 64 scene slots
  (`SCRIPT/T00P01/dwscen01...`) after a jump, the decor maps' files, and
  the Pokémon SpriteCollab adds that the films played so far cast (each
  sprite made once and kept). A film casting one more makes it again.
- **A film's copy** is the base with only the film's files written over, in
  place (its scenes in the last slots, the jump pointing at the first of
  them, its decors, the actor list): about 1.5 s. Nothing else of the
  cartridge moves.
- **The ready state** is taken once on the base, on the New Game menu,
  before the game reads the event; it plays any film's copy. The game read
  the actor list at power on, so the copy's `.pokes` says which species
  the film's Pokémon are, written in memory after the state is loaded.

The cache is made again when the ROM or these tools change. What it can't
hold (more than 64 scenes, very large scenes or decors) is refused, with
the size: `patch_rom.py --boot` has no such limit and still makes a ROM to
share: `python tools/ds/patch_rom.py <rom> <exps> --boot <out.nds>
--more-actors [--patch out.bps]`. Limits and measured times:
`tools/ds/LIMITS.md` ("The fast loop").

The copies, the cache, its savestates and screenshots are your game's:
never commit them (`target/` and the settings folder are out of the
repository).

## For SkyTemple

A film can go into a hack you make with SkyTemple, as an acting scene that
an event of yours plays. Nothing else of the story is touched.

1. Close the ROM in SkyTemple. If SkyTemple saves later, it writes its own
   copy over this change. `patch_rom.py` refuses to run while
   `skytemple.exe` is running; add `--even-if-open` if the ROM is closed.
2. Run:

       python tools/ds/patch_rom.py <your hack.nds> library/films/<film>.film --skytemple <LEVEL> <name>

   - `<LEVEL>` is the level whose scenes it joins, for example `D01P11A`
     or `LEVEL_D01P11A`. `-` means the place of the film's first scene,
     which is the safest choice: on another level the scene still shows
     its own place, but the camera keeps that level's size.
   - `<name>` follows SkyTemple's rule: 1 to 8 characters. A film with
     several scenes gets `name01`, `name02` and so on, so `name` is 6
     characters at most.
   - The ROM is written in place. A copy of it is kept first, as
     `<hack>.before_<name>_<time>.nds`.
3. The film is exported for what your ROM has. `patch_rom.py` reads the
   ROM's SkyTemple patches (`Patcher.is_applied`) and runs `scene_player
   export-ds` with `DW_SKYTEMPLE=1 DW_PATCHES=only:<those>`. The export
   goes to `target/ds/<film>.skytemple.exps` and leaves out:
   - the title card, because your event frames the scene;
   - GroundSpriteRoom: the scene's sprites must fit Sky's own 704 KB, so
     scenes are split or the least-needed species dropped, as told;
   - `[FACE:n]`, unless the ROM has ChangePortraitMidText;
   - `[BS]...[BR]`, unless the ROM has BoldText;
   - our special processes 64-67.

   It prints what is lost and which patches to tick in SkyTemple
   (Patches > ASM) to get some of it back; then run step 2 again. An
   `.exps` you give is checked against the ROM's patches by its
   `// ds-export patches` line, and refused if it needs more.
4. The film goes into the ROM as SkyTemple would add it:
   - `SCRIPT/<LEVEL>/<name>.ssa` and `.ssb`;
   - an entry in the level's `.lsd`;
   - its source in `<hack>.nds.skytemple/SCRIPT/<LEVEL>/`: `<name>.exps`,
     its source map `<name>.exps.sm`, and `<name>.ssb.sha256`.

   SkyTemple shows that `.exps` (our notes as comments, every placeholder
   resolved) as long as its hash matches the ROM's `.ssb`. Edit it in
   SkyTemple like any other script.
5. Its Pokémon get actors of their own in `BALANCE/actor_list.bin`
   (`NPC_DW_PIKACHU`, `NPC_DW_PIKACHU_2` for a second one), so none of
   the story's actors is changed. If the ROM lacks ActorAndLevelLoader,
   it is applied first; that needs armips (`SKYTEMPLE_ARMIPS_EXEC`;
   SkyTemple's own is
   `C:\Program Files\SkyTemple\_internal\skytemple_files\_resources\armips.exe`).
6. Open the ROM in SkyTemple and add the printed line where the film
   should play, in an event of yours:

       supervision_ExecuteActingSub(LEVEL_D01P11A, 'NAME', 0);

   The film ends on black and does not go back to the title, so after it
   your event fades in again (`screen_FadeIn(1, 30);`) and goes on.

Running it again with the same name writes over that scene. A scene of
that name that this tool did not add is never written over.

## Patches

The base is your ROM with the community's patches that help cutscenes,
all at once (the "mega patch"): `tools/ds/patches.toml` lists them, each
with its author, source, licence, what it gives, what it needs, whether it
is on, and whether the reference films still played with it;
`tools/ds/megapatch.py` applies them in the order of their needs.

- **SkyTemple's own** (GPL-3): ExtraSpace, FixMemorySoftlock (a sprite
  that does not fit is drawn as a default one instead of hanging),
  AntiSoftlock (A+B+X+Y frees a stuck scene), ChangePortraitMidText
  (`[FACE:x]` in a line), BoldText (`[BS]...[BR]`), ChangeTextSound
  (`[TS:x:y]`), DisplayScriptVariable (`[var:x:y]`), ExtractObjectTable,
  ExtractSPCode, ChooseStarter and SkipQuiz (after a film, no quiz).
- **Others'**: Chesyon's AlwaysAllowPortraitDefault (a missing emotion
  shows the Normal portrait) and his special process set-portrait-monster
  (a portrait of any Pokémon without an actor); Adex's special processes
  set_text_SE and set_textbox_transparency (GPL-3) and dynamic_actor;
  marius851000's FasterFlushMode4.
- **c-of-time**, one build per ROM (`tools/ds/cot_build.py`, no `make`:
  the ARM GNU toolchain called from Python), holding Chesyon's Kabuto
  Handler (an abort or fatal error is shown on screen, melonDS) and our
  GroundSpriteRoom (`tools/ds/cot/ground_sprite_room`, GPL-3): when Sky's
  own room for a scene's sprites is full, the next ones go to ground
  arena 1, about 226 KB more (LIMITS.md, "Species in a scene"); the
  export counts it in a scene's room ("Species in a scene", above).

The special processes' ids are told when the base is made (and kept in
`base.json`): a script calls one with `ProcessSpecial(id, a, b)`. With
the patches as they are: 64 set-portrait-monster (`species, emotion`), 65
set_text_SE (`sound, 0`), 66 set_textbox_transparency (`1` see-through,
`0` solid; it acts when the next box opens), 67 dynamic_actor (`species,
2 * n`). What each patch was seen doing: `tools/ds/LIMITS.md` ("The mega
patch").

`DW_PATCHES` changes the choice (`+Name` adds one that is off, `-Name`
takes one away, `only:A,B` keeps only those); the base is made again when
the choice or a patch changes. `python tools/ds/megapatch.py --list` shows
them all.

The patches without a stated licence (Adex's jam patches, marius851000's,
the Kabuto Handler) are never in the repository: `megapatch.py --fetch`
reads their source from GitHub (text files, through `gh api`) into
`target/ds/megapatch/community/`. To give your hack to others, the patch
holds only those that may be shared:

    python tools/ds/megapatch.py <rom> --out target/ds/megapatch/shared.nds --share --bps target/ds/megapatch/shared.bps

### What the mega patch gives a film

The export reads the same list and `DW_PATCHES` (`film_core/src/ds/patches.rs`)
and uses what the base has; without a patch, the film exports as before it.
Export for a base made with `--share` with `DW_SHARE=1`: what has no
licence is then left out, and told.

- **A face changing in a line**: a face between brackets in the words,
  `pikachu (happy): We won! [sad] But at what cost...`, changes there, in
  the same box (ChangePortraitMidText's `[FACE:n]`; a face the species
  lacks: its nearest, as for a line's). Without it: a box for each face,
  one after the other (told). Our engine changes the portrait there too.
- **Bold words**: `*words*` (the engine shows them in colour) are bold
  (BoldText's `[BS]...[BR]`); without it, as written.
- **A portrait without an actor**: one left out of a scene for Sky's room
  says his lines still, `message_EmptyActor` and his name in the words,
  his face shown by set-portrait-monster (`ProcessSpecial(64, species,
  face)`); without it, his name alone. (The narrator and a stand-in's lines
  are `message_EmptyActor` too: `message_ResetActor` put the hero's empty
  name, a glyph, before them.)
- **A line in a bubble**: the box see-through as it opens
  (`ProcessSpecial(66, 1, 0)`), solid again after (`66, 0, 0`).
- **`transform into` / `transform back`**: with dynamic_actor (your own
  base only: no licence to share it), one who transforms is cast as one of
  Sky's special actors (`EVENT_NPC01`-`04`, whose species Sky reads from
  `SPECIAL_ACTORS` as it loads them; four in a film at most), his species
  set before the scene loads him (`ProcessSpecial(67, species, 2n)`, `n`
  his field: 1 for `EVENT_NPC01`); under the white screen he is taken away
  (`Destroy`), his species set to the other's and loaded again in a layer
  of his own (`supervision_Acting`), where he stood, facing as he did.
  Back: his own species the same way. While transformed his lines are his
  own name and face (Sky would name and show him as the other), as the
  film has them. In a base for sharing he keeps his look, told.
- **The film's end**: a film played as a new game starts goes back to the
  title screen after its last scene (`PROCESS_SPECIAL_RETURN_TO_TITLE_SCREEN`,
  as a Workshop dungeon's end), no longer on into the quiz's opening words.

## A film that leads into its dungeon (a trial)

A dungeon of the Workshop (`.dungeon`) and the boss fight it ends with
(`.fight`) can follow the film on DS, in place of Beach Cave:

    scene_player export-ds games/<game>/dungeons/<name>.dungeon --out target/ds/<name>.json
    scene_player export-ds <film> --out target/ds/<film>.exps --partial
    python tools/ds/patch_rom.py <rom> target/ds/<film>.exps --boot target/ds/<name>.nds --dungeon target/ds/<name>.json

- `export-ds <file.dungeon>` writes the dungeon as the rules read it (JSON):
  its floors (Pokémon, levels, weights, items, tileset, song), the arena,
  what the boss says, and the team its `.game` names.
- `--dungeon`: a new game plays the film, makes the game's team (the
  `.game`'s `team:`, at the dungeon's `level:`) and goes into the dungeon.
  Its floors are Beach Cave's, renamed; at its end, the boss says its
  `boss_says` line in the film's last place, the fight is Beach Cave Pit
  (its arena, the boss and guards placed, the boss's life multiplied), and
  the boss says its `boss_falls` line after it. Then back to the title.
- `--boss`: straight into the fight, for a quick look (the film is `-` to
  play none).

`python tools/ds/boot_and_watch.py target/ds/<name>.nds` plays it from power
on. What is lost is in `tools/ds/LIMITS.md` ("Dungeons and boss fights"),
how Sky keeps its dungeons in `tools/ds/DUNGEONS.md`.

## Without a window

`emulator <core> <rom> [frames] [out.png] [--press A:90] [--every N]` runs a game with no
window and writes its last frame (both screens) as a PNG, with the core's
options listed: the quickest check that a core works. `--state-in <file>`
starts from a savestate (`--pokes <copy>.pokes` then writes a film's
actors in memory), `--state-out <file>` keeps the last frame's: what
`watch.py` plays with. The Python tools
(`tools/ds/boot_and_watch.py`, `record.py`) do the same with py-desmume and
make contact sheets and videos.

## The quality gate

`python tools/ds/gate.py <rom> [family...]` checks every word of the
language on the real game at once. For each family of the vocabulary
(`export-ds --table`: the core ones, the optional ones, the advanced
words), it takes each word's example from the Wiki (`workshop_wiki/wiki/*.txt`;
a line said, `option`, `{if}`, `{value}`, `seen()`, `#id` and `keep`, which
have no page, get a short one of the script's own), exports it with
`scene_player export-ds --partial`, makes the examples that export the
scenes of one film (the word said on black before each), patches it into a
copy of your ROM (`patch_rom.py --boot --more-actors`) and plays it from
power on in py-desmume, A pressed every 60 frames. It writes, under
`target/ds/gate/`:

- `<family>_sheet.png`: a contact sheet of both screens, a shot every 30
  frames (`--every N`), the frame above each (96 shots a sheet, then `_2`, `_3`...);
- `<family>.txt`: each word, whether it exported, and what the export left
  out or changed;
- `report.txt`: a line a family.

Give family names to run only those (`gate.py <rom> fights time`);
`--no-play` stops after the export and the patch (a minute for all). The
whole gate takes about twenty minutes. It needs a release build of
`scene_player`, Python 3 with `skytemple_files` and py-desmume, and armips
(`SKYTEMPLE_ARMIPS_EXEC`). Everything it writes is made from your game:
never commit it. What the sheets showed, family by family, is in
`tools/ds/LIMITS.md` ("The gate's sheets").
