# Making a film

A **film** is a series of **scenes**. You write it in plain English in `library/films/<name>.film`. `scene_player` (`target/debug/scene_player`, `cargo build -p scene_player`) reads it, checks it and plays it, without the game.

```bash
scene_player play picnic
```

## The workflow

| Command | What it does |
|---|---|
| `scene_player search krabby beach` | finds a Pokémon or a place |
| `scene_player place beach` | the spots of a place |
| `scene_player check <film> [films...] [--all]` | translates, checks, and plays the film in one go, without drawing: its length, then scene by scene the remarks, numbered, with their line, their moment and the fix. A remark is a flaw you can see on screen: someone speaking off screen or hidden by the box; the one being spoken to (whoever spoke just before) or named in the line, off screen for more than a second; a Pokémon that is K.O. or hidden and speaks; with `collisions on` only, a body inside the decor, two bodies on top of each other at rest, a blocked walk, someone treading on the spot or walking through the decor; a line gone before it could be read; a Pokémon that appears or vanishes on screen all of a sudden, with no fade, flash, smoke or vision to justify it (someone who blinks out as they fall, as in the game, or who is replaced by a picture at the same spot, gives none). `???:` and `umbreon?:` (not seen yet) give none, nor does someone being carried or riding on a back. Everything else is counted as details, which `--all` shows: a position adjusted, a variant turned where it is not painted, a large body cut off by the edge, the crowd in front of someone or on a fight's arena, whoever a shot leaves out of the picture, what reading the film notices (a point that has a name, a duration with no unit...), more of the same remark. Fails if there is a problem |
| `scene_player try <film> [moments] [--on who]` | the checking of `check`, then those moments (eight along the film if no moment is given) on a single contact sheet, each with its second and the line playing; `--on`: each one close up on them |
| `scene_player check <files> --no-play` | only reads them again, without playing them: faster, also for `.txt` scenes, but without the remarks about the picture |
| `scene_player check-game <game>` | a whole game checked without a window (a name: `games/<name>/<name>.game`, then `library`; or a `.game`): its file, each film it plays, each place, dungeon and fight; the names not found (film, place, entrance, dungeon, fight, resident, zone, item, Pokémon, chapter), with the nearest; the flags set and never read or read and never set; what it never reaches. Each problem as `file:line: message`, then how many. Fails if there is a problem |
| `scene_player timing <film> [40s] [50s]` | the film's time, without pictures: each line from its start to its end as the engine played it, its track, its thread, why it starts there; at a moment, what is playing then, who is moving and until when, the next line; between two moments, everything that plays there; `line 12`: that line, every time; `--why 12`: the chain that places it; `--no-play`: the plan without playing ("≥"); a recipe called is one line, from its start to its end (`--all`: each of its lines too); then the tasks the film names, each from its start to its end, its parent (a recipe's call shown as that call, `patrol(…)`), how it ended |
| `scene_player state <film> 32s` | that moment as text, without pictures: the view, the zoom, the line, the bars, and for everyone their position, their gaze, their pose, their line, their HP; the tasks the film names, their parent, their state (running, endless, ending, done, stopped) |
| `scene_player view <film> [--scene N] [--every S]` | plays without a window and writes a contact sheet of the whole film or of one scene to `target/films/<film>/sheet.png`, at screen size: the numbers are readable on it |
| `scene_player image <film> 32s line 90 scene 3 end` | without a window, those moments (in a single pass for seconds), one large picture each, in `target/films/<film>/image_<moment>.png` |
| `scene_player play <film> [--auto]` | opens the film in its window; a game: `play <name>.game` (`--new`, `--headless`: nobody at the keys, no window, what happens in order) |
| `scene_player analyze <film> [--json]` | what the language makes of the film, without playing it: each error with its line, its column and its fixes, then its plan (scenes, moments, recipes, values, marks, threads); `--json` for a program |
| `scene_player cast <film>` | scene by scene, who is in it: each by name, their lines, the beats where they act, then the whole film, the most present first; anyone on the `scene:` line or brought in without saying or doing anything is pointed out |
| `scene_player usages <word> [--max N]` | every line of the films and recipes that uses this word, `film:line` and its text, film by film (40 at most); none: the closest words |
| `scene_player rename <film> <old> <new> [--try]` | renames a character through the language's own reading: who speaks, the `scene:` line, the words that name them, `x = species`, never what is said nor the stories; refuses a name already taken, writes nothing if the language finds more errors in the result; `--try`: only says what it would do |
| `scene_player diff <film> [--from <rev>]` | what the engine gets from the film now against its git version (`HEAD`): each beat by its line, scene by scene, removed `-` and added `+`, then the count |
| `scene_player format [films]` | tidies up (two spaces per block, at most one blank line), like Ctrl+Shift+F in the Workshop |
| `scene_player ids <films>` | gives each line said that has none an id of its own, written last (`#k3f9`): its name whatever its words become, for translations; the ids there are kept |
| `scene_player ground <place>`, `grid <place>`, `illustrations [category]` | what the decor allows, a picture with its measurements (in `target/films/<place>/`), the game's pictures |
| `scene_player items [word]` | the objects for films, and their contact sheet in `target/films/items/sheet.png`: our own pictures, the game's decor pieces (`items chest`, `items 186`), the game's items (`items apple`) |
| `scene_player video <film>` | writes `target/films/<film>/<film>.mp4`, picture and sound (needs `ffmpeg`); it contains data from the ROM |
| `scene_player pack <film>` | makes a zip in `dist/`, to keep among friends: it contains data from the ROM |
| `scene_player properties [kind] [--json]` | the kinds of nodes and their properties, from the registry: type, unit, default, advised range, animatable |
| `scene_player schema --json` | the language for a program: each word and its forms, the engine commands, the grammar of values, the codes |
| `scene_player resources [kind] [--json]` | what a film can use (pictures, sounds, music, places, decors...), by the name it writes, with its size or its length |
| `scene_player server` | stays open for an agent: one JSON request per line, one answer per line ("For agents") |
| `scene_player help [command]` | all the commands, or the details of one |

`--json` on `check`, `analyze`, `state`, `timing`, `cast`, `usages`, `diff`: the same thing for a program, on one line ("For agents").

All these times are the ones you see, slow motion included: a moment given by `check` or `timing` is the same as in `image` and `state`.

In the window: `P` pauses, then `.` steps one frame; `Page Up` and `Page Down` go back and forward 10 seconds, `F3` and `F4` one scene, `Home` goes back to the start. The title bar shows the film's current moment.

**To debug**, as SkyTemple's script debugger does (`preview/src/debug.rs`):

| Key | `DUNGEON_FILM_DEBUG` | What it does |
|---|---|---|
| `F6` | `view` | draws over the scene each one (their box, their name in the film, their place in pixels; blue: the player, yellow: someone you can talk to, orange: an object), the tiles one cannot walk on (red), the walls (`wall`, orange) and the player's bounds (blue), the ways out (green, with their scene, listed at the top even when out of the picture), the place's entrances and the spots the film names (crosses); at the top, the scene and the film's line playing, with its text; at the bottom, the options |
| `F7` | `text` | lines are written at once: one press passes them |
| `F8` | `no_fade` | no more fades: the scene is always seen |
| `F9` | `floors` | in a dungeon, the next floor a moment after each arrival, up to the last (the boss stays); inside a dungeon, `F9` goes down at once |
| `Ctrl` + digit | `scene=3` | goes to the start of that scene (a new game, without the title screen) |

A place's upper layer is drawn (tree crowns, roofs, a cliff's top) as pieces, each sorted among the cast at the line where it meets the ground (the bottom of the solid tiles under it, a trunk; else its own bottom; a low one on nothing solid, a doormat, lies under everyone), instead of the whole layer under everyone painted again over who stands behind a solid tile of it; `DUNGEON_DECOR_PIECES=off`: the old way. A crown the data paints in the place's lower layer is not one of these pieces: drawn under everyone, as the game's data has it.

`DUNGEON_FILM_DEBUG` takes these words separated by commas (`all`: the first four) and also holds without a window: `DUNGEON_FILM_DEBUG=view scene_player image <film> 12s` gives the picture with the debug view (`try` and `view` too); `no_fade` makes the film shorter, its moments change.

**Errors at their line**: `check` (and `try`, `view`, `image`) tells each problem as a compiler does, `path:line:column: message`, the column that of the word in question, that word after it in “ ” when the message does not quote it; the remarks seen while playing, `path:line:column (12.5 s): …`. What goes wrong while playing with no known line (the engine stopping, a scene without an end) takes the film's line playing then (`_line`), and says after where the scene was. The JSON also gives `word`.

## A film

**The rules of the language** (its vocabulary, family by family: `film_core/src/vocabulary.rs`):

1. **Who acts comes first**, like a line said (`pikachu (happy): Hi!`): `pikachu walk to piplup`, `eevee jump`, `piplup emote joy`, `pikachu exit via left`. When nobody acts, the line starts with what happens: `music beach`, `wait 2s`, `frame pikachu piplup`, `transition fade`. One order only: a line written the word first (`walk pikachu to piplup`) is wrong (`E-ORDER`), its fix writing it who first (the Workshop and the language server apply it); the turns of a directed fight (`pikachu Thunder Shock krabby`) stay as they are. Which words are said of someone is read from their forms (a first part `who:pokemon`, `who:code`, a team of one) and from the plan, which writes some word first (`fight a vs b`, `wait`, `open`). The Workshop suggests and writes who first; typed `pikachu `, it offers what Pikachu can do.
2. **One word per idea**: its variants are options of the word.
3. **`off` only for a state that lasts**: sleep, the weather, the music, an emotion, a chase (`pikachu sleep off`, `music off`). An action with a verb of its own keeps it: `drop`, `close`, `vanish`.
4. **Plain English verbs**, an underscore only where nothing else will do (`shake_head`).
5. **The game's assets first**: the sprites' 35 animations, the emotes and their sounds (on by default), the moves' effects, the status icons, the weather's pictures. A drawing of one's own only where the game has nothing, always pixel-crisp.
6. **A film only stages**: it starts no dungeon, no journey, no save: that is the `.game`'s part.
7. **Each word's quality gate**: no remark, a picture looked at, a page in the Wiki whose example plays (CONTRIBUTING.md, "The quality gate of a word").

The words come in families: Structure, Speech, Presence, Formations, Movement, Turning, Body, Emotions, Camera, Screen, Sound, Effects, Objects, Fights, Time, Story; Dungeon, Guild and Fishing come with `uses dungeon`, `uses guild`, `uses fishing` (their words without it: a remark `R-USES`, its fix the `uses` line); the Advanced words (the engine's commands) are folded. A word of the old vocabulary is refused (`E-OLD-WORD`), with the form that says it now.

**Written for the DS**: a line `for ds` before the first scene says the film is to play in Explorers of Sky (`scene_player export-ds`, docs/DS.md), as a new game starts; `for ds scene`, in place of a scene of a game going on. Then what the DS can't play is told, by each word's DS status (`export-ds --table`): a word it has nothing for (`E-DS-WORD`, with how to write it another way: `fight` as blows of `attack`), a word that exports with a loss (`R-DS-LOSS`, what is lost, once a word), more than 21 Pokémon at once in a scene (`E-DS-ACTORS`, who the export leaves out), a place that is neither a map of Sky's nor a decor of yours (`E-DS-PLACE`; a decor exports as a map of its own, with a loss), the hero or the partner before the player chose them (`E-DS-HERO`, as a new game starts), a zoom or a frame wider than the screen (`R-DS-ZOOM`: Sky has no zoom), a Pokémon or form SpriteCollab adds whose sheets the data lacks (`R-DS-SPECIES`: a form drawn as its base species, a later Pokémon as a stand-in, Unown “?”; one with its sheets is put in the ROM, nothing told), what the export leaves out (`R-DS-LEFT`: an engine's command with no DS operation, `shadow`, `trackpath` on a Pokémon...; an item is shown, an object of the scene's). A line said in a bubble (a box line closing by itself) and a pose a species' Sky sprite lacks (the nearest every sprite has) are `R-DS-LOSS`; but where SpriteCollab's clone has that pose for the Pokémon (`pikachu pose double`: Sky's scripts play no Double), the export draws it in this film from the community's sheet instead, nothing to write, nothing told (docs/DS.md, "A species of Sky's from the community's sheet"). Without the line, nothing of it is said.

**The Story family**, the logic of a story told:

| Written | What it does |
|---|---|
| `option "Give an apple" if apples > 0 once` | in a `choice`: an answer offered only when its test holds, never again once taken (`once`); `option Leave` as before |
| `piplup: {if met: You again! \| Hello!}` | in a line said: the words the test chooses as the film plays (none after the `\|`: nothing) |
| `partner: I have {apples} apples, and {money} Poké.` | a value put in: a flag, a counter, the money the game gives the film; in a game also `{team}` (the team's name, Poképals till `name_team`), `{rank_name}`, `{team_size}` |
| `go moment the offer`, `go scene town` | on to another moment of the film, back or ahead (in another scene: that scene opens, set, then goes on from the moment), or another scene from its start; an unknown one is told |
| `if seen(the_offer) < 3` | how many times a moment (or a scene, by its place) was played: counted for the run of a film alone, kept by a game's story from one play to the next |
| `pikachu: Hello! \| fr: Bonjour ! #k3f9` | the line's id, written last, its own name whatever its words become, for those who translate it: `scene_player ids <film>` gives one to each line that has none, the ids there kept |


```text
# a comment
title: Snack time
pinchy = krabby

scene: beach piplup pinchy
music peace
piplup (happy): Hi!
pinchy: Hey!
piplup walk to pinchy
piplup hug pinchy
wait 2s

transition: white
scene: town
```

A **scene** is a place and what happens there. Its header says who is there from the start: `scene: beach piplup pinchy`. They are placed on their own, spread out and turned towards each other. Someone a line brings in or makes appear in the middle of the scene (`enter`, `appear`) is only there from that line on, even if named in the header. Someone brought by a vision or a memory leaves when it ends, in the white. Someone not named there comes in through a line that says so (`enter`, `put`, `appear`, a formation); otherwise `check` says so, and nothing in the scene hides inside a line further down. The objects the story always puts in this place, like the guild's totems, are placed on their own too. In a lived-in place (`resident` in its `.decor`, see `DECORS.md`), the word `residents` in the header also brings in the people who live there, each in their place: `scene: my_harbour pikachu residents`.

**A name of one's own.** `floe = prinplup` names one of them, before the first scene or anywhere after, in a scene or in a recipe (`buddy = who`: the one the call gave) (`ledger = piplup`, `bubbles = piplup2`: two of a species, the second numbered); the film calls him so everywhere, the recipes too (`floe lob grenade at 300 200`). A name of letters only is the one his lines show in the box (`Floe:`); one with a `_` or a figure (`slug_a = slugma`) shows the species.

The lines at the start of a scene that set it up (`put`, `zoom`, `frame`, `tint`, `music`, `crowd`, `pose`, `status`, `every`, `halo`) are played before the fade: you never see the decor empty. The light goes back to daytime at each scene.

Whoever speaks stays on screen: if they are out of frame, the camera glides to them. The music follows on by itself: a scene that keeps the same `music` lets it go on, another one fades the old one out during the fade and brings the new one in. A scene that says nothing about music, in a different place from the previous one, plays that place's own music, as the game plays it there (`library/place_songs.txt`); a built place plays the one its `music` line names (otherwise that of the first place of its `like`), a dungeon room plays its dungeon's; in the same place, whatever is playing goes on. All the music: `scene_player songs [word]`.

**Several languages**: a line can also be said in other languages, after it, each after a `|` and its code (two or three small letters): `pikachu (happy): Hello! | fr: Bonjour ! | es: ¡Hola!`. The film plays in the language `DUNGEON_FILM_LANGUAGE` names (`DUNGEON_FILM_LANGUAGE=fr scene_player play <film>`, and `check`, `image`... too), in English without it; a line that does not give that language is said in English. Each language has its own `{values}` and `[1s]`. A `|` followed by anything other than a code and `:` stays in the text.

**Transitions**, just before `scene:`: `white`, `wipe`, `cut`, `iris` (the circle closes on the last one who spoke). Otherwise, a fade to black. The `title:` shows on its own on black, before the first scene.

## What happens on its own, and how to turn it off

A film does many things without you writing them. Here they all are, with what to write to take control back. A switch can be written anywhere in the scene, holds until the end of that scene, and must be written again in the next one: every scene turns everything back on.

**On every line**

| What happens on its own | When | To turn it off |
|---|---|---|
| Acting from whoever speaks: a hop, an emotion bubble and a sound when their face changes (`joyous`, `surprised`, `angry`, `worried`...), a little hop on "?!", a shake of the head on "No..." | always | write the face you want: `pikachu: No.` acts nothing |
| The speaker and whoever spoke before turn towards each other | except one a line turned (`face`, `turn`, `look`, a recipe's aim) who has not moved since, and one riding or carried | `autoface off`; for just one: `pikachu holdgaze` |
| Everyone in the scene looks at whoever speaks | except one a line turned who has not moved since (a hop keeps it), and one riding or carried | `audience off`; for just one: `pikachu holdgaze` |
| The camera glides to whoever speaks if they are off screen, and stops there | in a moment (or a scene without moments) that frames nothing itself: a `frame`, `shot`, `camera`, `view` or `glide` written in a moment (or opening the scene) holds the view the whole moment, and `check` remarks who speaks out of it (`R-PLAY-VIEW`) | `keepspeaker off` |
| The speaker is on screen but under the box: the box moves to the top for their line, the camera does not move; it comes back down on the next line | always (except after `box top`, which keeps it at the top) | `box bottom` puts it back at the bottom for good |
| The reading time of each line | always | `pikachu (fast): ...`, `(slow)` |
| The names of Pokémon and items take their colour in the lines | always | cannot be turned off |

Listeners do not copy the speaker's emotion: `react on` does that, if you want it.

**On every scene**

| What happens on its own | When | To take it back |
|---|---|---|
| Those named by `scene:` and placed by nothing are spread out and turned towards each other | at the start | `a put x y`, `a face b` |
| A `put` in the middle of a scene brings someone in on foot from the nearest edge. The header of a scene (before its first action or `moment:`) places them, in any order with `weather rain`, `music`, `daytime`, `collisions`, `face`; `a put left facing b` turns a to b once all are put, whatever the order | mid-scene | `a appear spot smoke` (in a puff of smoke) |

| No collisions: everyone goes straight to where they are sent, through walls and through each other, and stands exactly where it is written; a crowd takes all the room it needs | always | `collisions on` in the scene; before the first `scene:`, for the whole film (see "Walls and ground: an option") |
| With `collisions on`: someone who lands on a wall or on someone else is put on the nearest free tile (and `check` says so) | with `collisions on` | choose another position (`scene_player ground`), or `collisions off` |
| With `collisions on`: those walking at the same time avoid each other | with `collisions on` | `spacing off` |
| The light, the grey and the weather go back to daytime | at the start | `daytime`, `daytime night stars`, `weather` in the scene |
| The music goes on if the scene keeps the same one, otherwise it fades from one to the other | at the start | `music x`, `music off fade 3s` |
| With `frame`, the view leaves room below for the dialogue box | on every framing | `boxroom off`, to write again after each `frame` |
| The scene opens on its first framing: a `frame` right after the lines that set the scene (its `moment:` before it, if any) is a cut made before the fade, not a glide | at the start | a line before it (`wait 1s`), then `frame` glides |
| A large body (Gyarados, Groudon) is measured so it fits in the framings | always | cannot be turned off |

**Fights** (`fight a vs b`, `fight directed`)

| What happens on its own | To take it back |
|---|---|
| The view frames the whole field once at the start, then stays still | `frame` before the fight; the fight reframes at the start |
| The recoil, the blinking, the numbers, "It's super effective!", a slow motion on a big hit, cheers from the allies on a critical hit, the fall of a K.O., the winner's joy | cannot be turned off; a hit written by hand (`a Thunder Shock b -30`) shows only what it says for the damage |
| Who is K.O. blinks and is carried off the field | `pikachu Thunderbolt lucario ko stays`: he lies where he fell, to speak lying there or get up after (`lucario stand_up`) |

**Characters**

| What happens on its own | To take it back |
|---|---|
| After `eevee evolve umbreon`, the line `eevee:` shows Umbreon's name and portrait | always write `eevee` for them |
| A variant painted facing front only (`views down` in its table) stays facing front | cannot be turned off: turning it shows its old picture, and `check` says so |
| `pikachu_pecheur` walks and turns every way, fishes facing any side, and keeps its side while its line is in the water; it sleeps facing front | `pikachu_pecheur reel` frees it (by hand: `pikachu_pecheur holdgaze off`); `pikachu_pecheur sleep off` wakes it up |

## What you can write

The words of a film, family by family (`film_core/src/vocabulary.rs`); each has its page in the Workshop's Wiki, with an example that plays, and its forms in the table "All the words" below.

| Family | Words |
|---|---|
| Structure | `title`, `scene:`, `moment:`, `transition fade\|white\|boss\|wipe\|iris [in\|out] [d]`, `banner chapter\|place\|dungeon text`, `define … end`, `repeat n … end`, `if … else … end`, `choice … option … end`, `set flag [value]`, `set flag off` |
| Speech | `who (face): text`, `who think (face): text`, `narrate [box\|screen\|sign]: text`, `box top\|bottom\|auto`, `who explain`, `who whisper other`, `who (bubble): text`, `who... chatter [n]` |
| Presence | `who put where [facing side]`, `spot name x y`, `who enter [from side] [to where]`, `who exit [via side]` (left, right, up, down; the nearest when none is said), `who appear [where] smoke\|fade\|flash\|vision`, `who vanish smoke\|fade\|flash`, `crowd species n area` |
| Formations | `form row\|column\|ring\|lineup who... [to where] [walk\|run]` |
| Movement | `who walk to where [slow\|brisk] [backward] [via a b...]`, `who run to where`, `who shift to\|by where`, `who jump [to where] [height h]`, `who hop [happy\|surprised\|angry] [times n]`, `who follow other`, `who chase other`, `who flee from other [to where]`, `who wander [area]` (each `off` to stop), `who ride on other [back\|head]`, `who ride moto [in]`, `who get_off [to where]`, `who drive to where\|off side [fast\|slow] [wheelie]`, `who wheelie [off]`, `who hide behind other\|thing\|where`, `who peek`, `who burrow [at where]`, `who pop_out [at where]` |
| Turning | `who face side\|other\|away [fast\|slow]`, `who look around\|left\|right\|up\|down`, `who nod [times n]`, `who shake_head` |
| Body | `who pose animation [once\|loop\|hold]`, `who sit`, `who lie_down`, `who stand_up`, `who bow`, `who dance`, `who twirl`, `who show_off`, `who withdraw`, `who shake_off`, `who rear_up`, `who hover`, `who flap`, `who swell`, `who sing`, `who yawn`, `who headbutt`, `who punch`, `who stomp`, `who tail_whip`, `who lick`, `who focus`, `who stagger` (each `[once\|loop\|hold]`), `who sleep`, `who eat [item]`, `who hurt [hard]`, `who tremble`, `who fall [over\|back\|trip]`, `who faint`, `who cower [from other]`, `who hug other`, `who comfort other`, `who cheer`, `who carry other`, `who put_down other [to where]`, `who shiver`, `who stretch`, `who celebrate`, `who push other [wins who]`, `who tug other`, `who tickle other`, `who chomp other`, `who high_five other`, `who boost other [to where]`, `who lift other` |
| Emotions | `who emote exclaim\|shock\|sweat\|joy\|laugh\|question\|notice\|anger\|munch [silent]`, `who react joy\|surprise\|anger\|fear\|doubt\|relief`, `who sigh`, `who laugh`, `who cry`, `who sulk` |
| Camera | `frame who... [where] [snap\|follows]`, `glide to where\|who [in d]`, `shake [soft\|hard]` |
| Screen | `flash [white\|colour]`, `memory … end` |
| Sound | `music track [fade d] [volume v]`, `music off [fade d]`, `sound name [on who] [loop]`, `sound name or other`, `jingle name` |
| Effects | `effect name on who\|at where\|from a to b`, `weather rain\|snow\|sand\|fog\|hail\|sun [heavy]`, `daytime morning\|day\|evening\|night [stars]`, `who status state\|stat up\|down` |
| Objects | `who hold item`, `who drop [where]`, `who give item to other`, `who throw item at other\|where`, `open thing`, `close thing`, `who shoulder bazooka`, `who aim at target\|off`, `who fire at target [miss]`, `who fire at x y`, `who arm grenade`, `who lob grenade at x y`, `go_off grenade`, `who cannon at target\|x y`, `who draw pistol`, `who shoot target [miss\|n]`, `who snipe target` |
| Fights | `fight who... vs who... [duel\|double\|relay] [boss] [level n]`, `who attack Move [at target]`, `who use [Move\|its move] [on target\|at x y]`, `who evolve [species]`, `who transform into other\|its next form\|back`, `who mega_evolve [x\|y\|back]`, `who join [team]` |
| Time | `wait d\|who\|all\|sound\|music`, `together … end`, `mark name`, `at name + d: …`, `pace slow\|brisk\|normal\|n`, `pace lines d\|off` |
| Story | `option "text" [if test] [once]`, `{if test: text \| other}`, `{value}`, `go moment name`, `go scene name`, `seen(name)`, `who: text #id`, `keep flag = value` |
| Dungeon (`uses dungeon`) | `stairs [where]`, `stairs take who...`, `trap kind [on who]`, `ambush who... on other`, `who shop item price...`, `who shop buy item`, `who steal item` |
| Guild (`uses guild`) | `job take\|done\|fail name`, `rank team rank`, `morning_call`, `dinner` |
| Fishing (`uses fishing`) | `who cast [at where]`, `bite [strong\|nibble]`, `who reel [catch what\|snap\|lose]`, `who release item` |

**Riding and carrying.** `pikachu ride on lapras` hops him onto its back: he goes where it goes, turns with it as it walks, rises and sinks with it (`a ride b`, the same). He sits as high as the mount's middle and a quarter of its span behind it, from the game's own points of its body (`points.txt`); `head`: on its head instead; `high 12`, `behind 6`: by hand. `pikachu get_off [to x y]` (or `dismount`) hops him down, beside it or there. `machamp carry pikachu` lifts pikachu over machamp's head (as high as its head's point), carried wherever it goes; `machamp put_down pikachu [to where]` hops him down before it. A mount sinks under a heavy rider, by the game's weights: 1 pixel under one a quarter of its weight, 2 at 0.6, 3 as heavy as it, back up when he gets off; a rider twice its weight or more is a remark of `check` (“snorlax is much heavier than pichu”). On DS, the rider climbs up but stays where he got on (`R-DS-LOSS`).

**The bazooka.** `pikachu shoulder bazooka` swings one onto his far shoulder (`library/images/bazooka.png`, the engine's `wield`): it points the way he faces and turns with him, his face seen in front of it; facing us, it lies across his shoulders behind his head; looking away, over his back. `pikachu aim at meowth` turns him to the target and brings the crosshair onto it, over its body, drawn over everyone: it drifts a few pixels, three clicks, then locks on, blinking white three times, with a beep; it follows the target if it moves. `pikachu aim off`: the crosshair blinks out. `pikachu fire at meowth`: he slides back a few pixels, a puff of Octazooka's ink-black smoke at the muzzle, the rocket flies straight to the target leaving a white puff behind (Metronome's cloud) and blows up on it (the game's big fireball, Egg Bomb's, a short flash, a soft shake, then Mud Bomb's grey smoke); the target is knocked back and sooty a moment; the crosshair goes. `pikachu fire at meowth miss`: the target hops aside at the last moment, the rocket flies on past and blows up behind it. `pikachu fire at 420 170`: no crosshair needed, he turns that way and the rocket flies to that point of the place and blows up where it lands (a volley of them: a rampage). Shoot sideways: the rocket is drawn level. On DS, none of them (`E-DS-WORD`).

**The grenade.** `pikachu arm grenade` puts one in his hands (`library/images/grenade.png`) and pulls the pin: a click, a little start. `pikachu lob grenade at 320 200` turns him to that point of the place and lobs it there in a high arc (an armed one, or one taken out then): it lands with a click, rolls on a few pixels the way it flew, beeps twice blinking red, and blows up as the bazooka's rocket does (Egg Bomb's fireball, a short flash, a soft shake, then Mud Bomb's grey smoke); the film goes on once it has. Written with `&`, several fly at once: `grenade2`, `grenade3`... are more of them, each called by its own word while it is on the stage. `go_off grenade` blows one up where it is, in someone's hands too. `pikachu throw grenade at 320 200` only throws it there: it lies where it lands until it goes off. In a directed fight, `piplup Grenade zubat -40` is a move of his own (`grenade_move`): the pin pulled, the grenade thrown at the target's feet, the blast, the target sooty a moment, the blow landed by the fight. Who is near is made sooty by the film itself (`meowth colour 110 110 110 0`). On DS, none of them (`E-DS-WORD`).

**Vehicles.** `pikachu ride moto` hops him onto a picture of ours drawn pointing right (`library/images/moto.png`; one of the scene, or brought beside him, fading in): it stands under him on the ground (the engine's `vehicle`), he sits on its seat, his standing picture held (his idle moves too much up there), with no shadow of his own. How high he sits and how far ahead of him the picture stands are read from its size and his body (a seat at two fifths of its height, its middle a tenth of its length ahead); `seat 9`, `ahead 4`: by hand. It turns over when he faces left; facing us or away, it stays on the side it was. A tank (`pikachu ride tank`, or any vehicle with `in`) has him in its turret: drawn in front of him, only his top half shows. Whoever rides one never steps: wherever he goes (`walk`, `run`, a path), he slides there. `pikachu drive to 400 210` (`to meowth`: he stops before him; `fast`, `slow`, `in 2s`) turns him that way, the engine's roar (`vroom`, ours, else the game's `jolt`), a shake of a pixel and crisp grey dust puffing out behind as he goes; `wheelie` on its back wheel all the way. `pikachu wheelie`: it rears 25° about its back wheel, he leans back 15° and sits a little higher, the way he faces; `pikachu wheelie off`: down again, a puff of dust. `pikachu drive off right` (or `left`) takes him out of the picture by that side, as `walk to offright` does, and he is gone with his vehicle: no one left out there. `pikachu get_off [to x y]` hops him down beside it (or there); it stays where it is. `pikachu cannon at meowth` (`at 180 230`): from his tank, the tank rocks back, a puff of crisp black smoke at the muzzle, the shell (`rocket`) flies from the cannon's end and blows up as the bazooka's rocket (Egg Bomb's fireball, a flash, a soft shake, Mud Bomb's smoke), the target knocked back and sooty. On DS, `ride` and `get_off` climb up and down (`R-DS-LOSS`), the vehicle not shown; `drive`, `wheelie`, `cannon` none (`E-DS-WORD`).

**Guns.** `pikachu draw pistol` puts one in his hands (`library/images/pistol.png`, held by his side, pointing the way he faces): a click, a little start. `pikachu shoot meowth`: turned to him, the gun's crack (`pistol_shot`, ours, else `jolt`), a burst of crisp yellow sparks and white zaps at the muzzle, a bullet (brass, `shell_casing`) flies to him in a few frames, a streak of sparks behind, and he flinches; `miss`: he hops aside as it streaks past, shocked; `pikachu shoot meowth 3`: a burst of three. `pikachu shoulder sniper` swings the rifle onto his shoulder as the bazooka (`library/images/sniper.png`); `pikachu snipe meowth`: the scope's reticle drifts onto him, slower and wider than the bazooka's, settles on his middle with a click, a held breath, one sharp crack (`sniper_shot`, ours, else `jolt`), a white flash of two frames, the muzzle's sparks, a jolt back, the bullet across the whole way, and he faints. On DS, none of them (`E-DS-WORD`).

**Swimming.** `lapras swim` puts him in the water where he is: a third of his body under it, the water's line waving on him a pixel, a little bob, rings about him. `lapras swim to 450 90 [slow|fast] [in 3s]` turns him there and swims him straight across (the water is ground no one walks on: he goes as those who fly), rings in his wake and where he stops. Standing on the ground (the sand of a beach), he first walks to the water's edge on his way there, jumps in with a splash, then swims; with `&`, all of it beside the film. `lapras swim from 820 120 to 400 130` brings him in from there. `lapras dive [at where]` (or `plunge`): a little jump, a splash, down through the water and gone, bubbles; `lapras surface [at where]` comes up again with a splash. `lapras get_out [to where]` hops him onto the shore (the nearest free ground, beside him if not told), walking again. Who rides him sinks with him. On DS he is drawn whole on the water, dives and surfaces at once (`R-DS-LOSS`).

**Flying.** `pidgey fly [height 30]` (or `take_off`) lifts him off the ground (24 pixels, wings heard) and he bobs there, his shadow on the ground under him, smaller the higher he is; at the head of a scene he is up there before it shows. `pidgey fly to 90 330 [in 2s]` flies him straight there, over the walls. `pidgey land [at where]` brings him down with his landing, walking again. Who rides him goes up with him.

**By nature.** Each species goes about as the game's tables say, with no word to write: a hovering kind bobs a little and goes straight over everything; a ghost goes through walls, seen through while in one; a kind of the water put where no one walks (the water) is put there exactly and is in it, out of it on the shore (on land it walks round the water as anyone: `swim` takes it across). A place's lava is ground no one walks on, as its walls: a kind of the lava is not told apart. `swim`, `fly` and `land` come after and win; `lapras walk`, alone (at the head of the scene, or later), keeps one on its feet.

**Room by the shadows.** The game's tables give each species a shadow, small, middling or big: the film tells the engine how wide each stands on the ground by it (`footing`, 16, 24 or 40 pixels). Those a scene opens with stand side by side 44 pixels apart, more between big ones; placed beside someone, in a formation, on free ground, two keep apart by their shadows (never much closer than their bodies ask); a crowd of big ones stands in a wider ring or flock. Small ones keep their usual room: no one is pushed further apart than before but the big.

**A move out of a fight.** `piplup use Bubble on pikachu`, `pikachu use Protect`, `pikachu use Thunderbolt at 350 170`: the move by its name, as the game shows it (his own animation, its effects and its sound), turned to the one or the point it is used on; no one knocked back nor hurt, nothing missed (that is `attack`). No move, or `its move` (`pikachu use`, `piplup use its move on pikachu`): one his kind learns by his level (the game's `learnset`; his fight's level, else 30), of his own type and hitting if it can, the last learnt of them. A move his kind never learns, by level nor by a machine (`pikachu use Hydro Pump`), here as in a directed fight, is a remark of `check` and plays all the same. Only moves: `a uses Oran Berry`, in a directed fight, is another word. On DS, as `attack` (`R-DS-LOSS`).

**A move of one's own, in a directed fight.** A turn whose move is not one of the game's but a recipe named after it, `<move>_move who target` (a move of one to three words, `Egg Grenade` → `egg_grenade_move`), plays that recipe in place of the move's animation: `piplup Grenade zubat -40` (the library's `grenade_move`). The fight does the rest as for any move: "Piplup used Grenade!" in the log, then, once the recipe has played, the blow lands (the knock-back, the number, "It's not very effective...", the K.O.), with what the turn says (`-40`, `crit`, `ko`, `misses`). It hits as Egg Bomb does (Normal: its type, and its power when the turn says no damage). The recipe is given who and the first target, or who alone if it asks for no more; a move of the game by that name stays the game's.

**Between two blows, in a directed fight.** Each line of `fight directed … end` is a turn (`pikachu Thunderbolt murkrow -30 crit`), one of the fight's own (`wait 1s`, `slowmo 2s`, `change a b`, `hp a 50`...), a line said (`pikachu (pain): Ow!`), or any ordinary line of the film that is not a blow, played there between the blows, the fight waiting for it: `ditto transform into lucario`, `lucario emote question`, `pikachu hop`, `sound thunder`, `particles sparks @ 300 200 10`, `wait 1s`. A line that reads as a blow (a fighter, then a move of the game or of one's own) is always a blow. A blow's end says how it went: `-30`, `crit`, `misses`, `protect`, `ko`, `ko stays` (felled, he lies there instead of being carried off), `slow`, `slowmo 1s`, `intercepts piplup`.

**Transforming.** `ditto transform into pikachu` (someone of the scene, or a species that is not there: `into charizard`): the evolution's light (slowed, the silhouette growing and shrinking, a flash, sparks), and he looks like the other; no sentence, and he stays himself: his name and his lines; his portrait is the other's, as his picture is (the engine's `mimic`, where `disguise` would rename him). `ditto transform back`: the same light, himself again, his own portrait. A new scene opens on everyone in their own form: transformed or mega evolved, they are themselves again, picture and portrait. On DS, with the mega patch's dynamic_actor (your own base: no licence to share it), he becomes the other under the white screen, his lines his own name and face; else, and in a base for sharing, the shine and the white screen only: he keeps his look (`R-DS-LOSS`).

**Mega evolving.** `lucario mega_evolve` (`charizard mega_evolve x`, `mewtwo mega_evolve y`): in about two seconds, at the film's pace and the view still, his stone glints (a few gold sparks), two rainbow strands wind round him from his feet to his head (`particles strands`, sharp pixels, darker behind him), his body turns white in three steps, a white flash of four frames, a burst of the rainbow, and he is his mega form, its colours back in three steps, its cry. He stays himself: his name and his lines his own, his mega form's picture and portraits. `lucario mega_evolve back`: a few strands, white, a flash of three frames, himself again. The forms are SpriteCollab's (`scene_player search mega`): `<species>_mega`, `_mega_x`, `_mega_y`; one with no sprite in the data (many have a portrait only, Charizard's Y among them) plays as the other if there is one, remarked; a kind with no mega form, or none drawn, is remarked and left out. On DS, impossible: Sky's scripts have no particles of their own nor another kind's portraits under one's own name (`E-DS-WORD`; `transform into` comes closest).

**Family and types.** `pichu evolve`, no species: the next form of its family, as the game's tables say (the first that evolves from it: `eevee evolve` is Vaporeon); `pichu evolve charmander`, not of its family, is a remark of `check`, played all the same. `ditto transform into its next form`: the same, as a look. `aura on charmander` (never by itself; `aura off charmander`): an ambience of its type, in sharp pixels, no glow nor veil: a fire kind's few cinders about its body; a spark off an electric kind when angry (an `angry` or `shouting` line, `emote anger`, `hop angry`); a drop off a water kind when scared (a `worried` line, `emote sweat`, `react fear`); leaves off a grass kind dancing (`pose spin`). A kind of none of these types: remarked. On DS, nothing shows (`R-DS-LOSS`).

**Gestures, and what a sprite lacks.** `who pose name` plays the sprite's animations by a clear name (`sit`, `lie`, `look_up`, `proud`, `stagger`, `cringe`, `faint`, `nod`, `breathe`, `spin`…: `POSES` in `film_acting/src/lib.rs`). The film knows which animations each species' sprite really has (`sprites.txt`): one it lacks plays the nearest it has (`sit`: lying, else asleep; `cringe`: pain, else hurt; `proud`: a hop…), and where none is near, `check` remarks it (“lapras has no Float animation: he stays standing”). The gestures most used have a word of their own, the pose of that name (`who sit`, `who lie_down`, `who stand_up`, `who bow`, `who dance`, `who twirl`, `who show_off`, `who withdraw`, `who shake_off`, `who rear_up`, `who hover`, `who flap`, `who swell`, `who sing`, `who yawn`, `who headbutt`, `who punch`, `who stomp`, `who tail_whip`, `who lick`, `who focus`, `who stagger`), each with its nearest for the sprites that lack it (`bow`: a nod; `dance`: a twirl, a spin, a hop; `withdraw`: a cringe; `hover`: floating...), so that none stays standing. Past Sky's groups, the PMDCollab community's own animations (Dance, Appeal, Withdraw, Hover, Punch, TailWhip...: `assets::tables::ANIMATION_GROUPS` from 60) are imported by their name, each kept, and played by `pose` (`wave`, `appeal`, `kick`, `bite`, `slam`, `tiptoe`, `knocked_out`, `dig_in`...). The gestures the game has no animation for are recipes (`film/recipes/gestures.film`): `who laugh` (its laugh balloon, little hops), `who cry` (pain, sweat, shaking), `who sulk` (back turned, a sigh), `who shiver`, `who stretch`, `who celebrate` (a spin, happy hops, its proud pose).

**Faces a species lacks.** The film knows which faces each species' portraits really have (`portraits/<species>_<face>.png`). A line asking one it lacks shows the nearest it has (`joyous`: happy; `crying`, `teary_eyed`: each other, else sad; `shouting`: angry; `surprised`: stunned; `dizzy`: pain…), else its normal face, and `check` remarks it (“lapras has no crying portrait: normal instead”). `special_one` to `special_four` are the faces of their own a few species have (SpriteCollab's Special0 to Special3): the Resources show which.

**A face changing in a line.** A face between brackets in the words changes there, the words going on in the same box: `pikachu (happy): We won! [sad] But at what cost...` (a face the species lacks: its nearest, as above; the narrator's lines have none, the mark taken out). On DS the same, with the mega patch (`[FACE:n]`); without it, a box for each face.

**Who is drawn over whom.** Who stands lower on the screen hides who stands higher: the feet sort, never the height. Each is on a plane: `pidgey plane sky` (over everyone and over the decor's top), `scene` (among the others, by default), `ground` (lying under everyone); `layer a over|under|normal` is the older word. `prop a z` is for the interface and the pictures of a film's own (over the box...), not to sort the cast: use a plane, a rank or the feet. A picture of the film's own put at a point of the scene (`node crate image library/images/crate.png 300 215`) is sorted among the cast by its feet, the bottom of the picture, as a thing; told a z (`prop crate z 120`), or put at no point, it is the interface's, at that rank. Whoever is attached to someone, carried, held, shouldered, riding on a back or under him as his vehicle is drawn with him, at his feet, by a rank: `moto attach pikachu 0 4 under` (behind him: `behind`, `under`), `inside` (between his back and his front part), `front` (by default), `over` (over him and what is in front of him: a hat, a rotor), `around` (its back behind him, its front in front: a turret). Of the same rank, the one attached later is in front. The group takes his depth, his `z` and his layer. **Front parts**: a picture may have a front part, drawn again over what is inside it: `<name>_front.png` beside `<name>.png` in `library/images` (its size, only the front drawn in it: a cockpit's hull, a turret's armour), or a row of `library/tables/fronts.txt` (`<prop number or picture name> <row>`: from that row of its picture down, it is its front; the game's chest has one). `pachirisu attach helicopter 12 -9 inside` seats him in it, `put object bazooka in chest` hides it in it until it rises; a vehicle with `in` (a tank) is around its driver. Without a front part, inside is in front. **Rising.** To go up in the air, change the height, not the feet: `bazooka rise 22 0.8s`, `pidgey shift to 160 180 high 60 in 1s` (it slides there rising to 60 over the ground, its shadow on the ground), `pidgey fly`. `put object bazooka in chest` puts it where the chest stands, drawn inside it, to come out of it with `rise`. `check` remarks one sliding more than 16 pixels up the screen on the ground (`R-PLAY-CLIMBS`): it is drawn as standing further back, behind the rest and the decor; a fighter while a fight is on is not (a blow's step back and its coming back are the fight's). Smoke, dust, strands and rings are drawn among the cast at their source's feet (`particles smoke @ 400 210 40` is behind whoever stands lower); sparks, fireworks and the like stay over everyone. `check` remarks one who speaks more than half hidden by the decor's top or by what stands in front of them (`R-PLAY-HIDDEN`). On DS, ranks are lost (`R-DS-LOSS`): Sky sorts by the feet only.

**Hiding.** `pikachu hide behind snorlax` (or behind a thing of the scene, `behind chest`, or behind the place's own, `behind 300 140`) walks him just behind it, a little higher up the screen: who stands lower is drawn over him, and a place's upper layer (a roof, foliage) covers whoever stands behind it. He turns to us and crouches (his Cringe, else the nearest his sprite has); `pikachu peek`: up, a look one way and the other, crouched again; `pikachu hide off`: up again. `diglett burrow [at where]` digs in (walking there first): he trembles, clods of earth are flung, sharp, and the ground's line cuts him step by step until he is gone; `diglett pop_out [at where]` brings him up again, there if told, with a hop. On DS, he is hidden and shown at once (`R-DS-LOSS`).

**Several conversations at once.** `pikachu (bubble, happy): The sea is calm.` says the line in a bubble over him, following him, as long as it takes to read, and the film waits for it as for a line; the box stays free. With `beside … end`, two skits or more play in the same shot, each in its bubbles (they push apart, never over one another):
```
beside
  munchlax (bubble): Did you eat?
  chimchar (bubble): Not yet!
end
pikachu (bubble): The sea is calm.
piplup (bubble, surprised): Too calm...
```
`bidoofs chatter [n]` (a crowd, or several: `a b c chatter`): short bubbles here and there among them by chance (“!”, “...”, “Really?”…), 6 if not told; the film waits for the last, unless `&`. On DS, Sky has no bubbles: nothing is shown, the time is kept (`R-DS-LOSS`). `*who` forms now take a crowd's name too (`bidoofs`).

**Contacts.** Two bodies that meet, each placed as they stand: `pikachu push munchlax` (sumo: they lock, strain and tremble, then one throws the other back and he falls; the heavier wins, by the game's weights, else the one who pushes; `wins pikachu` says who), `who tug other` (pulls him along, walking back), `who tickle other` (he laughs and wriggles), `who chomp other` (a bite: a snap of the head, the other hurt), `who high_five other`, `who boost other [to where]` (a leg up: the other climbs on his head, as `ride`, and springs off there or before him), `who lift other` (over his head with an effort, as `carry`; `put_down` sets him down). Recipes of `film/recipes/contact.film`, but `push`, which picks who wins. `bite` stays the fishing's.

The **advanced words**, folded in the Workshop, are the engine's own commands (`layer`, `tint`, `zoom`, `node`, `prop`, `attach`, `timer`, `every`, `while`, `random`, `tempo`, `halo`...: `engine/docs/COMMANDS.md`), and the lines of a place's scene the game makes (`player`, `dialogue`, `explore`, `game`, `way`).

**The nodes' properties** (`prop who property value`):

<!-- properties: written by film/src/tests/docs.rs, from engine/src/props/ -->
| Property | Type | Unit | Default | Advised | Animates | Kinds | What it is |
|---|---|---|---|---|---|---|---|
| `position` | point | px | `0 0` |  | yes | all | where it is (a body: its feet), in pixels of the scene |
| `x` | number | px | `0` |  | yes | all | its position, from left to right |
| `y` | number | px | `0` |  | yes | all | its position, from top to bottom |
| `angle` | number | deg, turn | `0` |  | yes | all | turned by so many degrees, around its pivot (clockwise) |
| `scale` | number | x, % | `1` | 0.05 to 8 | yes | all | its size (1: its own), in width and height |
| `scale_x` | number | x, % | `1` | 0.05 to 8 | yes | all | its size in width |
| `scale_y` | number | x, % | `1` | 0.05 to 8 | yes | all | its size in height |
| `skew_x` | number | deg, turn | `0` | -80 to 80 | yes | all | slanted by so many degrees, sideways |
| `skew_y` | number | deg, turn | `0` | -80 to 80 | yes | all | slanted by so many degrees, up and down |
| `pivot` | point | px | `0 0` |  | yes | all | the point it turns and grows around, from its position |
| `flip_x` | yes/no |  | `off` |  | no | all | flipped from left to right |
| `flip_y` | yes/no |  | `off` |  | no | all | flipped upside down |
| `opacity` | number | 0..1, % | `1` | 0 to 1 | yes | all | how much of it shows (1: all, 0: nothing) |
| `tint` | colour |  | `#ffffff` |  | yes | all | the colour multiplying its own (white: its own, black: a silhouette) |
| `add` | colour |  | `#000000` |  | yes | all | the colour added to its own (black: nothing), a flash |
| `fill` | colour |  | `none` |  | yes | all | painted all in one colour, its shape kept (none: no) |
| `blend` | choice: normal, add, multiply, screen, overlay, lighten, darken, difference |  | `normal` |  | no | all | how it blends with what is under it |
| `smooth` | yes/no |  | `off` |  | no | body, thing, picture | turned or grown, smoothed (bilinear) rather than in sharp pixels |
| `z` | number |  | `none` |  | yes | all | its rank, in front of those of smaller z (none: as its kind, bodies by their feet; the “z ranks” table) |
| `visible` | yes/no |  | `on` |  | no | all | whether it shows |
| `height` | number | px | `0` | -64 to 400 | yes | body, thing | so many pixels above the ground |
| `sink` | number | px | `0` | 0 to 64 | yes | body, thing | sunk so deep in water (or sand), the part below hidden |
| `depth` | number | px | `0` |  | yes | body, thing | drawn as if it were so much lower, among the others |
| `slowmo` | number | x, % | `1` | 0.05 to 8 | yes | body, thing | its own time (1: the scene's, 0.3: slowed down) |
| `animspeed` | number | x, % | `1` | 0.05 to 8 | yes | body, thing | the speed of its frames (1: their own) |
| `shadow` | yes/no |  | `on` |  | no | body, thing | whether it has its shadow |
| `facing` | choice: down, downright, right, upright, up, upleft, left, downleft |  | `down` |  | no | body, thing | where it looks, one of the eight directions |
| `radius` | number | px | `40` | 1 to 400 | yes | halo | its width, from the middle to the edge |
| `colour` | colour |  | `#ffffff` |  | yes | halo, emitter | its colour (a body: tint) |
| `rate` | number | /s | `4` | 0.1 to 60 | no | emitter | so many particles a second |
| `outline` | colour |  | `none` |  | yes | body, thing, picture | an outline of this colour around its shape (none: no) |
| `outline_size` | number | px | `1` | 0.5 to 8 | yes | body, thing, picture | the outline's width, in pixels of the scene |
| `glow` | colour |  | `none` |  | yes | body, thing, picture | a glow of this colour around it, in three sharp bands (none: no) |
| `glow_size` | number | px | `3` | 1 to 16 | yes | body, thing, picture | the glow's width, in pixels of the scene |
| `drop_shadow` | colour |  | `none` |  | yes | body, thing, picture | a shadow of its shape, of this colour, offset (none: no) |
| `shadow_offset` | point | px | `2 2` |  | yes | body, thing, picture | how far the drop shadow is offset, in pixels of the scene |
| `dissolve` | number | 0..1, % | `0` | 0 to 1 | yes | body, thing, picture | the share of its pixels gone (0: none, 1: all), drawn by its seed |
| `seed` | number |  | `0` |  | no | body, thing, picture | the seed of its dissolve: same seed, same pixels |
| `wave` | number | px | `0` | -16 to 16 | yes | body, thing, picture | its lines wave by so many pixels of its picture, sideways (0: no) |
| `wave_length` | number | px | `16` | 1 to 256 | yes | body, thing, picture | one wave every so many lines of its picture |
| `wave_speed` | number | /s | `1` | -20 to 20 | yes | body, thing, picture | so many waves a second (0: still) |
| `swap_from` | colour |  | `none` |  | yes | body, thing, picture | a colour of its picture, changed into swap_to (none: no) |
| `swap_to` | colour |  | `none` |  | yes | body, thing, picture | the colour swap_from takes |
| `flash` | colour |  | `none` |  | yes | body, thing, picture | it turns to this colour, by flash_amount (none: no); a silhouette: fill |
| `flash_amount` | number | 0..1, % | `1` | 0 to 1 | yes | body, thing, picture | how far it turns to the flash's colour (1: all) |
<!-- end of properties -->

**The z ranks**, from the back to the front:

<!-- z ranks: written by film/src/tests/docs.rs, from engine/src/stage/layers.rs -->
| z | What is drawn |
|---|---|
| -30 | the place |
| -20 | the top of the place (roofs, trees) |
| -10 | the light on the place |
| 0 | bodies and things, by their feet (on the ground -1, among 0, over 1) |
| 10 | fishing lines |
| 20 | what moves throw |
| 30 | statuses |
| 40 | emotes and effects |
| 50 | the light on bodies |
| 60 | a thing shown large |
| 70 | a picture in place of the scene (shot) |
| 80 | a dungeon's name |
| 90 | the weather |
| 100 | the spotlight, the lights |
| 110 | halos |
| 120 | pictures (node … picture) told a z, or at no point; the others among the bodies, by their feet |
| 130 | lightning bolts |
| 140 | ripples |
| 150 | particles over everyone (smoke, dust, strands, rings: among the bodies, at their source's feet) |
| 160 | health bars |
| 170 | words rising |
| 180 | bubbles |
| 190 | film bands |
| 200 | the digits of blows |
| 210 | the screen without colours |
| 220 | the fade |
| 230 | the wipe |
| 240 | the credits |
| 250 | the caption |
| 260 | words kept on screen |
| 270 | a fight's log |
| 280 | gauges |
| 290 | a dungeon's map |
| 300 | the dialogue box and its choices |
<!-- end of z ranks -->

**How long the engine's commands last:**

<!-- engine times: written by film/src/tests/docs.rs -->
| Command | Time |
|---|---|
| `vanish` | lasts |
| `opacity` | lasts |
| `jump` | lasts |
| `go` | lasts |
| `hop` | lasts |
| `spin` | lasts |
| `fall` | lasts |
| `step` | until |
| `walkto` | until |
| `rise` | lasts |
| `approach` | lasts |
| `runto` | until |
<!-- end of engine times -->

**A word of the old vocabulary** (`fadein`, `turn`, `camera`, `gathering`...) is wrong (`E-OLD-WORD`): `check` says the form that replaces it, and writes the line again when it can (`fadein 30`: `transition fade in 30`; `turn pikachu left`: `pikachu face left`). The table of them is `REPLACED` in `film_core/src/vocabulary.rs`.

## A game: chapters, places, cutscenes

A film is a cutscene: it plays, ends, and that is all. What one *plays* is a **game**: a
`.game` file says its story by chapters; the places one walks about are decors, their
`[life]` says who lives there and what happens; the films are the cutscenes it plays; the
dungeons are its own. They only know each other by their names. A game is a folder of its own,
`games/<name>/` (its `<name>.game`, `films/`, `decors/`, `dungeons/`, `fights/`, `music/`, `sounds/`,
`images/`, `tilesets/`; see `games/README.md`); each name is looked for in that folder, then in
the shared library `library/`.

```text
# games/my_game/my_game.game
title: The Little Village
author: Dungeon Workshop
team: pikachu piplup                  # the hero, the partner
home: my_market south            # where a team K.O. in a dungeon comes back to

chapter 1 "The Quiet Fireflies"
  play the_arrival                    # a film of films/
  go my_market south             # into that place, by that entrance
  on talk pidgeot                     # a rule: talking to Pidgeot…
    dungeon my_forest
    if won
      set fireflies_back
      chapter 2
    end
  end
end

chapter 2 "The Glowing Market"
  play the_return
  on talk kecleon if not thanked
    set thanked
    play the_thanks
    finish
  end
end
```

- **The head**: `title:`, `author:`, `team:` (two Pokémon; `team: quiz`: the personality test, as the original's opening, makes the hero by the answers and the partner chosen among the starters that share no type with it; headless, its first answers taken), `home:` (a place and maybe an entrance),
  `guild_cut: yes` (optional: the guild keeps nine tenths of every job's reward, as in the original, until the story does `set graduated`; without it the team gets the whole reward),
  `autosave: yes` (optional: the game is saved each time the team is back from a dungeon, once what its return plays has played; never headless),
  `shop_stock: Oran Berry, Apple, Reviver Seed` (optional: what the shop, `shop shop`, sells each day, each item once, in place of the original's lists; `wares_stock: …` the same for `shop market`; `shop_stock_3: …` from chapter 3 on, the latest list reached the one sold; without them, the original's lists, staged by the dungeons the game has).
- **A chapter** opens at the start of a line, `chapter 2 "Its name"`, and closes with `end`.
  What it says plays when it starts, in order; a film, a dungeon or a screen is waited for.
  `chapter 3` *indented* is the action that goes on to chapter 3.
- **The actions** (in a chapter, in a rule, in a place's `on … end`): `play <film>`,
  `set <flag>`, `clear <flag>`, `add <counter> <n>`, `chapter <n>`, `go <place> [entrance]`,
  `dungeon <name>` and `fight <name>` (then `if won`), `open <place|dungeon>` (on the map),
  `give [n] <item>`, `take [n] <item>`, `money <n>`, `recruit <pokemon>` (it joins the team's recruits, as the rules make one of its species, and stays in the save), `shop <shop|market|bank|storage|jobs|outlaws|joblist|recruits|appraise|cafe|daycare|bed|name|swap|link|evolve|recycle|lottery|bag|sentry|dojo|rescue>` (`jobs`: the job board, eight random jobs in the dungeons the story has opened, all of the game's if it never opens one, new ones each day; Enter reads a job in full, its client, objective, place, difficulty and reward, then takes it; `outlaws`: the outlaw board, the same with outlaws to arrest; `joblist`: the jobs taken, eight at most, each read and maybe given up; a job is done in its dungeon and paid on the way out, its client thanking the team first; `recruits`: Chimecco Assembly, who goes exploring, four at most: the leader always, the partner, two recruits (Space marks one going or staying; Enter shows a member, its level, HP, moves and tactic, its next tactic chosen, a recruit released after “Release …? Yes”); once the flag `graduated` is up the partner may stay home, a third recruit in its place, or lead the team (Lead the team: the leader becomes its partner, the places show it leading; a recruit cannot lead, the rules keeping it as a recruit), as the original once its story is over; `name`: the team's name typed, ten letters at most, then `{team}` in the lines; `daycare`: Chansey's Day Care, where the Eggs some clients give wait (two days), each hatched there once ready, the Pokémon born joining the recruits; `bed`: “Go to sleep?”, then “Save your adventure?”, and the team sleeps as `sleep` does; `appraise`: the treasure boxes of the bag opened, for a price; `cafe`: a Gummi of the bag pressed into juice, the leader or its partner drinks it and its IQ rises; `swap`: Croagunk's Swap Shop, Exclusive Items put in the cauldron for a rarer one, 150 Poké a swap: a four's two one-star items (a Claw and a Fang) for its two-star one, those and it for its three-star one, or so many Exclusive Items of any kind (two, three, five, by its stars) for one of its eight items of the day, made for the team's species, gone once swapped; from the bag and the storage; `link`: the Link Shop, 500 Poké a session: the leader's or the partner's moves linked to the one above (used together, top to bottom, in one turn) or delinked, switched up or down, forgotten (with the moves linked to it), a forgotten move remembered (in place of one when four are known); `evolve`: Luminous Spring, each member who may evolve (`ready`) evolves into what the data says, by its level, its IQ or an item (a stone, used up), with its other conditions (a Link Cable, a ribbon, its gender, a move known, its Attack and Defense); the films' evolution then plays where the team stands (`who evolve into`, its sentence), and the places show it evolved; the leader and the partner only once the flag `graduated` is up, as the original once its story is over; `recycle`: the Recycle Shop's trades, the items one does not need for others (now and then a bonus ticket), more trades as Project P goes on (`project_p`); `lottery`: its prize drawing, a ticket of the bag played for a prize; `bag`: the bag's items, each thrown away once asked, the bag sorted, as M › Bag; `sentry`: sentry duty, as the guild's minigame: ten visitors, whose footprints each is among four names (the footprints are the visitor's portrait in shadow: the game's footprint pictures are not extracted), ten seconds each, the faster the more points, 2000 more for no mistake; what the guild gives by how it went (a Reviver Seed for a perfect duty, a Gummi, an Oran Berry, nothing), once a day; `dojo`: Marowak's Dojo, a training maze by type (then the Final Maze once each is cleared), gone into at once as a short dungeon of the rules' own (five floors, its type's Pokémon, no recruiting, no treasure): the bag waits at its door and comes back as it was, fainting there costs nothing, the day goes on; back in the place, with no rule played (`if mazes >= 3` counts those cleared); free, as in the original (no ticket); `rescue`: Pelipper's SOS: a team that fainted (and lost half its money and about half its bag) sends an SOS, a friendly team answers it after the next exploration, and its A-OK Mail, read there, gives back what was lost and a Reviver Seed; this stands for the original's rescue by another player, Wonder Mail and link play left out),
  `name_team` (the team's name typed, as `shop name`; headless, it stays Poképals),
  `map` (the world map of what was opened; `map dungeons`: the dungeons only, as at a crossroads; the one chosen is gone into),
  `sleep` (the team goes to bed: the `on night` rules, a new day, the `on morning` rules; see **Days**), `finish` (the game's end card, “The End” and its title, until Enter goes back to the
  title screen; the same once the last chapter has nothing left to play; headless, `the end`);
  and `if … else if … else … end`, tests as in films:
  `if chapter >= 2 and not met_kecleon`. Besides the flags and counters, a test reads the game's own numbers
  (never set): `chapter`, `won` (the last dungeon cleared), `jobs_done` (the jobs paid so far), `rank` (the
  exploration rank as a number: 1 Normal, 2 Bronze, 3 Silver…), `money` (in the bag), `recruits` (how many joined),
  `team_size` (how many go exploring: the leader, the partner unless at home, the recruits along),
  `day` (1 the first day), `evening` (1 once back from a dungeon, till the team sleeps), `project_p` (the trades made at the
  Recycle Shop, the café's Project P: `if project_p >= 30` to open a land it found), `sentry_score` (the points of the
  last sentry duty), `mazes` (the Dojo's mazes cleared):
  `if jobs_done >= 3 and rank >= 2`, `if day >= 2 and not evening`.
- **Days**, as in the original: a day ends when the team sleeps (`sleep`, or the bed of a place: `talk bed` under
  a resident, or `shop bed` in an `on zone bed`). Back from a dungeon, however it ended, it is evening: the
  places show the evening's light (`daytime evening`), the boards and the shops keep the day's jobs and wares.
  Sleeping plays the `on night` rules (the guild's dinner), then a new day begins (new jobs on both boards, new
  wares at Kecleon's, the Day Care's Eggs a day nearer, daylight again), then the `on morning` rules (the guild's
  morning briefing). The bed asks “Go to sleep?”, then “Save your adventure?” (saved as the day begins). A game
  without a bed still has its days: the team going off again the evening it came back, a new day begins first
  (without `on night` nor `on morning`). The day is kept in the save. Headless, a bed is slept in when its
  resident is talked to or its zone walked into.
- **How a dungeon ends**, for the story: *won* (out by its last stairs, its boss beaten: `if won`, `on won`);
  *lost* (the team fainted, was blown out, gave up, or the client it escorted fainted: half the money and about
  half the bag lost, the jobs taken there undone, home, `on lost`); *escaped* (an Escape Orb: the bag and the money
  kept, back where it went in from, neither `on won` nor `on lost`); *left, a job done* (the “leave the dungeon?”
  asked when a job is done, answered yes: a success, back where it went in from, the jobs paid; not won, the
  dungeon not cleared). However it ends, the jobs done there are paid on the way out (but when lost), each
  client's thanks said before the reward.
- **The rules**: `on talk <resident>`, `on enter`, `on zone <name>`, `on won <dungeon>`, `on lost <dungeon>`,
  `on job done [kind|dungeon]`, `on night`, `on morning`, `on rank up`,
  each maybe `if <test>`, then actions, then `end`. Those of the place where the team is play first, then the chapter's.
  `on won <dungeon>` plays once that dungeon (or fight) is cleared, however the team went in: a `dungeon` line
  (before what follows it) or the map; `on lost <dungeon>` once it fell there and was taken home.
  `on job done` plays once the team is back with jobs paid (once a return, after the `on won`): any job, of one kind
  (`rescue`, `deliver`, `escort`, `explore`, `find`, `outlaw`, `stolen`), or done in that dungeon (`on job done
  forest`): a thank-you film, a gift, and, as a job may in the original, a new dungeon (`open cave`).
  `on rank up` plays once the team is back at a new exploration rank, after its `on job done` (a ceremony,
  a gift; `if rank >= 3` for one rank). A dungeon
  menu at a crossroads: `open` each dungeon, a zone of the place whose `on zone` says `map dungeons`, and an
  `on won` per dungeon for what it does to the story. Headless, each zone with an `on zone` is walked into once
  a chapter, and the map chooses the way whose `on won` moves the story on (a chapter, `finish`), else one
  with an `on won`, else the first.
- **The places** are decors (`decors/<place>.decor`, the game's, else the library's; one not built yet is built
  as the game first shows it, into `data/built/`, and said once in the log); after `[life]`:

```text
resident kecleon 180 200 down
says if not fireflies_back: The fireflies have gone quiet.
says if fireflies_back: The market glows again, thanks to you!
talk shop                             # then its shop (talk film <film>: a film)
resident pidgeot 100 200 right if not fireflies_back
exit 560 224 16 32 to my_harbour left
zone pier 400 200 64 32               # walked into: `on zone pier`
on talk krabby if not got_apple
  give Golden Apple
  set got_apple
end
```

  The game makes a scene of the place (its residents put, the team at the entrance it came by,
  the player at the keys: arrows, Enter to talk, Shift to run, M or X for the menu: Team, Bag (its items, one thrown
  away, the bag sorted), Save, Job List (the jobs taken, each read and maybe given up), Close; Team tells the team's name, its rank and the points
  to the next, who goes exploring, the bag's room), and makes it again when the story changes what it shows.
- **The rank**, as the original's: jobs give points, and each rank (Normal, Bronze, Silver, Gold, Diamond…, Sky's `RANK_UP_TABLE`)
  gives Kangaskhan Storage its room (64 items at Normal, 96 at Bronze, 200 at Silver… 1000) and, here, the Treasure Bag its
  level: 16 items at Normal, 24, 32, 40, then 48 from Ultra (the original's bag sizes, its level raised by its story);
  a new rank is told on the way back, with the bag and the storage grown.
- **A film reads the game's flags** by `keep`: `keep fireflies_back = false` before its first
  scene, then `if fireflies_back`. The game gives every flag (1 up, 0 down), every counter and
  `chapter` to the film it plays; a `keep` only takes its value when the game gives none.
  **A film sets a flag** with `set <flag>` (`clear <flag>`), in a `choice`'s option or anywhere:
  once it ends, the game keeps it.
- **Saving**: in a place, from the menu, into `saves/<game>.txt`: the chapter, the flags and
  counters, the place, the entrance, where the hero stood, the team, the bag, the money. Never
  in the middle of a film: changing a film breaks no save.
- **K.O. in a dungeon**: back at `home:` (else the place it left from), what was lost told.
- `scene_player play my_game` (a name: `games/<name>/<name>.game`; or a path): its title screen (Continue, New
  game, Quit); `--new` from its start; `--headless` with nobody at the keys and no window,
  what happens told in order (films go by themselves, dungeons count as won, each resident
  who tells the game something talked to once a chapter; then each way out of the place walked
  once a chapter, to a place not seen yet first).
- `scene_player check-game my_game` (a name, or the path of a `.game`) checks the whole game
  without playing it: the game file, each film it plays (as `check` reads them), each place (its
  decor), each dungeon and fight (as the Workshop's "Check the dungeon"); then, walking from the
  first chapter through its rules, actions and the places they lead to: names not found (a film, a
  place, an entrance, a dungeon, a fight, a resident, a zone, an item, a Pokémon, a chapter), with
  the nearest; a flag set and never read, or read and never set (`set`, `add`, a place's tests, a
  film's `keep`, `if`, `set`); a chapter never reached or with no way to end, a place nothing
  leads to, a film or a dungeon only named where the game never goes, a place opened on a map never
  shown, a dungeon and no `home:`. Each problem as `file:line: message`, then how many; it fails if
  there are any. A chapter's reach is told chapter by chapter: a `chapter n` or a `finish` counts
  for a chapter only where its rule can play then: a chapter's own rules in that chapter, a place's
  rules in the chapters where the place may be reached (the home, where the chapter goes, where the
  chapter before left the team, and what their exits lead to) and whose `if` does not rule the
  chapter out (tests on `chapter` alone, with `=`, `<`, `>=`, `and`, `or`, `not`, are worked out;
  one that reads a flag may hold). A fight's problems are on their own lines.
- **The words of before** (`player`, `dialogue`, `passage`, `explore`, `dungeon`, `screen`,
  `map`, `village`, `earn`, `pay`, `stow`, `take_out`) are no longer words of a film: each
  says what to write instead. `player`, `dialogue` and `explore` only live on in the scenes
  the game makes of its places (with `game …` and `way …`, which only it writes).

### A dungeon of your own

```text
# in a chapter of a .game, or a place's `on … end`
dungeon my_forest
if won
  set forest_done
  chapter 2
end
```

- `dungeon <name>`: the team of the game (its hero, its partner, their levels, its recruits, its bag, its money) goes through the dungeon in `dungeons/<name>.dungeon` (the game's, else the library's `library/dungeons/`), floor by floor, turn by turn, like the game's dungeons: wild Pokémon, items on the ground, traps, the stairs, the bag, the menu (Esc). Then the game goes on: `won` is 1 if the team left by the stairs of the last floor (and beat its boss), 0 if it was K.O. or gave up; K.O., it comes back to the game's `home:`, what it lost told. `fight <name>`: a boss fight of `fights/`, alone.
- The team goes in as the game has it (a level written in the dungeon, `level:`, brings it there); what it finds comes back in the game's bag.
- A dungeon takes a few lines to write (`games/my_game/dungeons/my_forest.dungeon`):

```text
name: Firefly Forest
floors: 3
look: Apple Woods                # the decor and shape of the floors, from one of the game's dungeons (and one floor: "Beach Cave 3")
tileset: example_meadow          # optional: tiles of one's own, library/tilesets/<word>.png drawn on the template of 47 cells; the floors keep the look's shape
music: forest                    # optional: the word of a piece of music, or its number; otherwise the look's
pokemon: Caterpie 3 x3 floors 1-2, Pidgey 4 x2, Spearow 6 floor 3   # species, level, how often, on which floors
items: Apple x3, Oran Berry x3, Plain Seed floor 3
recruiting: yes
upward: yes                      # floors are counted going up
level: 5                         # optional: the team's level on the way in
rules: fairy, push_allies        # optional: rule options, each off otherwise (below)
pokemon_type: Clefairy fairy     # optional: a species' types there, one or two
move_type: Charm fairy           # optional: a move's type there
rank: E floors 1-2, D floor 3    # optional: the jobs' rank there, for the boards (E D C B A S, then 1* to 9*; "rank: C" for every floor); none: from the levels met there
boss: Butterfree 12              # optional: a boss fight at the end (one more floor)
boss_guards: Metapod 8, Kakuna 8
boss_hp: x3                      # its HP times that much
boss_arena: 15x9                 # the size of the arena
boss_shape: pillars              # room, pillars, pool (water along the sides) or cross
boss_map: ......./.X...X./.......   # (instead of the shape) the arena drawn out, one row between each /: . ground, X wall, ~ water
boss_music: battle               # optional: otherwise the dungeon's
boss_at: 10 6                    # optional: the boss's tile (from 0,0 at the arena's top left)
boss_team_at: 10 9               # optional: the tile where the team arrives
boss_allies: Lapras 30 @9,10, Tentacool 25   # optional: they fight alongside the team (on their tile, otherwise near it)
boss_hero: Eevee                 # optional: the fight played alone is played by this team (boss_partner: …, boss_level: …); at the end of a dungeon, by the team that came
boss_floor_items: Max Elixir @3,11, Blast Seed @6,9      # items lying in the arena
boss_traps: spikes @8,7, slumber @10,8 hidden            # traps (hidden: invisible until stepped on)
boss_says: Nobody crosses my forest that easily!        # optional: at the start of the fight
boss_falls: The fireflies... let you through...          # as it falls
boss_item: Golden Apple          # what it holds and drops when beaten
boss_moves: Gust, Sleep Powder, Confusion, Stun Spore   # four at most; otherwise its species'
boss_phase: 60% | says You're starting to annoy me... | anger +2   # under 60% of its HP: it says so, its attack goes up 2 stages
boss_phase: 40% | says To me, my little ones! | reinforcements Caterpie 6, Weedle 6 | weather rain
boss_phase: 20% | heal 30% | moves Gust, Silver Wind, Psychic   # it gets back 30% of its HP and fights differently
boss_recruit: yes                # once beaten, it asks to join the team
```

- **A boss fight is written separately**, in `library/fights/<word>.fight` (the Workshop's Dungeon space › + New Boss Fight): its name (`name:`), the look of its arena (`boss_look: Miracle Sea`) and its `boss…` lines. A dungeon names it with `fight: <word>` (several dungeons can share the same one); `dungeon <word>` in a film also plays a fight on its own. `boss…` lines written in a `.dungeon` are still read.
- **Rule options** (`rules:`, after SkyTemple's patches; `rules/src/rule_options.rs`), each off unless named, also `rules=…` in the settings file for every dungeon: `fairy` (an 18th type, Fairy, with the later games' matchups, given by `pokemon_type:` and `move_type:`), `team_control` (Tab changes the team member you lead; the others follow), `push_allies` (walking into an ally pushes it one tile on if it can go there, otherwise you swap places), `exp_share` (the recruits left at the base get the Exp. too, as the team leaves), `lasting_weather` (the weather a move or an orb brings stays until another comes), `disarmed_houses` (a floor of one single room is never a Monster House), `enemies_evolve` (a foe that defeats someone evolves, into what the floor has of its evolutions). The Workshop's dungeon editor has a checkbox for each, under "Its rules". The team page of the dungeon menu shows the leader's types.
- **The boss fight**: after the last floor, an arena; the team arrives at the bottom, the boss waits three tiles above, its guards (six at most) at its sides. The fight is won, and the dungeon finished, when none of them is left standing. `floors: 0`: the fight alone.
- **Tilesets of one's own**: a PNG of 432×192 drawn on the template of 47 cells (three parts side by side, wall, water or lava, floor, each of 6×8 cells of 24 pixels; in each cell the tile in white, its neighbours alike in black, different in blue; the 256 ways of the neighbours are brought back to those 47), with optional versions `<word>.1.png` and `<word>.2.png`. `decor tileset template <out.png>` writes the blank template, `decor tileset export <n> <out.png>` a tileset of your copy of the game drawn on it to start from, `decor tileset import <png> <word> [dither]` makes a drawing a tileset (tiles of 8, 12 palettes of 16 colours) in `library/tilesets/<word>.png`, read by `tileset: <word>`. `decor tileset example` draws one by code (`example_meadow`, used by `library/dungeons/meadow_path.dungeon`). `decor tilequant <png> [palettes] [dither]` makes any picture keep to the console's rules (`<name>_quant.png`); in the Workshop: Tools › Convert an Image (Tilequant)…, and in the dungeon editor, under its look: its tiles, Export the Template, Export the Look's, Import a Tileset…
- **Placing everyone**: `boss_at`, `boss_team_at`, and `@x,y` after a guard (`boss_guards: Krabby 7 @5,3`); without them, the arena places them (the team at the bottom, the boss three tiles above, its guards at its sides). Wherever someone or something is placed is always ground. Three tiles between the team and the boss: you see it as you come in.
- **Traps**: mud, sticky, grimy, summon, gust, spin, slumber, slow, seal, poison, selfdestruct, explosion, pp_zero, chestnut, wonder, spikes, stealth_rock, toxic_spikes, trip, grudge (no trapdoor or warp, which would take you out of the arena).
- **The staging**:
  - as it enters, a banner with its name and title (`boss_title: The Elder of the Abyss`); if it lets out a cry (`boss_cry:`), the screen shakes;
  - each phase makes a white flash; `shake` in a phase also shakes the screen;
  - on its gauge, a marker for each phase, dimmed once passed;
  - when beaten: a "VICTORY!" banner, a flash and the mission-accomplished music, for a moment, before the film resumes.
- During the fight, the boss's name and HP gauge sit at the bottom of the screen, on a strip below the message box (they hide neither the field nor the minimap). What it says goes into the dungeon's message box.
- **Its phases** (`boss_phase:`, as many as you like): each happens once, when its HP drops below its share, with whatever you put in it, separated by `|`:
  - `says …`: what it says;
  - `anger +n`: its Attack and Special Attack go up n stages (its gauge turns orange);
  - `reinforcements A 6, B 6`: they come up next to it (six at most);
  - `heal 30%`: it gets back that much of its HP;
  - `weather rain`: clear, sunny, sandstorm, rain, hail or fog;
  - `moves X, Y`: from then on it fights with those (four at most);
  - `cry <sound>`: it lets out this cry (a sound of ours);
  - `shake`: the screen shakes.
- The lines `boss_anger: +2 …` (a phase at 50%), `boss_reinforcements: 40% … : …` and `boss_heal: 25% 30%` are still read, as phases.

- The floors are made anew each time: only their look (the decor, the size, the rooms) comes from the named game dungeon. A Pokémon in the dungeon fights like those of its species in the game's dungeons, brought to the level written; a species never met there is refused.
- `floors 1-2` (or `floor 3`) after a Pokémon or an item: only on those floors; without it, on all of them. Every floor must have someone.
- The Workshop has a dungeon editor (its Dungeon space › + New Dungeon), which tries them out right away.

### Sharing a game

```sh
scene_player pack-game my_game        # writes dist/my_game.dwpack
scene_player play dist/my_game.dwpack # a friend plays it, with their own data/
```

- A `.dwpack` is a zip of the game's own files (a whole game folder is its root; what it takes from the shared library `library/` goes in too, at the same place, so the pack plays alone): the `.game`, the places it reaches (and those their exits reach), the films, dungeons, fights and recipe files they name, its own music, sounds, pictures and tilesets, and a manifest (`dwpack.txt`: format, title, author, the files).
- Nothing of `data/` goes in. A place or a film may name the game's Pokémon, places, songs and sounds by their names (whoever plays reads them from their own copy); a picture or a sound taken from `data/` (a path into it, or a name only `data/hand` has) is refused, the file and the word named.
- What goes in is what is named where it is read, never a word that merely spells a file's name (a line of dialogue saying `the_ending` packs no film): the `.game`'s `home:` and actions (`play`, `go`, `dungeon`, `fight`, `open`); a place's exits, `talk film`, `on … end` actions and `image` lines; a film's `uses`/`include` files of the project, and what it plays once compiled: the pictures of one's own it draws, those its words pick by themselves too (the fishing bobber, the rifle's crosshair, the footprints: `film::LEXICON.own_pictures()`), its own sounds and music (`sounds/<name>.wav`, with the `music/<name>.music` it was made from); a dungeon's or a fight's `fight:` and `tileset:`. `library/place_songs.txt` stays out: it is the repository's, read from there, and only says the songs of the game's own places.
- `play x.dwpack` unpacks it into `target/packs/<name>/` and plays it from there (`--headless` too); its save is `saves/<game>.txt`, as for any game.

## Values, tests, loops and events

The whole language is in `language/LANGUAGE.md` (its grammar, its types). The text is read only once: every error has its line, its column and its fix; `scene_player format <film>` tidies a film up (two spaces per block).

```text
let tries = 0                         # a number of the scene (keep x = …: kept in the save)
while tries < 3 and not caught
  throw pikachu_pecheur line to 480 108
  tries = tries + 1
  if chance(40)
    caught = 1
  else if tries = 3
    pikachu_pecheur (sad): Nothing today...
  end
end
pikachu_pecheur: {tries} casts!       # a value in a line
for each q, i in [piplup, eevee]
  jump q
end
when piplup arrives: emote pikachu joy
every random(2s, 4s) as noises: sound click
after 5s: cease noises
when clock > 600: narrator: Time goes by.
```

- **Arithmetic**: `+ - * / %`, `< <= > >= = !=`, `and`, `or`, `not`; `chance(40)`, `random(1, 6)`, `min`, `max`, `abs`, `distance(a, b)`, `a.x`, `a.y`, the body as drawn now: `a.head_x`, `a.head_y`, `a.hands_x`, `a.hands_y`, `a.middle_x`, `a.middle_y`, `a.top` (a crosshair on whoever it is, small or tall: `crosshair attach a {a.middle_x - a.x} {a.middle_y - a.y}`); inside a line of words, between braces: `put a {b.x + 16} {b.y}`.
- **Blocks**: `if` / `else if` / `else`, `while`, `repeat n` (n written out: the lines are copied; a calculation: a loop), `for each x in [..]`, `break`, `next`; `when <test>`, `every`, `after`: running beside the film (`as name`, `cease name`), on one line (`: line`) or as a block until `end`.
- **Choices**: `choice`, one `option …` line per answer, then `end`.

### Time, values and events (the language v3, read today)

The language's v3 is read and checked now; its time plays (the task machine, step 3), its live values (step 4), its events (step 5) and its recipes as functions (step 6). A line that needs a step not made yet is told `E-NOT-YET`, with its step: it is never left to do nothing.

```text
do                                    # lines that count as one (plays today)
  pichu run to 480 160 fast
  pichu exit via right
end &                                 # beside the film (end & as name: named)
track azurill                         # beside the film, its lines azurill first (plays today)
  run to 420 228 fast
  (bubble, happy): Faster!
end
every 2s as noises : sound click
stop noises                           # stops what “as name” names: a block, a line, an every, a branch
wait until meowth.x > 300
pikachu walk to meowth.back           # a path with no braces: the value it reads (a recipe called too: walk to halfway(a, b))
pikachu run to (meowth.x) (meowth.y)  # a point known only as the line plays: two numbers, a kept point, target.front(20px)
pikachu run to meowth close           # right up to his feet (to someone, a run stops beside him, 26 px off; a walk 40)
let way = who.direction_to(target)    # a vector kept: way.x, way.length, way.turned(90deg)
rocket fly to (target.centre + way * 70)   # a point worked out, in a line's place
race                                  # the first over wins, the others stopped
  agent run to exit as escape         # a branch named (no “&” in a race; a block: do … end as name)
  wait until guard near agent 30px as caught   # an event waited for, a branch too (named or not)
end
wait until not guard could_see agent  # near, sees, could_see, hits, touches: a yes or no in a calculation too
if escape.done                        # a task: .done (ended by itself), .stopped, .running, .elapsed
  agent (happy): Nobody saw me.
end
meowth chase pikachu within 3s        # a race against 3s
murkrow wander until clock > 600      # until a test, an arrival (a arrives), a setting off, after 2s, e1 or e2
murkrow wander until murkrow sees agent    # until an event
when guard sees agent : guard emote exclaim      # once
wait until rocket near target 24px    # waits for an event
whenever rocket hits meowth as hit    # each time; hit.who, hit.at, hit.count within
  meowth hurt back 10
end
on stop                               # played at once when the task it is in is stopped
  gone crosshair
end
let squad = [floe, ledger, bubbles]   # a team: .count, .first, .random, .nearest(p), .centre
for each v in squad where distance(it, boom) < 60px   # those picked, as they are now
  v jump 8 12f &
end
let h = pikachu.holds                 # someone (or no one): if h, h = apple, h.x
if meowth.movement = hovers           # words compared
  meowth (happy): I float!
end
let far = 5 tiles + 40px              # distances (a tile is 8 px), angles 45deg
```

- **Tasks** (the task machine, `engine/src/script/`): every line beside the film is a task held by the one that started it, never outliving it: a block beside at its end waits for its own and stops those that never end (`every`); a new scene stops them all. Stopped, a task stops its own first, the most recent first; a walk stops where it is, a line said closes, what is short (a jump in the air, a fade, an exit) finishes, then its `on stop` plays. An actor has four channels, movement, gaze, body and speech: an order overtakes the one before on its channel only, and a line waiting for a move overtaken goes on; two tasks giving one channel of one actor in the same frame are remarked (`R-OVERTAKEN`). Each task draws its own chance, from the scene's and its name: one more task changes nothing of what the others draw.
- **Values read on a name** (`a.head`, `a.head.x`, `a.velocity.y`, `meowth.weight`, `camera.zoom`, `place.width`): the registry below, each with where its value comes from and whether a line reads it yet. `a.head_x` is `a.head.x`, kept. Each is read anew each time the line plays (a name is a live reference; `let p = a.head` keeps a copy), by the engine's `get`, kept one way for each type: a number as it is, a point or a vector as two, words, someone as his number (none: no one), a list as its count and each of it. Points and vectors add, take away and multiply by a number (`p - q`, `p + v * 2`), and have `.x`, `.y`, `.length`, `.direction`, `.turned(a)`; `distance(p, q)` takes points or someone. Words and someone are compared with `=`; someone in a word's line (`n jump 10 1s`, `n` a team's nearest) plays it for whichever of those he may be he is (the team's, else the scene's cast). A team written (`[a, b]`) has `.count`, `.first`, `.random` (the scene's chance), `.nearest(p)`, `.farthest(p)`, `.centre`, and `where`, `sorted by`, `nearest` with `it`; `for each` goes through those picked as they are as it plays, and through a list the stage gives (`place.exits`, `a.riders`, `place.path(a, b)`). The sprite's frame (`a.frame`, `a.hit_frame`) is read where its pictures are (a check, a picture of the film), not in a rehearsal with none. `let g = new grenade` makes one more thing of that kind, a name of its own (`grenade101`; in a recipe's call, its own), which `g` stands for; written in a line, `piplup lob new grenade at p` makes it there. A record keeps values together, each by its name: `let plan = [target: meowth, shots: 3, at: (300, 200)]`, then `plan.target`, `plan.shots`, `plan.at`. Who one is: `a.name` (the film's), `a.species`, `a.shown` (the name its box shows); `a.hp` (his whole life by the share his bar shows), `a.max_hp` (his species' at level 30), `a.level` (30).
- **Typing**, before anything plays (and in the editors): a property no value of its type has (`E-PROP-UNKNOWN`, the nearest put in), a value of another type than the one wanted (`E-TYPE`: `walk to 3s`, “did you mean `in 3s`”, a point added to a point, a test that is a point), a recipe that lasts called inside a calculation (`E-TIME-IN-EXPR`: alone, `let n = volley(a)`, it is waited for), a line that lasts in `on stop` (`E-STOP-TIME`), an event not known (`E-EVENT`), `it` outside `where`, `sorted by`, `nearest` (`E-IT`); in a recipe, a bare number where a distance is wanted is taken as pixels (`R-UNIT`, its `px` put in).
- **Recipes are functions** (`define volley who:pokemon at *targets:pokemon -> number` … `return hit` … `end`): each call has its own numbers, its own events and its own tasks (the names it gives with `as name` are that call's: two calls at once never share them); one that starts tasks of its own (a `when`, a `whenever`, an `every`, a line `& as`, `on stop`, a `race`, `until`) is a task of its own, waited for, and what it started stops with it (its `when` never outlives it); one with none of that plays in its caller's lines, no one able to tell. `return x` gives back a value of the type its first line says (`-> number`, the usual; `-> point`, `-> vector`, `-> pokemon`, `-> text`: kept as that type, `let p = ahead_of(pikachu)` then `piplup walk to p`), read by `let n = volley(floe, [a, b])` (its values in turn, given to its names in the order its first line writes them, its very words put in) or, called beside (`floe volley at a b & as salve`), by `salve.result` once it is over. Recipes call each other and themselves: a test of numbers known before the film plays (`if n > 0`, `n` given 3) keeps only its lines that hold, so `countdown who (n - 1)` stops at 0; one calling itself last with the very words it was given (`patrol who` at the end of `patrol`, in an `if` or not) plays again from its start, for as long as what is tested as the film plays says (`if who.x < 300`); past 64 calls deep (a recipe calling itself on what is known only as the film plays, then doing more), `E-DEPTH` tells the chain (`countdown ×65`). A team is given as `*targets:pokemon`, `targets:team` or `targets:list<pokemon>`.
- **Events** a line can wait for, test or react to: `a arrives`, `a leaves`, `a near b 40px` (their feet; 16 px if not said), `a touches b` and `a hits b` (their footprints, a quarter of what shows of them wide, and their heights overlap), `a sees b [within 120px]` (b's head or middle in a's gaze, 90° round where a faces from a's head, no wall of the place's 8-pixel grid between, b not hidden by `hide`, nor under the place's upper layer (tree crowns, roofs drawn over who stands behind them, unless told a rank over it), nor faint), `a could_see b` (hidden or not), `a strikes` (its animation on the step its sprite marks for the blow), `g goes_off` (gone from the stage: a grenade's blast over), `a is ko` (no life left, or fainted by `a faint`, in a fight or not), `a lands` (on the ground again: from a jump, a throw), `a says` and `a said` (his line shows, in the box or a bubble; it closed), `after 2s`, `e1 or e2`, `any squad …` (any of a team), `any grenade goes_off` (each thing of that kind, `grenade2`, those made `new`, each time one goes; `blast.who` the one gone, `blast.at` where), a test (`when`, `whenever`). `when e … end` plays once, `whenever e … end` each time (a task that never ends by itself, stopped at its block's end; set off again while its lines play, it plays once more, not once each). Each is watched from the line that writes it to the scene's end, tested at each frame's start on the stage as the frame before left it, in the order the film writes them; an event set off in a frame is seen by the others only in the next, and only the pairs written are tested. A condition already true when a `when` or `whenever` is written waits to be false first; a line that waits for it (`wait until`, `until`, a race's branch) goes on at once if a state (`near`, `sees`, `could_see`, `hits`, `touches`, `is ko`) holds already, what only happens (`lands`, `said`, `arrives`) still being waited for. Between two named, `near`, `sees`, `could_see`, `hits` and `touches` are also a yes or no as the line plays, in any calculation (`wait until not guard could_see agent`, `if a near b 30px`, `while not a hits b`): tested then, not watched. A `when` whose event never happened in its scene, as it played, is remarked (`R-NEVER`). `t ends` (a task named, over of itself or stopped: `when trip ends`, `wait until trip ends`, `line until trip ends`); `music reaches 12s` is read, not played yet. A task the scene's end (or the film's) cuts while it moves someone on the screen is a detail (`R-CUT-TASK`).

**What a film reads**, by the type of the value (`engine/src/props/`, the registry):

<!-- values: written by film/src/tests/docs.rs, from engine/src/props/values.rs -->

**`pokemon`**

| Property | Type | Source | Live | In a line | What it is |
|---|---|---|---|---|---|
| `name` | text | film: its name in the film (`floe = prinplup`) | no | yes | its name, as the film calls it |
| `species` | text | ROM: the species' names (monsters.txt) | no (but transform) | yes | its species |
| `shown` | text | film: the name given it, else its species' | no | yes | the name its dialogue box shows |
| `feet` | point | scene: where it stands (Actor) | yes | yes | where its feet are on the place |
| `x` | distance | scene: where it stands (Actor) | yes | yes | its feet, from left to right (also `feet.x`) |
| `y` | distance | scene: where it stands (Actor) | yes | yes | its feet, from top to bottom (also `feet.y`) |
| `height` | distance | scene: how high it is over the ground (a jump, a flight, a ride) | yes | yes | how high over the ground |
| `head` | point | ROM: sprites/<n>.txt, four points a frame by animation and direction (else points.txt, one set per species) | yes | yes | where its head is now, as drawn |
| `hands` | point | ROM: sprites/<n>.txt, four points a frame by animation and direction (else points.txt, one set per species) | yes | yes | between its two hands, now |
| `left_hand` | point | ROM: sprites/<n>.txt, four points a frame by animation and direction (else points.txt, one set per species) | yes | yes | its left hand, now |
| `right_hand` | point | ROM: sprites/<n>.txt, four points a frame by animation and direction (else points.txt, one set per species) | yes | yes | its right hand, now |
| `centre` | point | ROM: sprites/<n>.txt, four points a frame by animation and direction (else points.txt, one set per species) | yes | yes | its middle, now |
| `middle` | point | ROM: sprites/<n>.txt, four points a frame by animation and direction (else points.txt, one set per species) | yes | yes | its middle, now (also `centre`) |
| `head_x` | distance | ROM: sprites/<n>.txt, four points a frame by animation and direction (else points.txt, one set per species) | yes | yes | its head, from left to right (also `head.x`) |
| `head_y` | distance | ROM: sprites/<n>.txt, four points a frame by animation and direction (else points.txt, one set per species) | yes | yes | its head, from top to bottom (also `head.y`) |
| `hands_x` | distance | ROM: sprites/<n>.txt, four points a frame by animation and direction (else points.txt, one set per species) | yes | yes | its hands, from left to right (also `hands.x`) |
| `hands_y` | distance | ROM: sprites/<n>.txt, four points a frame by animation and direction (else points.txt, one set per species) | yes | yes | its hands, from top to bottom (also `hands.y`) |
| `middle_x` | distance | ROM: sprites/<n>.txt, four points a frame by animation and direction (else points.txt, one set per species) | yes | yes | its middle, from left to right (also `centre.x`) |
| `middle_y` | distance | ROM: sprites/<n>.txt, four points a frame by animation and direction (else points.txt, one set per species) | yes | yes | its middle, from top to bottom (also `centre.y`) |
| `top` | distance | derived: the top of the opaque pixels of the frame showing (sprites/<n>_*.png), measured once | yes | yes | how high its picture goes: the y of its top |
| `mouth` | point | derived: its head pushed a quarter of its width towards where it faces (the ROM has no mouth) | yes | yes | about where its mouth is |
| `back` | point | derived: its middle, a quarter of its width behind it (as `ride` seats a rider) | yes | yes | its back, where a rider sits |
| `belly` | point | derived: its middle, a quarter of its width before it | yes | yes | its belly |
| `front(d)` | point | derived: from its feet and where it faces | yes | yes | so far before it |
| `behind(d)` | point | derived: from its feet and where it faces | yes | yes | so far behind it |
| `left(d)` | point | derived: from its feet and where it faces | yes | yes | so far to its left |
| `right(d)` | point | derived: from its feet and where it faces | yes | yes | so far to its right |
| `width` | distance | derived: the opaque box of the frame showing, at its size | yes | yes | how wide what shows of it is |
| `tall` | distance | derived: the opaque box of the frame showing, at its size | yes | yes | how tall what shows of it is |
| `cell` | point | ROM: sprites.txt, its sheet's cell | no | not yet (step 4) | the size of its sprite's cell |
| `footing` | distance | ROM: the species' shadow (Species.shadow): 16, 24 or 40 | no (but transform) | yes | how wide it stands on the ground |
| `body_size` | text | ROM: the species' shadow (Species.shadow) | no (but transform) | yes | small, medium or big |
| `facing` | direction | scene: the way it faces (Actor.direction) | yes | yes | the way it faces: one of the game's eight |
| `pose` | text | scene: what it shows (its cue, its pose) | yes | not yet (step 4) | the pose it holds |
| `animation` | text | scene: what it shows | yes | not yet (step 4) | the animation showing |
| `frame` | number | scene: what it shows | yes | yes | the frame of its animation showing, from 1 |
| `frames` | number | ROM: sprites.txt | per animation | yes | how many frames its animation has |
| `anim_length` | duration | ROM: sprites.txt, the durations of its frames | per animation | not yet (step 4) | how long its animation lasts |
| `hit_frame` | number | ROM: the mark 2 (HIT_MARK) of sprites/<n>.txt | per animation | yes | the frame of its animation that strikes |
| `hit_at` | duration | ROM: the mark 2 (HIT_MARK) of sprites/<n>.txt | per animation | yes | how long into its animation it strikes |
| `has_animation(name)` | bool | ROM: sprites.txt | no | not yet (step 4) | whether its sprite has that animation |
| `faces` | list&lt;face&gt; | ROM: portraits/<species>_<face>.png | no | not yet (step 4) | the faces its portraits have |
| `speed` | number | scene: its pace (slow, brisk, run) | yes | yes | how fast it walks, in pixels a second |
| `velocity` | vector | scene: its way: where it goes, how fast | yes | yes | where it goes and how fast, in pixels a second |
| `moving` | bool | scene: its way | yes | yes | whether it is on its way somewhere |
| `going_to` | point? | scene: its way | yes | yes | where it goes (its feet when it stands still) |
| `hp` | number | derived: its whole life by the share its bar shows (a fight's), whole when it has none | yes | yes | its life left |
| `max_hp` | number | ROM: the species' base and growth at level 30 (Species.base, growth) | yes | yes | its whole life |
| `level` | number | derived: 30, the level the films stage everyone at | yes | yes | its level |
| `types` | list&lt;text&gt; | ROM: the species' table (Species, dungeons.bin) | no (but transform) | yes | its one or two types |
| `weight` | number | ROM: the species' table (Species, dungeons.bin) | no (but transform) | yes | how heavy it is (who wins a shove) |
| `movement` | text | ROM: the species' table (Species, dungeons.bin) | no (but transform) | yes | how it goes about: walks, hovers, ghost, water or lava |
| `gender` | text | ROM: the species' table (Species, dungeons.bin) | no | not yet (step 4) | its gender |
| `family` | number | ROM: Species.family | no (but transform) | yes | its family: those of one evolution line share it |
| `next_form` | text? | ROM: Species.evolution | no (but transform) | not yet (step 4) | what it evolves into |
| `learnset` | list&lt;text&gt; | ROM: Species.learnset | no (but transform) | not yet (step 4) | the moves it learns |
| `its_move` | text | ROM: Species.learnset | no (but transform) | not yet (step 4) | the move most its own |
| `holds` | thing? | scene: what it carries in its hands | yes | yes | what it holds |
| `mount` | pokemon? | scene: who carries it on its back | yes | yes | who it rides |
| `riders` | list&lt;pokemon&gt; | scene: who rides it | yes | yes | who rides it |
| `carries` | list | scene: what and who it carries | yes | yes | what and who it carries, held, wielded or on its back |
| `carried_by` | pokemon? | scene: who carries it | yes | yes | who carries it, holds it or has it on its back |
| `status` | list&lt;text&gt; | scene: the statuses shown on it | yes | not yet (step 4) | its statuses |
| `face` | face | scene: the face of its last line said | yes | not yet (step 4) | its mood: the face of its last line |
| `emote` | text? | scene: the emote over it | yes | not yet (step 4) | the emote over it |
| `visible` | bool | scene: hidden or faded away | yes | yes | whether it can be seen: not hidden, not faded away |
| `opacity` | number | scene: how much of it shows | yes | yes | how much of it shows, 0 to 1 |
| `on_screen` | bool | derived: its feet in the camera's view | yes | yes | whether it is in the view |
| `covered` | number | derived: the share of it hidden (rehearsal/sight.rs) | yes | not yet (step 5) | how much of it something covers, 0 to 1 |
| `hidden` | bool | derived: crouched behind something (hide), under the place's upper layer | yes | not yet (step 5) | whether it is hidden |
| `flying` | bool | scene: those who fly | yes | yes | whether it flies |
| `swimming` | bool | scene: those who swim now | yes | yes | whether it swims |
| `sunk` | distance | scene: how deep it is sunk | yes | yes | how deep it is in the water or the sand |
| `in_water` | bool | derived: the ground under its feet | yes | not yet (step 4) | whether it stands in water |
| `team` | team? | film: the team it is put in | yes | not yet (step 4) | the team it is of |
| `direction_to(other)` | vector | derived: from its feet to the other's, of length 1 | yes | yes | the way to someone or a point |

**`thing`**

| Property | Type | Source | Live | In a line | What it is |
|---|---|---|---|---|---|
| `kind` | text | film: items.txt, objects.txt, props.txt, library/images/ | no | read, not in a line yet (step 4) | item, prop, picture or projectile |
| `feet` | point | scene: where it stands (Actor) | yes | yes | where it is on the place |
| `x` | distance | scene: where it stands (Actor) | yes | yes | where it is, from left to right (also `feet.x`) |
| `y` | distance | scene: where it stands (Actor) | yes | yes | where it is, from top to bottom (also `feet.y`) |
| `height` | distance | scene: how high it is over the ground | yes | yes | how high over the ground |
| `centre` | point | derived: its feet, half its picture higher | yes | yes | its middle |
| `size` | point | derived: its picture: the PNG's size, or its cell of props.txt | no | yes | how wide and high its picture is |
| `holder` | pokemon? | scene: who holds it (hold, wield) | yes | yes | who holds it |
| `attached_to` | thing? | scene: what it is attached to (attach) | yes | not yet (step 4) | what it hangs on |
| `flying` | bool | scene: thrown (throw, lob) | yes | yes | whether it is in the air, thrown |
| `landing` | point? | scene: where a thrown thing comes down | yes | not yet (step 4) | where it will land |
| `tip` | point? | ROM: rod_tips.txt, by Pokémon, animation and frame | yes | not yet (step 4) | the tip of a rod |
| `armed` | bool | film: the grenade recipe | yes | not yet (step 6) | whether a grenade is armed |
| `fuse_left` | duration? | film: the grenade recipe | yes | not yet (step 6) | how long before it goes off |
| `visible` | bool | scene: hidden or faded away | yes | yes | whether it can be seen |
| `opacity` | number | scene: how much of it shows | yes | yes | how much of it shows, 0 to 1 |

**`place`**

| Property | Type | Source | Live | In a line | What it is |
|---|---|---|---|---|---|
| `name` | text | ROM: backdrops.txt | no | not yet (step 4) | its name |
| `size` | point | ROM: grounds/, its tiles × 8 px | no | yes | how wide and high it is |
| `width` | distance | ROM: grounds/, its tiles × 8 px | no | yes | how wide it is (also `size.x`) |
| `height` | distance | ROM: grounds/, its tiles × 8 px | no | yes | how high it is (also `size.y`) |
| `centre` | point | derived: half its size | no | yes | its middle |
| `edges` | area | derived: its size | no | not yet (step 4) | its edges, as an area |
| `ground_at(p)` | text | ROM: grounds/ (assets::tables::grounds, engine/src/base/ground.rs) | no | yes | what the ground is there: walk or wall |
| `walkable(p)` | bool | derived: the grid, and the bodies there if collisions are on | yes | yes | whether one can stand there |
| `free_near(p)` | point | derived: the grid: the nearest free tile | yes | yes | the nearest point one can stand on |
| `path(a, b)` | list&lt;point&gt; | derived: the grid: a way round the walls | yes | yes | a way from one point to another |
| `spots` | list&lt;point&gt; | film: the decor's spots, the film's `spot` | no | yes | its spots, by name |
| `entrances` | list&lt;point&gt; | film: the decor's ways in (levels.txt, .decor) | no | yes | its ways in |
| `exits` | list&lt;point&gt; | film: the decor's ways out (levels.txt, .decor) | no | yes | its ways out |
| `zones` | list&lt;area&gt; | film: the decor's zones (.decor) | no | not yet (step 4) | its zones |
| `upper_layer_at(p)` | bool | film: the decor's upper layer | no | not yet (step 4) | whether the upper layer covers there |
| `music` | music | ROM: library/place_songs.txt | no | not yet (step 4) | its own music |
| `palette` | list&lt;colour&gt; | derived: the colours of its tileset, for a tint | no | not yet (step 4) | its colours |
| `residents` | list&lt;pokemon&gt; | film: the decor's [life] | yes | not yet (step 4) | who lives there |
| `daytime` | text | scene: the time of day | yes | not yet (step 4) | the time of day |
| `weather` | text | scene: the weather | yes | not yet (step 4) | the weather |

**`camera`**

| Property | Type | Source | Live | In a line | What it is |
|---|---|---|---|---|---|
| `centre` | point | scene: where the view is told to be (stage/camera/) | yes | yes | what the view is on |
| `zoom` | number | scene: stage/camera/ | yes | yes | how close the view is (1: as the game) |
| `view` | area | derived: 256×192 round its centre, at its zoom | yes | yes | what shows of the place |
| `follows` | pokemon? | scene: stage/camera/ | yes | yes | who the view follows |
| `gliding` | bool | scene: stage/camera/ | yes | yes | whether it glides somewhere |
| `shaking` | bool | scene: stage/camera/ | yes | yes | whether it shakes or quakes |
| `sees(x)` | bool | derived: the view and what is shown | yes | yes | whether that shows in the view |
| `to_screen(p)` | point | derived: the view | yes | yes | where a point of the place shows on the screen |
| `box` | text | scene: the dialogue box: top, bottom, none | yes | not yet (step 4) | where the dialogue box is |

**`effect`**

| Property | Type | Source | Live | In a line | What it is |
|---|---|---|---|---|---|
| `frames` | number | ROM: effects.txt, effects/ | no | read, not in a line yet (step 4) | how many frames it has |
| `duration` | duration | ROM: effects.txt: its frames' durations added | no | read, not in a line yet (step 4) | how long it lasts |
| `hit_at` | duration | ROM: effects.txt: its marked frame, else its half | no | not yet (step 4) | when it strikes |
| `size` | point | ROM: effects.txt: its cell | no | read, not in a line yet (step 4) | how wide and high it is |
| `screen_wide` | bool | ROM: effects.txt | no | read, not in a line yet (step 4) | whether it covers the whole screen (its rain) |
| `sound` | sound? | ROM: effects.txt | no | read, not in a line yet (step 4) | the sound it plays |
| `playing` | bool | scene: an effect started (`& as fx`) | yes | not yet (step 3) | whether it plays still |
| `at` | point | scene: an effect started | yes | not yet (step 3) | where it plays |
| `frame` | number | scene: an effect started | yes | not yet (step 3) | the frame it is at |

**`sound`**

| Property | Type | Source | Live | In a line | What it is |
|---|---|---|---|---|---|
| `length` | duration | ROM: measured in sound.bin, as `resources sounds` does | no | not yet (step 4) | how long it lasts |
| `playing` | bool | scene: the sounds playing | yes | not yet (step 4) | whether it plays |
| `volume` | number | scene: the sounds playing | yes | not yet (step 4) | how loud it plays |
| `pan` | number | scene: the sounds playing | yes | not yet (step 4) | from left (-1) to right (1) |

**`music`**

| Property | Type | Source | Live | In a line | What it is |
|---|---|---|---|---|---|
| `name` | text | ROM: the songs' names | no | not yet (step 4) | its name |
| `length` | duration | ROM: the song | no | not yet (step 4) | how long it lasts |
| `clock` | duration | scene: how long it has played (MUSIC_CLOCK) | yes | yes | how long it has played |
| `volume` | number | scene: the music playing | yes | not yet (step 4) | how loud it plays |

**`team`**

| Property | Type | Source | Live | In a line | What it is |
|---|---|---|---|---|---|
| `count` | number | film: its members | yes | yes | how many it has |
| `first` | pokemon | film: its members | yes | yes | its first |
| `random` | pokemon | derived: one of them, by the scene's chance | yes | yes | one of them, by chance |
| `centre` | point | derived: the middle of their feet | yes | yes | where they are, on the whole |
| `leader` | pokemon | film: its first | yes | yes | who leads it |
| `spread` | distance | derived: how far the farthest is from their centre | yes | not yet (step 4) | how far apart they are |
| `alive` | list&lt;pokemon&gt; | derived: those not knocked out | yes | not yet (step 4) | those still standing |
| `nearest(p)` | pokemon | derived: distances from their feet | yes | yes | the one nearest that point |
| `farthest(p)` | pokemon | derived: distances from their feet | yes | yes | the one farthest from that point |

**`crowd`**

| Property | Type | Source | Live | In a line | What it is |
|---|---|---|---|---|---|
| `species` | text | film: `crowd bidoof 12 area` | no | not yet (step 4) | its species |
| `area` | area | film: `crowd bidoof 12 area` | no | not yet (step 4) | where it stands |

**`task`**

| Property | Type | Source | Live | In a line | What it is |
|---|---|---|---|---|---|
| `running` | bool | scene: the task machine | yes | yes | whether it goes on |
| `done` | bool | scene: the task machine | yes | yes | whether it ended of itself |
| `stopped` | bool | scene: the task machine | yes | yes | whether it was stopped |
| `elapsed` | duration | scene: the task machine | yes | yes | how long it has gone on |
| `left` | duration? | derived: its lines' known times | yes | not yet (step 3) | how long it still lasts, when known |
| `result` | number | scene: what its recipe returned (`return n`) | yes | yes | what its recipe gave back, once it is over |
| `ends` | event | scene: the task machine | yes | not yet (step 3) | the event of its end |

**`event`**

| Property | Type | Source | Live | In a line | What it is |
|---|---|---|---|---|---|
| `happened` | bool | scene: the events tested each frame | yes | yes | whether it has happened |
| `count` | number | scene: the events tested each frame | yes | yes | how many times it has happened |
| `who` | pokemon? | scene: what made it happen | yes | yes | its subject |
| `other` | pokemon? | scene: what made it happen | yes | yes | the other one in it |
| `at` | point? | scene: what made it happen | yes | yes | where it happened |
| `time` | duration? | scene: what made it happen | yes | yes | when it happened |

**`point`**

| Property | Type | Source | Live | In a line | What it is |
|---|---|---|---|---|---|
| `x` | distance | derived: the point | no | yes | from left to right |
| `y` | distance | derived: the point | no | yes | from top to bottom |

**`vector`**

| Property | Type | Source | Live | In a line | What it is |
|---|---|---|---|---|---|
| `x` | number | derived: the vector | no | yes | across |
| `y` | number | derived: the vector | no | yes | down |
| `length` | distance | derived: the vector | no | yes | how long it is |
| `direction` | vector | derived: the vector, of length 1 | no | yes | its way, of length 1 |
| `turned(a)` | vector | derived: the vector | no | yes | turned by that angle, clockwise |
<!-- end of values -->

## Your own words: recipe files

A word of your own is a recipe in a file of its own, `library/recipes/<name>.film`: its recipes first (`define` … `end`, the comment just above each one is what it does), then a small scene that shows it, `example:` (written as `scene:`).

```text
# Bows twice, politely.
define bow_twice who:pokemon
  who bow
  wait 0.3s
  who bow
end

example: town pikachu eevee
pikachu bow_twice
eevee bow_twice
```

- A film takes the file's words with `uses bow_twice` and calls them as the language's own (`pikachu bow_twice`); it never plays the file's `example:`.
- `scene_player check library/recipes/bow_twice.film` checks the recipes and plays the example; `scene_player try` makes its sheet.
- Each name says what it wants: `who:pokemon`, `what:thing`, `time:duration`, `count:number`, `where:place` (`x y`, someone, `front_of b`…). A call that gives something else is told on the film's line that calls it.
- `gone x` of what is not on the stage takes nothing away: in a recipe, nothing is told (a recipe clears what may be there: the bazooka's `gone crosshair` after a shot with no aim); in a film's own line, a remark.
- A film that calls a word of your library without its `uses` line is told so, the line its fix. A recipe named as a word of the language (it hides it) or as a recipe of another file of your library is remarked.
- When a recipe file is written in the Workshop, the films of `library/films` that use it are checked again; those that no longer play are named in a remark on the file's first line.
- In the Workshop, the Script's menu has **New Recipe…**, and **Make a Recipe of Them…** can put the selected lines in your library. Your words show in the completion and in the help, with their doc; taking one in the completion adds its `uses` line if the film lacks it. **My Recipes**, in the Home and in the Script's "…" menu, lists your files and their recipes (`who bow_twice`, its doc): a click opens the file, its example playing; **Insert** (in the Script) writes the call and its `uses` line. The folder is yours: it is never committed.

## For agents

An agent does not see the window: it reads numbers. Every command that says something about a film also says it in **JSON**, on **one line**, with `--json`.

**The loop**:
1. write the film (`library/films/<name>.film`);
2. `scene_player analyze <name> --json`: what the language makes of it, without playing it (range, code, message, corrections as changes to the text), and its outline;
3. `scene_player check <name> --json`: what is wrong, read then played (`--no-play`: read only);
4. `scene_player state <name> 12s 30s line 40 --json` at the chosen moments: where everyone is, what can be seen of them, the camera, the box, the sounds;
5. fix it, and start again. Several questions about the same film: `scene_player server` (below), which keeps the film played.

`scene_player properties [kind] --json` (the registry), `scene_player schema --json` (each word and its forms, the grammar of values, the codes) and `scene_player resources [kind] --json` (images, items, game props, sounds, songs, fonts, Pokémon, variants, places, decors, each by the name a film writes, with its size or its length) say what you can write.

### The JSON shapes

Each answer is an object: `command` (its word), `shape` (the version of these shapes: `1`; it goes up only if a field goes away or changes meaning, an added field leaves it as it is), then its fields, **keys sorted in alphabetical order**. Seconds are seconds as seen (slow motion included), to the hundredth; a point is `[x, y]`; a colour `#rrggbb` (`#rrggbbaa` if it is not fully opaque); nothing is `null`. Paths start from the project root, with `/`.

- **A problem** (`check`): `{code, severity (error|remark|detail), source (read|play), line, column, end_column, message, closest [names], correction (the corrected line, or null), advice (what the message suggests after "→"), second, scene}`. Columns start at 1 and count letters.
- **`check`**: `{films: [{film, path, version, plays, ok, duration_s, scenes: [{number, start_s, end_s}], problems: [..], remarks: [..], details: [..]}]}`; it fails (exit code 1) if a film has a problem. `check --strict` fails too on the defects a film must never ship with (`R-PLAY-STRAYS`, `R-PLAY-BAR`, `R-PLAY-COVERED`, `R-PLAY-UNANIMATED`), each a problem then (`severity` error, its own code), never a detail; their regression films are `tests/films/defects/`.
- **`analyze`**: `{file, version, diagnostics: [{range: {start: {line, column}, end}, severity, code, message, notes, corrections: [{title, changes: [{range, text}]}]}], plan: [{kind, name, detail, line, end}]}`.
- **`state`**: `{film, duration_s, moments: [M]}`, and each moment `M`: `{asked, image, second, scene, line, place, cameras: [{name, center, zoom, screen, follows, kept, glides}], box: {shown, upper, line_said}, bars, sound: {music, ambient, sounds: [{sound, name, volume, pan, loop}], recent: [{sound, volume, pan, since_s}]}, tracks: [P], nodes: [N], tasks: [T]}`, each task `T`: `{name, parent, state, line, elapsed_s}`, and each track `P`: `{node, property, t, duration, value, keys, mode (once, loop, pingpong), route, ends}` (`t`, `duration` in seconds).
  Each node `N`: `{ref (m25, node:name, halo:0…), name, kind, properties: {name: value, … every property of its kind, resolved by the registry}, screen: {rect [x, y, w, h], in_frame, visible, covered, covered_by_nodes, covered_by_box, size [w, h], edges {left, upper, right, lower}}, body: {pose, walk, runs, to, statuses, hp}, parent, inherits, world: {position, angle, scale, opacity}, effects: [name]}` (`body` for a body or a thing; `parent` and `inherits`: what it hangs from and what it takes from it, `null` otherwise; `world`: as it is drawn, its parents counted; `effects`: `outline`, `glow`...).
  **What is on screen**: `rect` is in screen pixels (256×192 today), the rectangle holding what is drawn (a body: its given size, on its feet, raised by its height); `visible`: in frame, not hidden, with an opacity above 0; `covered`: the share of what is in frame that is hidden by the nodes in front of it (bodies, things and clearly visible images, in today's order: bodies by their feet, then images) or by the dialogue box, counted on a grid of points; `edges`: the distance to each edge (negative: it goes past it). The caption has no `rect`.
- **`timing`**: `{film, duration_s, without_playing, from_s, at_s, lines: [{line, start_s, end_s, start_frame, end_frame, at_least, track, thread, place: {kind: after|with|at|when, to}, duration: {kind: known|event, frames, waits?}, cause, text}], moves: [{who, how, start_s, end_s}], tasks: [{name, parent, start_s, end_s, state, line}], then}`; with no moment, the whole film; one or two moments, what plays there; `--why N`: `{film, why, chain: [{line, start_s, end_s, at_least, cause}]}`. The server answers the same.
- **`cast`**: `{film, scenes: [{number, place, roles: [{name, lines_said, beats}], crowd, story, silent}], whole_film: [{name, lines_said, beats}]}`.
- **`usages`**: `{word, total, files: [{path, film, lines: [{line, text}]}]}`.
- **`diff`**: `{film, since, state (new|same_text|same_engine|changed), scenes: [{number, place, state, removed, added}]}`.
- **`properties`**: `{kinds: [{name, properties}], properties: [{name, type, choices, unit, unit_written, default, default_written, advised, floor, animatable, kinds, doc}]}`.
- **`schema`**: `{language_version, header, reserves, words: [{word, family, forms, written}], engine: [{name, forms}], genres: [{name, says}], values: {types, units, durations, distances, angles, factors, parts, per_second, colours, points, relative, words, merges}, old_forms: [{old, new, since_version, why}], codes: [{code, says}]}`.
- **`resources`**: `{kinds: {images: [{name, file, size, images}], sounds: [{name, number, when, duration_s, own}], …}}`; the game's sounds are measured only when asked for alone (`resources sounds`).

### The server

`scene_player server` stays open: **one JSON request per line** on its input, **one JSON answer per line** on its output (a request can also be written as words: `state 32s`). The loaded film is compiled and played once, and kept as it stands every 5 seconds: a moment asked for starts again from the last one kept before it, not from the start.

```text
{"command":"load","film":"example"}                  a name, or a path
{"command":"load","text":"scene: beach pikachu\n…","name":"trial"}
{"command":"analyze"}      {"command":"check"}       {"command":"check","play":false}
{"command":"state","t":"32s"}                            t: "32s", 32, "line 90", "scene 3 end", or a list
{"command":"timing"}       {"command":"timing","t":["30s","40s"]}
{"command":"image","t":"32s","path":"target/films/x.png"}
{"command":"properties","kind":"halo"}   {"command":"schema"}   {"command":"resources","kind":"sounds"}
{"command":"quit"}
```

Each answer is the command's own `--json` answer, with `"ok": true`; a refused request: `{"command", "shape", "ok": false, "code", "message"}` (`E-SERVER-REQUEST`, `E-SERVER-COMMAND`, `E-SERVER-NO-FILM`, `E-SERVER-FAILED`). An `id` given in the request is given back in the answer. `load` answers `{film, path, duration_s, scenes, points_kept}`, `image` `{path, second, size}`.

### One language

The language has one version, today's: a word renamed is renamed everywhere, no old form is read. A word not known is told with the nearest names.

### Values, nodes, properties

The grammar of values (durations, pixels, angles, factors, shares, colours, points, relative values) is in "Nodes and properties" above, and `schema --json` gives it (`values`). Every node and every property is in the registry (`engine/src/props/`): the "Properties" table above, `properties --json`, and the `properties` of each node in `state --json` are drawn from it.

### The codes

Every problem has its code, a stable one: `E-…` an error (the film does not play as written), `R-…` a remark (it plays as asked, worth a look). A code is never renamed nor changes meaning; whatever has no code of its own yet gets `E-READ` or `R-READ` (read); whatever the game sees, `R-PLAY-<kind>`.

<!-- codes: written by scene_player/src/commands/server.rs, from each block's codes -->
| Code | What it says |
|---|---|
| `E-PROP-UNKNOWN` | no property has this name (the nearest are given) |
| `E-PROP-KIND` | this kind of node does not have this property |
| `E-VALUE-MISSING` | a property without its value |
| `E-VALUE-TYPE` | a value that is not of the property's type |
| `E-VALUE-IMPOSSIBLE` | a value no node can take: not a finite number, a negative size |
| `E-NODE-UNKNOWN` | no node of the scene has this name |
| `E-NODE-KIND` | no kind of node has this name |
| `E-NODE-TAKEN` | this name is already someone's or something's in the scene |
| `E-ATTACH-KIND` | this node does not attach (the caption, an emitter, a crowd) |
| `E-ATTACH-LOOP` | a node attached to itself, or to a node already hanging on it |
| `E-RIG-FILE` | a rig's file not found or not readable |
| `E-RIG-LINE` | a wrong line in a rig's file (its line is given) |
| `E-CHARACTER-SHEET` | a character's sheet not found, or its cells wrong |
| `E-CHARACTER-ANIM` | a character's animation wrong: its cells, its pace, its row |
| `E-TRACK-PROP-STILL` | a track of a property that does not animate (set sets it at once) |
| `E-EASE-UNKNOWN` | an unknown ease (the “Eases” list in film/FILMS.md) |
| `R-TRACK-ENDLESS` | a looping track never ends: the film does not wait for it (“&”, “stop anim”) |
| `E-TRACK-FORM` | a badly formed anim or keys line: <prop> [from] -> <to> in 2s |
| `E-TRACK-KEY` | an unreadable key of a keys block: <t> <value> [ease] |
| `E-PATH-UNKNOWN` | a path no “path” line made |
| `E-PATH-POINTS` | the points of a path: x y, x y, … (two at least) |
| `R-OUT-OF-RANGE` | a value outside what the registry advises, played as it is |
| `E-READ` | what reading finds wrong, with no code of its own yet |
| `R-READ` | what reading notes, with no code of its own yet |
| `E-ORDER` | a line written the word first, said of someone: who acts comes first |
| `E-OLD-WORD` | a word of the old vocabulary: the form that says it now |
| `R-USES` | a word of an optional family in a film that does not take its library in (uses dungeon, guild, fishing) |
| `E-DS-WORD` | in a film for ds: a word the DS has nothing for, with how to write it another way |
| `R-DS-LOSS` | in a film for ds: a word that exports with less than the film shows, what it loses |
| `E-DS-ACTORS` | in a film for ds: more than 21 Pokémon at once in a scene, who would be left out |
| `R-DS-SPRITES` | in a film for ds: more species in a scene than their sprites have room for (about 930 KB): the scene split at a moment, else the least needed left out |
| `E-DS-PLACE` | in a film for ds: a place that is neither a map of Explorers of Sky's nor a decor of yours |
| `E-DS-HERO` | in a film for ds: the hero or the partner, before the player chose them |
| `R-DS-ZOOM` | in a film for ds: a zoom, or a frame wider than the screen: Sky has no zoom |
| `R-DS-SPECIES` | in a film for ds: a Pokémon or form SpriteCollab adds with no sheets in the data to put in the ROM: drawn as its base species or a stand-in |
| `R-DS-LEFT` | in a film for ds: what the export leaves out: an engine's command with no DS operation (not on an item, which is shown) |
| `E-NOT-YET` | read and checked, not played yet: a construct or a value of the language v3, the step that brings it said |
| `E-TYPE` | a value of another type than the one wanted there (the fix when one fits) |
| `E-TIME-IN-EXPR` | a recipe that lasts called in a calculation: only instant ones are |
| `E-STOP-TIME` | a line that lasts in an on stop block: it tidies up at once |
| `E-EVENT` | an event the language does not know |
| `E-IT` | it outside where, sorted by, nearest |
| `R-UNIT` | in a recipe, a bare number where a distance is wanted, taken as pixels |
| `E-DEPTH` | a recipe calling recipes, or itself, more than 64 deep: the chain of calls told |
| `R-HIDES` | a recipe named as a word of the language: the word is hidden in that film |
| `E-SERVER-REQUEST` | server: a line that is not a request |
| `E-SERVER-COMMAND` | server: no command of this name |
| `E-SERVER-NO-FILM` | server: no film loaded (load one first) |
| `E-SERVER-FAILED` | server: the request failed (its message says why) |
| `R-PLAY-VIEW` | who speaks is out of the picture, or hidden by the box |
| `R-PLAY-ABSENT` | the one spoken to is not in the picture |
| `R-PLAY-WALL` | a body at rest inside the backdrop |
| `R-PLAY-ON` | two bodies at rest on one another |
| `R-PLAY-STUCK` | a walk that does not move forward |
| `R-PLAY-THROUGH` | a walk through the backdrop |
| `R-PLAY-FAST` | a line gone before it could be read |
| `R-PLAY-POPS` | someone appears or disappears all at once, in the picture |
| `R-PLAY-SOUND` | a sound waited for whose length is not known |
| `R-PLAY-FRAME` | the shot or the fight keeps someone who stays out of the picture |
| `R-PLAY-FIELD` | someone of the crowd on a fight's field |
| `R-PLAY-THING` | a thing put inside the backdrop |
| `R-PLAY-CUT` | a large body cut by the edge of the picture |
| `R-PLAY-CROWD` | the crowd, placed otherwise than written |
| `R-PLAY-LINE` | what the game notes about a line |
| `R-PLAY-ITEM` | an item held or put otherwise than written |
| `R-PLAY-PAINTED` | a variant shown from a side it is not painted from |
| `R-PLAY-PLACE` | a place found otherwise than written |
| `R-PLAY-STRAYS` | someone walks out of the picture and stays there, never gone (no exit, fade or smoke) |
| `R-PLAY-BAR` | a bar of life shows over one fainted, fading out or gone |
| `R-PLAY-COVERED` | a thing held covers most of who holds it |
| `R-PLAY-UNANIMATED` | an animation its sprite does not have, or a way with no steps: its idle shows |
| `R-OVERTAKEN` | two tasks order the same channel of one actor in the same frame (moving, looking, a pose, speaking): the first is overtaken at once |
| `R-NEVER` | a `when` whose event never happened in its scene, as it played: its lines never played |
| `R-CUT-TASK` | a task cut at its scene's end while it moved someone on the screen: its move stopped where it was |
| `R-PLAY-CLIMBS` | someone slides far up the screen on the ground as if rising: drawn behind what stands lower, under the place's top (rise, shift … high, fly) |
| `R-PLAY-HIDDEN` | who speaks is hidden more than half, by the decor's top (a roof, a crown) or by someone or something in front of them |
| `E-PLAY-PLACE` | a place the scene does not find as written |
| `R-PLAY-OTHER` | what the game sees, of another kind |
<!-- end of codes -->

## Making it look good
- The view stays above the dialogue box, but a character on the left can end up under the portrait: look at the contact sheet, and place them by hand if needed.
- Few colour veils: keep `tint` for real nights.
- No zooming in: wide views look better.
- Short, natural lines, as between friends, with reactions rather than set phrases.

## All the words

Every word of a film, its forms, the file that reads it (`film_core/src/verbs/<file>.rs`, `verbs/moving/body.rs` for `body`, `film_core/src/text/` for `text`, `engine`: an engine command, by its name) and what it writes for the engine (see `engine/docs/COMMANDS.md`).

**The forms**: each word has its own in its line of `WORDS`, in its family's file (`film_core/src/verbs/`, the engine commands in `engine.rs`), and a single reader, `film_core/src/grammar.rs`. Each line of a film must fit one of its word's forms, otherwise `check` says which ones and what is missing ("“pikachoo walk to 300 120”: “pikachoo” is not someone of the scene"). When several families share a word, the form decides: `pikachu ride lapras` (riding), `pikachu rise 24 0.3s` (the engine). An engine command is written in a film only if the language has its form; `>` in front of a line, for debugging only. The notation: `who:pokemon` (someone of the scene), `*who` (one or more), `where:place` (`x y`, someone, `front_of b`, `left_of b`, `between a b`, `3 tiles from b`, `tile 12 7`, a spot), `d:duration` (`1.5s`, `6f`), `n:number`, `word`, `thing...` (one word or more), `text...` (the rest), `rest...` (the end that the word reads itself), `a|b` (one of these words), `[...]` (optional). Recipes are written in the same notation, with default values on top (`turns=4`).

Tests (`film/src/tests/docs.rs`) check that this table is the code's, that each word has its forms, that the `film` skill mentions every word, and that `COMMANDS.md` mentions every command a film writes.

<!-- words: written by film/src/tests/docs.rs -->
| Word | Forms | Read in | Time | Written for the engine |
|---|---|---|---|---|
| `title` | `title text...` | `text` | instant | typecaption before the first scene |
| `scene` | `scene place:word text...` | `text` | instant | scene, backdrop, ground, spread |
| `transition` | `transition kind:fade\|white\|boss\|wipe\|iris\|cut` | `text` | instant | how the next scene comes: whitein, iris, wipe, fadein (and their way out); with in or out, now (verbs/pictures.rs) |
| `define` | `define name:word text...` | `text` | instant | nothing: its lines in the place of its name |
| `repeat` | `repeat n:number` | `text` | instant | nothing: its lines so many times |
| `else` | `else` | `text` | instant | else: the other branch of if … endif (engine commands) |
| `end` | `end text...` | `text` | instant | closes a block (define, repeat, fight directed), or the last one open: a picture's shot, dimensional_scream, memory, choice, fight |
| `go` | `go moment name:text...`; `go scene name:word` | `story` | by the line | on to another moment of the film (its label; in another scene, that scene, then the moment), or another scene from its start (gotoscene) |
| `think` | `who:pokemon think text...` | `acting` | by the line | a line thought, in the box, its portrait (face), its words in brackets |
| `narrate` | `narrate text...` | `acting` | by the line | narrate: words of no one's in the box; narrate screen: words on the screen, centred; narrate sign: a sign read, centred in the box |
| `box` | `box auto` | `acting` | by the line | boxside auto: where it hides no speaker, as the game does: at the foot of the screen, at the top for a line of one standing low |
| `vanish` | `who:pokemon vanish [smoke\|fade\|flash\|vision]` | `acting` | by the line | gone in the game's smoke, a fade (by default), a flash or a vision |
| `plane` | `who:word plane ground\|scene\|sky` | `acting` | by the line | the plane he is drawn on: ground (lying under everyone), scene (among the others by his feet, as by default), sky (over everyone and over the decor's top) |
| `shift` | `who:pokemon shift by dx:number dy:number [high h:number] [in d:duration]`; `who:pokemon shift [to] where:place [high h:number] [in d:duration]` | `acting` | by the line | slides there, still looking the same way: go, sliding; high: rising (or coming down) to that height over the ground on the way, its shadow left on the ground: rise |
| `jump` | `who:pokemon jump [to] where:place [height h:number]`; `who:pokemon jump height h:number`; `who:pokemon jump` | `acting` | by the line | a leap of his body, higher than a hop: on the spot, or to a place, so high |
| `hop` | `who:pokemon hop [happy\|surprised\|angry] [times n:number]` | `acting` | by the line | the game's hop: his Hop animation; happy, surprised, angry: its emote and its sound (angry: two) |
| `follow` | `who:pokemon follow off` | `acting` | by the line | follow -: stops following |
| `chase` | `who:pokemon chase off` | `acting` | by the line | stop: stops chasing |
| `flee` | `who:pokemon flee from other:pokemon [to where:place]` | `acting` | by the line | runs away from the other: to a place, or a little way |
| `wander` | `who:pokemon wander off` | `acting` | by the line | roams 0: stops wandering |
| `face` | `who:pokemon face away [fast\|slow]`; `who:pokemon face to:word [fast\|slow]`; `who:pokemon face where:place [fast\|slow]` | `acting` | by the line | turns that way, to someone, to a point (face a 300 200, face a (b.x) (b.y), face a p), or round (away); fast: at once; slow: through each way in between, a step every few frames (turnslow) |
| `look` | `who:pokemon look around` | `acting` | by the line | the game's look around: a glance one way, the other, back |
| `nod` | `who:pokemon nod [times n:number]` | `acting` | by the line | his Nod animation, so many times |
| `shake_head` | `who:pokemon shake_head` | `acting` | by the line | the game's head shake: quick turns of the head, one way, the other, back |
| `pose` | `who:pokemon pose off`; `who:pokemon pose name:word [once\|loop\|hold]` | `acting` | by the line | one of his sprite's animations by a clear name: once, again and again, or held at its end; off: standing |
| `sit` | `who:pokemon sit [once\|loop\|hold]` | `acting` | by the line | sits down and stays sitting: his Sit animation (else lying, else asleep); once, again and again (loop) or held (hold) |
| `lie_down` | `who:pokemon lie_down [once\|loop\|hold]` | `acting` | by the line | lies down and stays there: his Laying animation (else asleep); once, again and again (loop) or held (hold) |
| `headbutt` | `who:pokemon headbutt [once\|loop\|hold]` | `acting` | by the line | a butt of the head: his Head animation (else his Attack); once, again and again (loop) or held (hold) |
| `stagger` | `who:pokemon stagger [once\|loop\|hold]` | `acting` | by the line | loses his balance and stays unsteady: his LostBalance animation (else Pain, else Hurt); once, again and again (loop) or held (hold) |
| `bow` | `who:pokemon bow [once\|loop\|hold]` | `acting` | by the line | a bow: his Bow animation (else a nod); once, again and again (loop) or held (hold) |
| `dance` | `who:pokemon dance [once\|loop\|hold]` | `acting` | by the line | a little dance: his Dance animation (else a twirl, a spin, a hop); once, again and again (loop) or held (hold) |
| `twirl` | `who:pokemon twirl [once\|loop\|hold]` | `acting` | by the line | twirls round: his Twirl animation (else a spin); once, again and again (loop) or held (hold) |
| `show_off` | `who:pokemon show_off [once\|loop\|hold]` | `acting` | by the line | a showy pose, as to an audience: his Appeal animation (else his proud pose, a hop); once, again and again (loop) or held (hold) |
| `withdraw` | `who:pokemon withdraw [once\|loop\|hold]` | `acting` | by the line | hides in his shell or curls up, and stays so: his Withdraw animation (else a cringe, Pain, Hurt); once, again and again (loop) or held (hold) |
| `shake_off` | `who:pokemon shake_off [once\|loop\|hold]` | `acting` | by the line | shakes his whole body, as to shake off water or dust: his Shake animation (else a wiggle, a hop); once, again and again (loop) or held (hold) |
| `rear_up` | `who:pokemon rear_up [once\|loop\|hold]` | `acting` | by the line | rears up: his RearUp animation (else his proud pose, a charge); once, again and again (loop) or held (hold) |
| `hover` | `who:pokemon hover [once\|loop\|hold]` | `acting` | by the line | hovers in place, again and again: his Hover animation (else floating, standing); once, again and again (loop) or held (hold) |
| `flap` | `who:pokemon flap [once\|loop\|hold]` | `acting` | by the line | flaps about: his FlapAround animation (else hovering, floating, a hop); once, again and again (loop) or held (hold) |
| `swell` | `who:pokemon swell [once\|loop\|hold]` | `acting` | by the line | swells up, puffed: his Swell animation (else a deep breath, a charge); once, again and again (loop) or held (hold) |
| `sing` | `who:pokemon sing [once\|loop\|hold]` | `acting` | by the line | sings: his Sing animation (else his cry, a deep breath, a nod); once, again and again (loop) or held (hold) |
| `yawn` | `who:pokemon yawn [once\|loop\|hold]` | `acting` | by the line | a yawn: his Yawn animation (else a deep breath, a nod); once, again and again (loop) or held (hold) |
| `stand_up` | `who:pokemon stand_up [once\|loop\|hold]` | `acting` | by the line | gets up from lying or sitting: his StandingUp animation (else waking, a hop); once, again and again (loop) or held (hold) |
| `punch` | `who:pokemon punch [once\|loop\|hold]` | `acting` | by the line | a punch: his Punch animation (else a jab, his Attack); once, again and again (loop) or held (hold) |
| `stomp` | `who:pokemon stomp [once\|loop\|hold]` | `acting` | by the line | stamps the ground: his Stomp animation (else a rumble, a landing, a hop); once, again and again (loop) or held (hold) |
| `tail_whip` | `who:pokemon tail_whip [once\|loop\|hold]` | `acting` | by the line | wags his tail at someone: his TailWhip animation (else his Attack); once, again and again (loop) or held (hold) |
| `lick` | `who:pokemon lick [once\|loop\|hold]` | `acting` | by the line | a lick: his Lick animation (else eating, his Attack); once, again and again (loop) or held (hold) |
| `focus` | `who:pokemon focus [once\|loop\|hold]` | `acting` | by the line | gathers his power, a special attack's stance: his SpAttack animation (else a charge); once, again and again (loop) or held (hold) |
| `sleep` | `who:pokemon sleep off` | `acting` | by the line | awake: his Wake animation, the sleep's mark gone |
| `hurt` | `who:pokemon hurt [hard] [back n:number]` | `acting` | by the line | his Pain animation, knocked back the way he looks; hard: further, the view shaking |
| `tremble` | `who:pokemon tremble off`; `who:pokemon tremble` | `acting` | by the line | trembles until told off |
| `fall` | `who:pokemon fall [over\|back\|trip]` | `acting` | by the line | falls and stays down: his Tumble (over), TumbleBack (back) or Trip animation |
| `faint` | `who:pokemon faint off`; `who:pokemon faint` | `acting` | by the line | his Faint animation, held, until he gets up (off: his Wake animation) |
| `emote` | `who:pokemon emote off`; `who:pokemon emote kind:word [silent]` | `acting` | by the line | an emote balloon of the game over him, with its sound (silent: none); off: none |
| `set` | `set flag:word off`; `set flag:word value:number`; `set flag:word` | `game` | by the line | the game's flag is up (1): the game keeps it once the film ends; in a choice's option, the choice told to the game: set |
| `player` | `player who:pokemon [followed by friend:pokemon]` | `game` | instant | only in a place's scene the game makes: the player steers him with the arrows (Enter: talk, Shift: run), the camera follows him, the friend follows him; M or X: the game's menu: control, collisions, camera, follow |
| `dialogue` | `dialogue who:pokemon` | `game` | instant | only in a place's scene the game makes: dialogue who … end, what plays when the player talks to him (Enter in front of him), then exploring goes on: ontalk, label, return |
| `explore` | `explore` | `game` | by the line | only in a place's scene the game makes: the player explores, the scene waits until he talks to someone or takes a way: roam |
| `game` | `game words...` | `game` | by the line | only in a place's scene the game makes: the scene holds and the game is told (game talk kecleon, game menu) |
| `way` | `way x:number y:number width:number height:number words...` | `game` | instant | only in a place's scene the game makes: walking into that rectangle (its corner x y, its width and height, as a decor's exit or zone) tells the game (way 600 240 32 16 go port east): door |
| `bite` | `bite [strong\|nibble]` | `fishing` | by the line | a fish takes the bait of the line in the water (the last cast): the recipe bite <who> (strong: yanked under; nibble: it only touches) |
| `cast` | `who:pokemon cast at target:place`; `who:pokemon cast` | `fishing` | by the line | his cast (Swing, on a fisher's variant), the line flies out, the bobber lands on the water there (or before him) |
| `throw` | `who:pokemon throw line [to\|on] [target:place]`; `who:pokemon throw water [to] target:place` | `fishing` | by the line | throw a line to x y (or on b), the fisher; throw a water to b, a swimmer: jump, particles drops |
| `jump` | `jump school x:number y:number [n:number] [left]`; `who:pokemon jump water x:number y:number`; `who:pokemon jump water [rest...]`; `who:pokemon jump wave` | `fishing` | by the line | jump a water x y: a fish leaps out of the water; jump school x y [n] [left]: a school; jump a wave: a swimmer over a wave |
| `release` | `who:pokemon release [catch:word] [x:number y:number]` | `fishing` | by the line | popup, hop of the catch to the water, particles drops and rings, gone, emote |
| `stairs` | `stairs take *who [floor n:number [up]]`; `stairs [where:place]` | `dungeon` | by the line | the game's stairs laid there (on the right if not said): put, under the bodies; take: the team goes up them, the floor ends |
| `trap` | `trap off`; `trap kind:word on who:pokemon`; `trap who:pokemon kind:word` | `dungeon` | by the line | the game's trap under him: put, appear, sound, battlelog, and what it does |
| `ambush` | `ambush *foes on who:pokemon` | `dungeon` | by the line | battlelog, sound, quake; each: put around him, falls from above in its dust, emote |
| `shop` | `who:pokemon shop buy thing...`; `who:pokemon shop goods...` | `dungeon` | by the line | the items laid out in rows before the shopkeeper: put, thing; battlelog |
| `steal` | `who:pokemon steal thing...` | `dungeon` | by the line | picks up without paying; the shopkeeper: emote, tremble, quake, popup, sound, battlelog |
| `job` | `job take\|done\|fail name:text...` | `guild` | by the line | take: cutaway job_board, narrate, jingle; done: music mission_accomplished, narrate; fail: narrate |
| `put` | `put object what:thing...` | `things` | by the line | put object: find, put, thing |
| `shift` | `shift thing:word [to] where:place [high h:number] [in d:duration]` | `things` | by the line | find, go, rise |
| `open` | `open thing:word` | `things` | by the line | anim, sound |
| `close` | `close thing:word` | `things` | by the line | pose image 1, sound |
| `sound` | `sound name:word off`; `sound name:thing... at d:duration`; `sound name:thing... on who:pokemon`; `sound name:thing...` | `heard` | by the line | sound, movesound, playsound; after (at 12), onhit (on a); [left|right|pan n] [from who] [volume n] [pitch n] [loop] [as name] [in d] |
| `music` | `music off [fade d:duration]`; `music name:word fade d:duration [volume v:number]`; `music name:word volume v:number`; `music name:word from d:duration`; `music name:word [d:duration]` | `heard` | by the line | music, musicfrom (from 12s), fademusic (off fade 2s), a song coming in (fade 2s), its volume; a sound of ours: music own: |
| `jingle` | `jingle name:word` | `heard` | by the line | jingle: a little tune of the game by its name (item, treasure, reward, place, episode, news) or number |
| `frame` | `frame free`; `frame members... snap`; `frame members... [follows]` | `view` | by the line | frame, waitcam; keepframe (follows); camera (snap: at once); a place: pan |
| `glide` | `glide to where:place [in d:duration]`; `glide where:word [d:duration]` | `view` | by the line | pan to someone or a place, slowly at its ends |
| `moment` | `moment title:text...` | `view` | by the line | nothing for the engine: a moment of the scene (moment: title), and one framing alone in it |
| `daytime` | `daytime moment:word [stars] [d:duration]` | `sky` | by the line | light (morning, day, evening, night; dawn); tint (18h30); stars: the stars twinkling (weather sparkles) |
| `status` | `who:pokemon status off`; `who:pokemon status stat:word up\|down`; `who:pokemon status kind:word` | `sky` | by the line | status: the game's status icon over him (sleep, burn, poison, frozen, confused, cringe…), off: none; a stat up or down: the game's own arrows (effect) |
| `weather` | `weather off`; `weather kind:rain\|snow\|sand\|fog\|hail\|sun [heavy]` | `sky` | by the line | weather: the game's weather over the scene (heavy: under a storm's light), off: fair again |
| `effect` | `effect move:thing... from source:place to target:place [in d:duration]`; `effect move:thing... on target:place`; `effect move:thing... at target:place`; `effect who:pokemon [n:number]` | `effects` | by the line | moveeffect, bolt (on a); moveshot (from a to b) |
| `flash` | `flash colour:word at after:duration`; `flash colour:word [d:duration]`; `flash` | `effects` | by the line | flash; after (at 12); alone, white with the game's shock |
| `shake` | `shake off`; `shake [soft\|hard] [d:duration]` | `effects` | instant | shake: the view shakes up and down until shake off (or for so long) |
| `tremble` | `tremble screen strength:number d:duration [weak\|strong]`; `tremble thing... strength:number [d:duration]` | `effects` | by the line | tremble screen: quake |
| `aura` | `aura on who:pokemon`; `aura off who:pokemon` | `effects` | by the line | an ambience of his kind's type, never by itself, in sharp pixels: a fire kind's cinders about him (emitter), a spark off an electric kind angry, a drop off a water kind scared, leaves off a grass kind dancing (particles); off: none |
| `fight` | `fight *side_team vs *others [duel\|double\|relay] [boss] [level] [n:number] [winner wins:pokemon]`; `fight directed *side_team against *others [level] [n:number] [winner wins:pokemon]`; `fight directed rest...`; `fight who:pokemon lv:number hp:number against other:pokemon hp2:number`; `fight who:pokemon lv:number hp:number [floor:word]` | `fights` | by the line | fight open (bars, log); fight directed: fight directed |
| `join` | `who:pokemon join [team]` | `fights` | by the line | emote, jump, the game's sentence |
| `attack` | `who:pokemon attack move:thing... at target:pokemon`; `who:pokemon attack move:thing...` | `fights` | by the line | face, move (the move's own animation and effects, its sound), recoil and the Hurt pose of the target on the frame his sprite marks for the blow (else after 24 frames) |
| `use` | `who:pokemon use move:thing... on target:pokemon`; `who:pokemon use move:thing... at x:number y:number`; `who:pokemon use move:thing...`; `who:pokemon use on target:pokemon`; `who:pokemon use at x:number y:number`; `who:pokemon use` | `fights` | by the line | a move out of a fight: face, move (his own animation, the move's effects and sound, on him, at the point or on no one; they leave on the frame his sprite marks for the blow); no knock back, no hurt; no move, or `its move`: one his kind learns by his level, of his type if it can |
| `evolve` | `who:pokemon evolve into:pokemon`; `who:pokemon evolve` | `fights` | by the line | do evolution, the game's sentence; no form: the next of his family (the game's evolutions); one not of his family, remarked |
| `transform` | `who:pokemon transform back`; `who:pokemon transform into its next form`; `who:pokemon transform into form:pokemon` | `fights` | by the line | _change, mimic, _changed (the evolution's light, no sentence): he looks like the other, his name and his lines his own; its next form: the next of his family; back: as he was |
| `mega_evolve` | `who:pokemon mega_evolve back`; `who:pokemon mega_evolve x`; `who:pokemon mega_evolve y`; `who:pokemon mega_evolve` | `fights` | by the line | _mega, disguise, _mega_done (no slowing, about two seconds): his stone glints, two rainbow strands wind round him, he goes white, a flash of four frames, a burst of the rainbow, his mega form (x or y: Charizard's, Mewtwo's) with its portraits, its cry; his name and his lines his own; back: white, a flash, himself again; a kind with no mega form, remarked |
| `roar` | `who:pokemon roar [hard]` | `fights` | by the line | the game's roar, the view shaking (hard: harder), the sprite's own Roar animation, else its Charge and a rise |
| `charge` | `who:pokemon charge move:thing...`; `who:pokemon charge` | `fights` | by the line | his Charge animation, the game's stats-up shine and its sound, held a beat; a move told: his next attack with it lands with a flash and a hard shake |
| `dodge` | `who:pokemon dodge [left\|right\|back]` | `fights` | by the line | a quick hop aside (back by default) with his Hop animation; right after an attack at him, or right before one, it misses: no knock back, "Missed!" |
| `give` | `from:pokemon give thing... to other:pokemon`; `give thing... from:pokemon to:pokemon` | `items` | by the line | give |
| `hold` | `who:pokemon hold thing...` | `items` | by the line | putnear, thing, hold (or approach and hold if it lies on the ground): between his hands, as the game's points have them on each frame |
| `drop` | `who:pokemon drop at what:place`; `who:pokemon drop [thing...]` | `items` | by the line | hold off, fall (at a place: set there, a little hop) |
| `eat` | `who:pokemon eat [thing...]` | `items` | by the line | anim Eat, scale, gone, emote |
| `throw` | `who:pokemon throw thing... at target:place [straight]`; `who:pokemon throw thing... [to] target:pokemon [straight]` | `items` | by the line | throw a Apple to b: face, hold off, throw, then catch or miss; `straight`: tight and fast, at the height of the hands (a shot) |
| `swim` | `who:pokemon swim from x0:number y0:number [to] x:number y:number [slow\|slowly\|fast] [in time:duration]`; `who:pokemon swim [to] where:place [slow\|slowly\|fast] [in time:duration]`; `who:pokemon swim [here]` | `swimming` | by the line | in the water: sink (a good part of him under it, its line waving), float (a little bob), flies (straight across the water); to a place: turned to it, goes there, rings in his wake and where he stops (on the ground: he walks to the water's edge on his way, jumps in with a splash); from x y: he comes in from there |
| `dive` | `who:pokemon dive [at] where:place`; `who:pokemon dive` | `swimming` | by the line | jump, a splash (drops, rings), sinks under the water, opacity 0, bubbles; at: swims there first |
| `plunge` | `who:pokemon plunge [at] where:place`; `who:pokemon plunge` | `swimming` | by the line | dive, the same |
| `surface` | `who:pokemon surface [at] where:place`; `who:pokemon surface` | `swimming` | by the line | up again from under the water (there, if told): rises through it, a splash (drops, rings) |
| `get_out` | `who:pokemon get_out [to] where:place`; `who:pokemon get_out` | `swimming` | by the line | out of the water: a splash, hop onto the shore there (the nearest free ground; beside, if not told), walking again (lands) |
| `fly` | `who:pokemon fly [to] where:place [height h:number] [slow\|slowly\|fast] [in time:duration]`; `who:pokemon fly [height h:number]` | `flying` | by the line | flies (straight, over the walls), rise so high (24 pixels; height h), float (a bob), wings; to a place: turned to it, goes there in the air |
| `take_off` | `who:pokemon take_off [height h:number]` | `flying` | by the line | fly, the same |
| `land` | `who:pokemon land [at\|to] where:place`; `who:pokemon land` | `flying` | by the line | flies there first, if told; float off, rise 0 (down), its landing (HitGround); on the ground again (lands) |
| `ride` | `who:pokemon ride on mount:pokemon [back\|head] [high h:number] [behind b:number]`; `who:pokemon ride mount:pokemon [h:number] [b:number]`; `who:pokemon ride vehicle:thing [in] [seat s:number] [ahead a:number]` | `riding` | by the line | face, throw onto it, ride: on its back (as high as its middle, by the game's points) or its head; he follows his mount, turns with it as it goes, rises and sinks with it (its back or head on each frame, by the game's points); high, behind: so many pixels up, behind its middle; a heavy rider sinks his mount 1 to 3 pixels (the game's weights), one much heavier is remarked; a thing (a picture of ours drawn pointing right, `moto`, `tank`): his vehicle (`vehicles`), he sits on its seat (in it, a tank's turret: `in`), as high as its picture and his body say; seat, ahead: by hand |
| `get_off` | `who:pokemon get_off [to] x:number y:number`; `who:pokemon get_off [to] where:place`; `who:pokemon get_off` | `riding` | by the line | ride off, hop down: there, or beside his mount |
| `dismount` | `who:pokemon dismount [to] x:number y:number`; `who:pokemon dismount [to] where:place`; `who:pokemon dismount` | `riding` | by the line | get_off, the same |
| `carry` | `who:pokemon carry what:pokemon` | `riding` | by the line | face, throw onto him, ride over his head (as high as his head, by the game's points): carried wherever he goes, turned with him |
| `put_down` | `who:pokemon put_down what:pokemon [to] x:number y:number`; `who:pokemon put_down what:pokemon [to] where:place`; `who:pokemon put_down what:pokemon` | `riding` | by the line | ride off, hop down: there, or before him |
| `drive` | `who:pokemon drive to x:number y:number [slow\|fast] [wheelie] [in time:duration]`; `who:pokemon drive to other:pokemon [slow\|fast] [wheelie]`; `who:pokemon drive off left\|right [slow\|fast] [wheelie]` | `vehicles` | by the line | turned that way, the recipes _rev and _parked (the engine's roar, a shake of a pixel, crisp dust behind), he slides there on his vehicle as a run or a walk would take him (no steps); to someone: before him (_drive_up); off: out of the picture by that side, and gone with it; wheelie: on its back wheel all the way |
| `wheelie` | `who:pokemon wheelie [on\|off]` | `vehicles` | by the line | the recipe _wheelie: his vehicle rears on its back wheel (25°), he leans back with it (15°), the way he faces; off: down on both wheels |
| `cannon` | `who:pokemon cannon at target:pokemon`; `who:pokemon cannon at x:number y:number` | `vehicles` | by the line | the recipe _cannon: his tank turns to the target, rocks back, a puff of black smoke at the muzzle, the shell flies from the cannon's end and blows up as the bazooka's rocket |
| `push` | `who:pokemon push other:pokemon [wins winner:pokemon]` | `contact` | by the line | the recipe _sumo, the winner first: the heavier by the game's tables (none known: who pushes), or who wins says |
| `hide` | `who:pokemon hide off`; `who:pokemon hide behind x:number y:number`; `who:pokemon hide behind what:word` | `hiding` | by the line | walks behind it (just over it on the screen, drawn under it; a place's upper layer covers him there), turns to us, crouches (Cringe, held); off: up again |
| `peek` | `who:pokemon peek` | `hiding` | by the line | up from where he hides, a look one way and the other, crouched again |
| `burrow` | `who:pokemon burrow [at] where:place`; `who:pokemon burrow` | `hiding` | by the line | digs in where he stands (there, walking first): trembles, clods of earth flung, sink of sand step by step, gone under the ground |
| `pop_out` | `who:pokemon pop_out [at] where:place`; `who:pokemon pop_out` | `hiding` | by the line | out of the ground (there, if told): clods of earth, up through it step by step, a hop |
| `put` | `who:pokemon put [where:place] facing way:word`; `who:pokemon put [where:place]`; `put rest...` | `moving` | by the line | find, put (before the scene) or arrives (in the middle of the scene); facing: turned that way, or to someone |
| `walk` | `who:pokemon walk [to] where:place [slow\|brisk\|slowly\|fast] backward [in time:duration]`; `who:pokemon walk [to] where:place [slow\|brisk\|slowly\|fast] [close] [in time:duration] [arrives arrival:duration]`; `who:pokemon walk [to] where:place [slow\|brisk\|slowly\|fast] via path...`; `who:pokemon walk via path... [slow\|brisk\|slowly\|fast] [in time:duration] [arrives arrival:duration]`; `who:pokemon walk`; `walk rest...` | `moving` | by the line | find, goes; approach (to someone: 40 pixels off; `close`: right up to his feet); leaves (to offleft); slow, brisk: its pace; backward: its back to where it goes, stepping; via a b: by those places first; alone (`lapras walk`): on its feet whatever its kind, no floating, swimming nor going through walls (lands) |
| `run` | `who:pokemon run [to] where:place [slowly\|fast] [close] [in time:duration] [arrives arrival:duration]`; `who:pokemon run via path... [slowly\|fast] [in time:duration] [arrives arrival:duration]`; `run rest...` | `moving` | by the line | find, goes; chase (to someone: beside him, 26 pixels off; `close`: right up to his feet) |
| `enter` | `enter row\|column\|triangle *who [where:place] [look to:word] [slowly\|fast] [in time:duration] [arrives arrival:duration]`; `enter face to face *who [where:place] [look to:word] [slowly\|fast] [in time:duration] [arrives arrival:duration]`; `*who enter from side:word [to where:place] [slowly\|fast] [in time:duration] [arrives arrival:duration]`; `*who enter [via side:word] [to where:place] [slowly\|fast] [in time:duration] [arrives arrival:duration]`; `enter rest...` | `moving` | by the line | find, arrives enter [via:<entrance>] |
| `exit` | `*who exit [via side:word]`; `*who exit left\|right\|up\|down\|top\|bottom` | `moving` | by the line | leaves, waitfor, gone |
| `appear` | `appear row\|column\|triangle *who [where:place] [look to:word] [slowly\|fast] [in time:duration] [arrives arrival:duration]`; `appear face to face *who [where:place] [look to:word] [slowly\|fast] [in time:duration] [arrives arrival:duration]`; `who:pokemon appear [where:place] smoke\|fade\|flash\|vision\|light`; `who:pokemon appear [where:place]`; `appear rest...` | `moving` | by the line | find, put; in the game's smoke (by default), a fade, a flash, a vision, or the light that gathers into a ring (light) |
| `face` | `face to face *who [where:place] [look to:word] [slowly\|fast] [in time:duration] [arrives arrival:duration]`; `who:pokemon face other:pokemon` | `moving` | by the line | face to face: find, put or arrives, turn |
| `form` | `form row\|column\|ring\|lineup *who [to] [where:place] [walk\|run] [look looks:word] [slowly\|fast] [in time:duration] [arrives arrival:duration]` | `moving` | by the line | find, put or arrives, turn: side by side (row), one behind the other (column), round the place facing it (ring), side by side facing us (lineup); put there before the scene shows, walked to after; walk, run: walked or run to it, even before |
| `spot` | `spot name:word where:place` | `moving` | by the line | spot throne 400 200: setspot, a spot of the film's, by its name |
| `look` | `who:pokemon look to:word` | `body` | by the line | turn (a direction) or face (someone) |
| `jump` | `who:word jump [rest...]` | `body` | by the line | jump |
| `wait` | `wait sound name:thing...`; `wait music d:duration`; `wait d:duration`; `wait all`; `wait *who`; `wait name:word`; `wait [text...]` | `body` | until | wait 2s: t (at the film's pace); wait a b: waitfor each; wait all: waitall, and what plays beside; wait sound name: sound, waitsound (as long as it lasts); wait music 12s: waituntil music_clock |
| `wander` | `who:pokemon wander [n:number]` | `body` | by the line | roams |
| `memory` | `memory` | `pictures` | by the line | whiteout, a sepia tint, whitein; at its end, the same back |
| `transition` | `transition kind:fade\|white\|boss\|wipe\|iris\|cut in\|out [d:duration]` | `pictures` | by the line | fadeout/fadein, whiteout/whitein, iris, wipe: the screen goes, or comes back, now |
| `banner` | `banner kind:chapter\|place\|dungeon text...` | `pictures` | by the line | typecaption on the dark (chapter, dungeon), caption over the scene (place) |
| `sleep` | `who:pokemon sleep` | `rituals` | by the line | pose sleep, status sleep |
| `morning_call` | `morning_call leader:pokemon *who` | `rituals` | by the line | shout, quake, status off, jump; then rank |
| `dinner` | `dinner *who` | `rituals` | by the line | seats, lookat, anim Eat, emote |
| `rank` | `rank *who`; `rank team:word rank:thing...` | `rituals` | by the line | find, goes, turn down (they line up); a team and a rank: jingle, the game's sentence |
| `crowd` | `crowd species:word n:number [rest...]` | `crowds` | by the line | crowd, fidget: crowd <species> <n> [where: a spot, x y] then, in any order, [radius 40] [tight|dense] [shape ring|flock|line|heap] [from east|west|north|south] [fast] |
| `bubble` | `who:pokemon bubble text...` | `said` | by the line | bubble |
| `choice` | `choice text...` | `said` | by the line | ask |
| `box` | `box top\|bottom` | `said` | by the line | boxside |
| `emote` | `who:pokemon emote kind:word`; `who:word emote kind:word d:duration` | `said` | by the line | emote, sound |
| `chatter` | `chatter *who [n:number]` | `said` | by the line | short bubbles here and there among them, by chance (!, ..., a word): 6 if not told, one every few frames |
| `at` | `at text...` | `timing` | instant | at name [+ 2s]: …: the line (or the block up to end) played beside, so long after the mark (calc, waituntil clock); at 12s: …: so long after the scene's start (waituntil clock); at music 12s: …: once the music has played so long (waituntil music_clock) |
| `when` | `when *who arrives\|arrive [text...]` | `timing` | instant | when a arrives: …: the line (or the block up to end) played beside the film as soon as a has got where it was going (task, waitfor) |
| `mark` | `mark name:word` | `timing` | instant | mark name: a mark at that instant of the scene (set _mark_name clock), for “at name + 2s:” |
| `beside` | `beside [name:word]` | `timing` | instant | beside [name] … end: its lines played beside the film, one after the other (task); “wait name” waits for it; a line ended by “& as name” plays in it |
| `pace` | `pace lines d:duration`; `pace lines off`; `pace slow\|brisk\|normal`; `pace n:number` | `timing` | instant | pace slow|brisk|normal or a number: the waits said that follow (wait 2s), longer or shorter, a word's own time its own; pace lines 2s: each line said stays that long, then goes on alone; pace lines off: each as long as it is read |
| `together` | `together` | `timing` | until | together … end: each line starts at the same time (task), and the film waits for the longest (waituntil) |
| `prop` | `prop who:word rest:text...` | `nodes` | by the line | prop: prop <who> <property> <value>…, a property of the registry or several on the line (prop a angle 45 scale 1.5 opacity 50%) |
| `node` | `node name:word kind:word [file:word] [x:coordinate y:coordinate]` | `nodes` | by the line | node: node <name> group [x y], node <name> image <file> [x y], node <name> off; a node of one's own, set afterwards by prop |
| `attach` | `who:word attach parent:word [dx:number dy:number] [behind\|under\|inside\|in\|front\|over\|around] [inherit flags...]` | `nodes` | by the line | attach: attach <who> <parent> [dx dy] [behind|inside|front|over|around] [inherit pos angle scale opacity colour]; it follows its parent (turned, grown, faded with it), at dx dy from its position (else where it is); drawn with it at its feet: behind (under) it, inside it (between its back and its front part), in front (by default), over it, or around it |
| `detach` | `who:word detach` | `nodes` | by the line | detach: detach <who>; it stays where it is |
| `hug` |  | `gestures` | by the line | `hug who:pokemon other:pokemon`:  |
| `whisper` |  | `gestures` | by the line | `whisper who:pokemon other:pokemon`:  |
| `comfort` |  | `gestures` | by the line | `comfort who:pokemon other:pokemon`:  |
| `explain` |  | `gestures` | by the line | `explain who:pokemon`:  |
| `cower` |  | `gestures` | by the line | `cower who:pokemon from other:pokemon`:  |
| `cheer` |  | `gestures` | by the line | `cheer who:pokemon`:  |
| `sigh` |  | `gestures` | by the line | `sigh who:pokemon`:  |
| `react` |  | `gestures` | by the line | `react who:pokemon joy`:  |
| `ghost` |  | `gestures` | by the line | `ghost who:pokemon`: He turns half see-through and floats, as a ghost does. |
| `laugh` |  | `gestures` | by the line | `laugh who:pokemon`: He laughs: the game's laugh balloon, little hops on the spot. |
| `cry` |  | `gestures` | by the line | `cry who:pokemon`: He cries: head down in pain, a drop of sweat, shaking a little. |
| `sulk` |  | `gestures` | by the line | `sulk who:pokemon`: He sulks: he turns his back, and sighs. |
| `shiver` |  | `gestures` | by the line | `shiver who:pokemon`: He shivers, with cold or fear: trembling, a drop of sweat. |
| `stretch` |  | `gestures` | by the line | `stretch who:pokemon`: He stretches: up to the sky, a deep breath. |
| `celebrate` |  | `gestures` | by the line | `celebrate who:pokemon`: He celebrates: a spin, happy hops, his proud pose. |
| `tug` |  | `contact` | by the line | `tug who:pokemon other:pokemon`: He pulls the other along: he takes hold and walks back, the other dragged after him, staggering. |
| `tickle` |  | `contact` | by the line | `tickle who:pokemon other:pokemon`: He tickles the other, who laughs and wriggles. |
| `chomp` |  | `contact` | by the line | `chomp who:pokemon other:pokemon`: He bites the other: a snap of his head, the other hurt and shocked. |
| `high_five` |  | `contact` | by the line | `high_five who:pokemon other:pokemon`: A high five: face to face, they jump up together, glad. |
| `boost` |  | `contact` | by the line | `boost who:pokemon other:pokemon to where:place`: He gives the other a leg up: crouched, the other climbs on his head and springs off there. |
| `lift` |  | `contact` | by the line | `lift who:pokemon other:pokemon`: He lifts the other up over his head, with an effort, and holds him there (put_down to set him down). |
| `finish` |  | `fights` | by the line | `finish who:pokemon target:pokemon move...`: The finishing blow: time slowed, the screen white, the move; the one struck faints, and the music falls silent a moment over them. |
| `reel` |  | `fishing/line` | by the line | `reel who:pokemon catch what:word`: He reels in what bit: it flies out of the water and lands beside him. |
| `shoulder` |  | `bazooka` | by the line | `shoulder who:pokemon what:word`: He swings a bazooka (or any long picture of ours drawn pointing right) onto his far shoulder: it points the way he faces and turns with him. `fire` shoots from `bazooka`. |
| `aim` |  | `bazooka` | by the line | `aim who:pokemon at target:pokemon`: He aims at the target: the crosshair comes onto the target, drifts, then locks on its middle (wherever its body puts it, small or tall), blinking white, with a beep. It follows the target while it moves. |
| `fire` |  | `bazooka` | by the line | `fire who:pokemon at target:pokemon miss`: He fires and the target dodges as the rocket reaches it: the rocket flies on past and blows up behind. |
| `arm` |  | `grenade` | by the line | `arm who:pokemon what:thing`: He pulls the pin: the grenade in his hands, a click, a little start. |
| `lob` |  | `grenade` | by the line | `lob who:pokemon what:thing at x:number y:number`: He lobs it in a high arc to a point of the place: it lands with a click, rolls on a little the way it flew, beeps twice blinking red, and blows up there. |
| `go_off` |  | `grenade` | by the line | `go_off what:thing`: It goes off where it is: two beeps, blinking red, then the blast. |
| `grenade_move` |  | `grenade` | by the line | `grenade_move who:pokemon target:pokemon`: A move of his own, in a directed fight (`piplup Grenade zubat -40`): he pulls the pin and throws it at the target's feet, where it rolls a little, beeps and blows up; the target sooty a moment; the fight tells it and lands the blow. |
| `draw` |  | `guns` | by the line | `draw who:pokemon what:thing`: He draws a gun of ours (a picture drawn pointing right): in his hands, pointing the way he faces; a click, a little start. |
| `shoot` |  | `guns` | by the line | `shoot who:pokemon target:pokemon`: He shoots at the target: the muzzle's flash, a bullet's streak, the target flinches. |
| `snipe` |  | `guns` | by the line | `snipe who:pokemon target:pokemon`: He aims through the rifle's scope (on his shoulder now if it is not yet) and fires once: the long reticle drifts onto the target and settles on its middle, a held breath, one sharp crack, a streak across the whole way, and the target falls. |
<!-- end of words -->

## How it is built

`film_core/` (a single source of truth: the engine and the films' words are in Rust), one home per subject; the families of words that stand alone a crate each (`film_acting/`, `film_moving/`, `film_fishing/`, `film_dungeon/`, `film_fights/`); `film/` gathers them all in their order (`LEXICON`), and holds the language's service (`service.rs`) and the tests:

| Folder | Role |
|---|---|
| `text/` | reads the text through the language (`front/`): what each line is (`ir.rs`), a recipe kept as written and written out at each call; recipes, `repeat`, `uses`, `include` played (`recipes.rs`), whom each scene names (`cast.rs`) |
| `names/` | names: someone, a Pokémon, a variant, a crowd (`mod.rs`), an object (`things.rs`), a place, an entrance, a picture, a move (`places.rs`) |
| `spots/` | where a line says: a word of the place, pixels, a tile, `front_of a` (`mod.rs`), getting there and at what pace (`routes.rs`), formations (`formations.rs`) |
| `verbs/` | what a word is (`Word`, `Group`, `Lexicon`: `mod.rs`, `lexicon.rs`), a line played by the group whose form fits; the groups the core leans on, one file per theme, each with its `WORDS` list (the word, what it writes) and its `GROUP`: `things`, `heard`, `view`, `sky`, `effects`, `items`, `pictures`, `rituals`, `crowds`, `said`, `timing`, `nodes`, `game`, `aura`; the engine's commands in `engine.rs` and `commands.rs` |
| `emit/` | the `Beat`s the words make, one file per kind (as in the engine); points found while playing (`Point`, `film.on_point`); what the film says is wrong (`film.not_a`, `film.unread`); `adapter.rs`: engine commands written in a film, read as beats |
| `compile/` | the film's scenes (`scenes.rs`), a scene from its opening to its fade (`scene.rs`), a line (`said.rs`), the whole film and its events (`mod.rs`) |
| `tables/` | the game's files, read once: Pokémon and variants, places and grounds, pictures, objects, what the story's scenes say |
| `ds.rs` | what each word becomes on the DS (`OnDs`, declared with each word): what `scene_player export-ds` writes by, and `--table` prints |
| `words.rs`, `screen.rs`, `check.rs` | the little words (faces, emotions, spots), the words on screen (box, bubble, colours), what is wrong, with the film's line and the closest names |
| `film/src/tests/` | what each word gives, where it leaves everyone on the real scene |

What depends on the scene is not decided here: `front_of a`, `to b`, formations, who comes in, crowds, the path, the free tile are written as they are (`find`, `goes`, `arrives`, `crowd`... see `engine/src/beat/place.rs`) and are worked out on the `Stage` when the line plays (`stage/placing/`, `engine/src/base/ground.rs`). The same goes for the view: `view.rs` only translates the words into camera beats (`engine/src/stage/camera/`), which frames, picks the distance and glides. A `.film` goes through no text file: `.txt` and the engine's language remain for `story.txt`, `>` lines and packs.

**The view's words** are a single family: `frame` (`snap`, `follows`, `free`, people and a place together) and `glide`.

**When something is badly written**, each problem carries its line of the film, and the words it quotes between “ ” are pointed out in place (the Workshop and `analyze` underline them); an unknown name is always told the same way: `unknown item “aple”. Closest: apple (scene_player items)`.

To add a word, add it to the `WORDS` list of its theme's file (in `film_core/src/verbs/`, or in its family's crate: `film_fishing/src/`...), with its forms, what it makes play and its function, which receives its values already read and makes its `Beat`s:

```rust
Word::new("greet", &["who:pokemon other:pokemon"], "face, jump").does(greets),

fn greets(film: &mut Film, line: &Line) {
    let (who, other) = (line.args.word("who").unwrap_or_default(), line.args.word("other").unwrap_or_default());
    film.face(who, other);
    film.on(who, |who| emit::jump(who, 6.0, 10.0));
}
```

If its meaning depends on the scene, write a `Spot` or a new `PlaceBeat`, never a guess.

A word whose line brings someone onto the stage in the middle of a scene says so on its own line, by the names of its form: `.brings(&["catch"])` (new, unless the scene already named him: what a rod pulls out of the water), `.puts(&["who"])` (put there: `put`, a formation), `.arrives(&["who"])` (coming in, not there before even if named at the head: `enter`, `appear`); `.when("water")` only when the form read that word (`jump a water`); `.brings_with(names)` for names its function makes of the values (`gulls wingull 3`). Those need no place at the scene's start (`text/cast.rs` binds the line to the word's forms and reads those values; it knows no word by name).
