//! What a film reads, the other half of the registry: every kind of value a
//! film names ([`Owner`]: a Pokémon, a thing, the place, the camera, an
//! effect, a sound, the music, a team, a crowd, a task, an event, a point,
//! a vector) and each of its readable properties ([`Readable`]: its name,
//! what it takes, its type, where its value comes from, whether it changes
//! from one frame to the next, whether a film can read it yet, what it is).
//!
//! The language's typing (`film_core::text::front::types`), the docs'
//! tables (`film/FILMS.md`, checked by `film/src/tests/docs.rs`) and the
//! tools read it; nothing keeps a list of its own. A property is added
//! here, once, then read where its value lives: on the stage
//! (`Stage::read`, `engine/src/stage/reads.rs`), or from the game's data
//! as a film is compiled (`Film::fact`, `film_core/src/names/facts.rs`).

use glam::Vec2;

use crate::who::Who;
use diagnostics::text::{distance, nearest};

/// What a film can name and read properties of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Owner {
    Pokemon,
    Thing,
    Place,
    Camera,
    Effect,
    Sound,
    Music,
    Team,
    Crowd,
    Task,
    Event,
    Point,
    Vector,
}

impl Owner {
    pub const ALL: [Owner; 13] = [
        Owner::Pokemon,
        Owner::Thing,
        Owner::Place,
        Owner::Camera,
        Owner::Effect,
        Owner::Sound,
        Owner::Music,
        Owner::Team,
        Owner::Crowd,
        Owner::Task,
        Owner::Event,
        Owner::Point,
        Owner::Vector,
    ];

    /// Its name, as a film's types write it.
    pub fn name(self) -> &'static str {
        match self {
            Owner::Pokemon => "pokemon",
            Owner::Thing => "thing",
            Owner::Place => "place",
            Owner::Camera => "camera",
            Owner::Effect => "effect",
            Owner::Sound => "sound",
            Owner::Music => "music",
            Owner::Team => "team",
            Owner::Crowd => "crowd",
            Owner::Task => "task",
            Owner::Event => "event",
            Owner::Point => "point",
            Owner::Vector => "vector",
        }
    }

    /// An owner by its name.
    pub fn named(name: &str) -> Option<Owner> {
        Owner::ALL.into_iter().find(|owner| owner.name() == name)
    }

    /// What it is, as a problem says it (“a Pokémon has no …”).
    pub fn said(self) -> &'static str {
        match self {
            Owner::Pokemon => "a Pokémon",
            Owner::Thing => "a thing",
            Owner::Place => "the place",
            Owner::Camera => "the camera",
            Owner::Effect => "an effect",
            Owner::Sound => "a sound",
            Owner::Music => "the music",
            Owner::Team => "a team",
            Owner::Crowd => "a crowd",
            Owner::Task => "a task",
            Owner::Event => "an event",
            Owner::Point => "a point",
            Owner::Vector => "a vector",
        }
    }

    /// Those whose properties it has too: a crowd is a team, a team a list
    /// of Pokémon (its own are looked for first).
    pub fn also(self) -> Option<Owner> {
        match self {
            Owner::Crowd => Some(Owner::Team),
            _ => None,
        }
    }
}

/// Where a value comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The game's data, extracted once (`data/rom/`): the file, and how.
    Rom(&'static str),
    /// Worked out from other values: how.
    Derived(&'static str),
    /// The scene as it plays: what keeps it.
    Scene(&'static str),
    /// The film as written: where.
    Film(&'static str),
}

impl Source {
    /// As the docs' tables say it.
    pub fn said(self) -> String {
        match self {
            Source::Rom(how) => format!("ROM: {how}"),
            Source::Derived(how) => format!("derived: {how}"),
            Source::Scene(how) => format!("scene: {how}"),
            Source::Film(how) => format!("film: {how}"),
        }
    }
}

/// Whether a value changes as the film plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Live {
    /// Read anew at each frame.
    Frame,
    /// The same all the film long.
    Fixed,
    /// The same as long as the animation showing is.
    Animation,
    /// The same but for a `transform`.
    Transform,
}

impl Live {
    pub fn said(self) -> &'static str {
        match self {
            Live::Frame => "yes",
            Live::Fixed => "no",
            Live::Animation => "per animation",
            Live::Transform => "no (but transform)",
        }
    }
}

/// Whether a film can read it yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ready {
    /// A line reads it as the film plays (`walk to meowth.head`,
    /// `{pikachu.weight}`).
    Played,
    /// Its value is read (`Stage::read`, the data's facts: the tools, the
    /// checks have it), but a line cannot hold it yet: a text, a list,
    /// someone, a direction go through the values of step 4.
    Read,
    /// Not read yet: it comes with that step of the language's v3 (3: the
    /// task machine, 4: live values, 5: events, 6: recipes run).
    Later(u8),
}

impl Ready {
    pub fn said(self) -> String {
        match self {
            Ready::Played => "yes".to_string(),
            Ready::Read => "read, not in a line yet (step 4)".to_string(),
            Ready::Later(step) => format!("not yet (step {step})"),
        }
    }

    /// The step that brings it into a line, if it is not there yet.
    pub fn step(self) -> Option<u8> {
        match self {
            Ready::Played => None,
            Ready::Read => Some(4),
            Ready::Later(step) => Some(step),
        }
    }
}

/// A property a film reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Readable {
    pub owner: Owner,
    pub name: &'static str,
    /// What it is given, as a form writes it (`d:distance`): none for most.
    pub takes: &'static str,
    /// Its type, as the language writes types: `number`, `distance` (px),
    /// `duration`, `angle`, `bool`, `text`, `point`, `vector`,
    /// `direction`, `area`, `colour`, `face`, an owner's name, `list<T>`,
    /// `T?` (may be none).
    pub ty: &'static str,
    pub source: Source,
    pub live: Live,
    pub ready: Ready,
    /// Another name of a property (`head_x` is `head.x`), kept for the
    /// films written before.
    pub alias: Option<&'static str>,
    pub doc: &'static str,
}

const fn of(owner: Owner, name: &'static str, ty: &'static str, source: Source, live: Live, ready: Ready, doc: &'static str) -> Readable {
    Readable { owner, name, takes: "", ty, source, live, ready, alias: None, doc }
}

impl Readable {
    const fn takes(self, takes: &'static str) -> Readable {
        Readable { takes, ..self }
    }

    const fn alias(self, of: &'static str) -> Readable {
        Readable { alias: Some(of), ..self }
    }

    /// Its name and what it takes, as written: `front(d)`.
    pub fn written(&self) -> String {
        match self.takes {
            "" => self.name.to_string(),
            takes => {
                let names: Vec<&str> = takes.split_whitespace().map(|param| param.split(':').next().unwrap_or(param)).collect();
                format!("{}({})", self.name, names.join(", "))
            }
        }
    }
}

use Live::{Animation, Fixed, Frame, Transform};
use Owner as O;
use Ready::{Later, Played, Read};
use Source::{Derived, Film, Rom, Scene};

const SPRITE_POINTS: &str = "sprites/<n>.txt, four points a frame by animation and direction (else points.txt, one set per species)";
const SPECIES: &str = "the species' table (Species, dungeons.bin)";
const STANDS: &str = "where it stands (Actor)";

/// Every readable property, by owner.
pub const READABLE: &[Readable] = &[
    // The Pokémon.
    of(O::Pokemon, "name", "text", Film("its name in the film (`floe = prinplup`)"), Fixed, Played, "its name, as the film calls it"),
    of(O::Pokemon, "species", "text", Rom("the species' names (monsters.txt)"), Transform, Played, "its species"),
    of(O::Pokemon, "shown", "text", Film("the name given it, else its species'"), Fixed, Played, "the name its dialogue box shows"),
    of(O::Pokemon, "feet", "point", Scene(STANDS), Frame, Played, "where its feet are on the place"),
    of(O::Pokemon, "x", "distance", Scene(STANDS), Frame, Played, "its feet, from left to right").alias("feet.x"),
    of(O::Pokemon, "y", "distance", Scene(STANDS), Frame, Played, "its feet, from top to bottom").alias("feet.y"),
    of(O::Pokemon, "height", "distance", Scene("how high it is over the ground (a jump, a flight, a ride)"), Frame, Played, "how high over the ground"),
    of(O::Pokemon, "head", "point", Rom(SPRITE_POINTS), Frame, Played, "where its head is now, as drawn"),
    of(O::Pokemon, "hands", "point", Rom(SPRITE_POINTS), Frame, Played, "between its two hands, now"),
    of(O::Pokemon, "left_hand", "point", Rom(SPRITE_POINTS), Frame, Played, "its left hand, now"),
    of(O::Pokemon, "right_hand", "point", Rom(SPRITE_POINTS), Frame, Played, "its right hand, now"),
    of(O::Pokemon, "centre", "point", Rom(SPRITE_POINTS), Frame, Played, "its middle, now"),
    of(O::Pokemon, "middle", "point", Rom(SPRITE_POINTS), Frame, Played, "its middle, now").alias("centre"),
    of(O::Pokemon, "head_x", "distance", Rom(SPRITE_POINTS), Frame, Played, "its head, from left to right").alias("head.x"),
    of(O::Pokemon, "head_y", "distance", Rom(SPRITE_POINTS), Frame, Played, "its head, from top to bottom").alias("head.y"),
    of(O::Pokemon, "hands_x", "distance", Rom(SPRITE_POINTS), Frame, Played, "its hands, from left to right").alias("hands.x"),
    of(O::Pokemon, "hands_y", "distance", Rom(SPRITE_POINTS), Frame, Played, "its hands, from top to bottom").alias("hands.y"),
    of(O::Pokemon, "middle_x", "distance", Rom(SPRITE_POINTS), Frame, Played, "its middle, from left to right").alias("centre.x"),
    of(O::Pokemon, "middle_y", "distance", Rom(SPRITE_POINTS), Frame, Played, "its middle, from top to bottom").alias("centre.y"),
    of(
        O::Pokemon,
        "top",
        "distance",
        Derived("the top of the opaque pixels of the frame showing (sprites/<n>_*.png), measured once"),
        Frame,
        Played,
        "how high its picture goes: the y of its top",
    ),
    of(
        O::Pokemon,
        "mouth",
        "point",
        Derived("its head pushed a quarter of its width towards where it faces (the ROM has no mouth)"),
        Frame,
        Played,
        "about where its mouth is",
    ),
    of(
        O::Pokemon,
        "back",
        "point",
        Derived("its middle, a quarter of its width behind it (as `ride` seats a rider)"),
        Frame,
        Played,
        "its back, where a rider sits",
    ),
    of(O::Pokemon, "belly", "point", Derived("its middle, a quarter of its width before it"), Frame, Played, "its belly"),
    of(O::Pokemon, "front", "point", Derived("from its feet and where it faces"), Frame, Played, "so far before it").takes("d:distance"),
    of(O::Pokemon, "behind", "point", Derived("from its feet and where it faces"), Frame, Played, "so far behind it").takes("d:distance"),
    of(O::Pokemon, "left", "point", Derived("from its feet and where it faces"), Frame, Played, "so far to its left").takes("d:distance"),
    of(O::Pokemon, "right", "point", Derived("from its feet and where it faces"), Frame, Played, "so far to its right").takes("d:distance"),
    of(O::Pokemon, "width", "distance", Derived("the opaque box of the frame showing, at its size"), Frame, Played, "how wide what shows of it is"),
    of(O::Pokemon, "tall", "distance", Derived("the opaque box of the frame showing, at its size"), Frame, Played, "how tall what shows of it is"),
    of(O::Pokemon, "cell", "point", Rom("sprites.txt, its sheet's cell"), Fixed, Later(4), "the size of its sprite's cell"),
    of(O::Pokemon, "footing", "distance", Rom("the species' shadow (Species.shadow): 16, 24 or 40"), Transform, Played, "how wide it stands on the ground"),
    of(O::Pokemon, "body_size", "text", Rom("the species' shadow (Species.shadow)"), Transform, Played, "small, medium or big"),
    of(O::Pokemon, "facing", "direction", Scene("the way it faces (Actor.direction)"), Frame, Played, "the way it faces: one of the game's eight"),
    of(O::Pokemon, "pose", "text", Scene("what it shows (its cue, its pose)"), Frame, Later(4), "the pose it holds"),
    of(O::Pokemon, "animation", "text", Scene("what it shows"), Frame, Later(4), "the animation showing"),
    of(O::Pokemon, "frame", "number", Scene("what it shows"), Frame, Played, "the frame of its animation showing, from 1"),
    of(O::Pokemon, "frames", "number", Rom("sprites.txt"), Animation, Played, "how many frames its animation has"),
    of(O::Pokemon, "anim_length", "duration", Rom("sprites.txt, the durations of its frames"), Animation, Later(4), "how long its animation lasts"),
    of(O::Pokemon, "hit_frame", "number", Rom("the mark 2 (HIT_MARK) of sprites/<n>.txt"), Animation, Played, "the frame of its animation that strikes"),
    of(O::Pokemon, "hit_at", "duration", Rom("the mark 2 (HIT_MARK) of sprites/<n>.txt"), Animation, Played, "how long into its animation it strikes"),
    of(O::Pokemon, "has_animation", "bool", Rom("sprites.txt"), Fixed, Later(4), "whether its sprite has that animation").takes("name:text"),
    of(O::Pokemon, "faces", "list<face>", Rom("portraits/<species>_<face>.png"), Fixed, Later(4), "the faces its portraits have"),
    of(O::Pokemon, "speed", "number", Scene("its pace (slow, brisk, run)"), Frame, Played, "how fast it walks, in pixels a second"),
    of(O::Pokemon, "velocity", "vector", Scene("its way: where it goes, how fast"), Frame, Played, "where it goes and how fast, in pixels a second"),
    of(O::Pokemon, "moving", "bool", Scene("its way"), Frame, Played, "whether it is on its way somewhere"),
    of(O::Pokemon, "going_to", "point?", Scene("its way"), Frame, Played, "where it goes (its feet when it stands still)"),
    of(O::Pokemon, "hp", "number", Derived("its whole life by the share its bar shows (a fight's), whole when it has none"), Frame, Played, "its life left"),
    of(O::Pokemon, "max_hp", "number", Rom("the species' base and growth at level 30 (Species.base, growth)"), Frame, Played, "its whole life"),
    of(O::Pokemon, "level", "number", Derived("30, the level the films stage everyone at"), Frame, Played, "its level"),
    of(O::Pokemon, "types", "list<text>", Rom(SPECIES), Transform, Played, "its one or two types"),
    of(O::Pokemon, "weight", "number", Rom(SPECIES), Transform, Played, "how heavy it is (who wins a shove)"),
    of(O::Pokemon, "movement", "text", Rom(SPECIES), Transform, Played, "how it goes about: walks, hovers, ghost, water or lava"),
    of(O::Pokemon, "gender", "text", Rom(SPECIES), Fixed, Later(4), "its gender"),
    of(O::Pokemon, "family", "number", Rom("Species.family"), Transform, Played, "its family: those of one evolution line share it"),
    of(O::Pokemon, "next_form", "text?", Rom("Species.evolution"), Transform, Later(4), "what it evolves into"),
    of(O::Pokemon, "learnset", "list<text>", Rom("Species.learnset"), Transform, Later(4), "the moves it learns"),
    of(O::Pokemon, "its_move", "text", Rom("Species.learnset"), Transform, Later(4), "the move most its own"),
    of(O::Pokemon, "holds", "thing?", Scene("what it carries in its hands"), Frame, Played, "what it holds"),
    of(O::Pokemon, "mount", "pokemon?", Scene("who carries it on its back"), Frame, Played, "who it rides"),
    of(O::Pokemon, "riders", "list<pokemon>", Scene("who rides it"), Frame, Played, "who rides it"),
    of(O::Pokemon, "carries", "list", Scene("what and who it carries"), Frame, Played, "what and who it carries, held, wielded or on its back"),
    of(O::Pokemon, "carried_by", "pokemon?", Scene("who carries it"), Frame, Played, "who carries it, holds it or has it on its back"),
    of(O::Pokemon, "status", "list<text>", Scene("the statuses shown on it"), Frame, Later(4), "its statuses"),
    of(O::Pokemon, "face", "face", Scene("the face of its last line said"), Frame, Later(4), "its mood: the face of its last line"),
    of(O::Pokemon, "emote", "text?", Scene("the emote over it"), Frame, Later(4), "the emote over it"),
    of(O::Pokemon, "visible", "bool", Scene("hidden or faded away"), Frame, Played, "whether it can be seen: not hidden, not faded away"),
    of(O::Pokemon, "opacity", "number", Scene("how much of it shows"), Frame, Played, "how much of it shows, 0 to 1"),
    of(O::Pokemon, "on_screen", "bool", Derived("its feet in the camera's view"), Frame, Played, "whether it is in the view"),
    of(O::Pokemon, "covered", "number", Derived("the share of it hidden (rehearsal/sight.rs)"), Frame, Later(5), "how much of it something covers, 0 to 1"),
    of(O::Pokemon, "hidden", "bool", Derived("crouched behind something (hide), under the place's upper layer"), Frame, Later(5), "whether it is hidden"),
    of(O::Pokemon, "flying", "bool", Scene("those who fly"), Frame, Played, "whether it flies"),
    of(O::Pokemon, "swimming", "bool", Scene("those who swim now"), Frame, Played, "whether it swims"),
    of(O::Pokemon, "sunk", "distance", Scene("how deep it is sunk"), Frame, Played, "how deep it is in the water or the sand"),
    of(O::Pokemon, "in_water", "bool", Derived("the ground under its feet"), Frame, Later(4), "whether it stands in water"),
    of(O::Pokemon, "team", "team?", Film("the team it is put in"), Frame, Later(4), "the team it is of"),
    of(O::Pokemon, "direction_to", "vector", Derived("from its feet to the other's, of length 1"), Frame, Played, "the way to someone or a point")
        .takes("other:pokemon"),
    // A thing.
    of(O::Thing, "kind", "text", Film("items.txt, objects.txt, props.txt, library/images/"), Fixed, Read, "item, prop, picture or projectile"),
    of(O::Thing, "feet", "point", Scene(STANDS), Frame, Played, "where it is on the place"),
    of(O::Thing, "x", "distance", Scene(STANDS), Frame, Played, "where it is, from left to right").alias("feet.x"),
    of(O::Thing, "y", "distance", Scene(STANDS), Frame, Played, "where it is, from top to bottom").alias("feet.y"),
    of(O::Thing, "height", "distance", Scene("how high it is over the ground"), Frame, Played, "how high over the ground"),
    of(O::Thing, "centre", "point", Derived("its feet, half its picture higher"), Frame, Played, "its middle"),
    of(O::Thing, "size", "point", Derived("its picture: the PNG's size, or its cell of props.txt"), Fixed, Played, "how wide and high its picture is"),
    of(O::Thing, "holder", "pokemon?", Scene("who holds it (hold, wield)"), Frame, Played, "who holds it"),
    of(O::Thing, "attached_to", "thing?", Scene("what it is attached to (attach)"), Frame, Later(4), "what it hangs on"),
    of(O::Thing, "flying", "bool", Scene("thrown (throw, lob)"), Frame, Played, "whether it is in the air, thrown"),
    of(O::Thing, "landing", "point?", Scene("where a thrown thing comes down"), Frame, Later(4), "where it will land"),
    of(O::Thing, "tip", "point?", Rom("rod_tips.txt, by Pokémon, animation and frame"), Frame, Later(4), "the tip of a rod"),
    of(O::Thing, "armed", "bool", Film("the grenade recipe"), Frame, Later(6), "whether a grenade is armed"),
    of(O::Thing, "fuse_left", "duration?", Film("the grenade recipe"), Frame, Later(6), "how long before it goes off"),
    of(O::Thing, "visible", "bool", Scene("hidden or faded away"), Frame, Played, "whether it can be seen"),
    of(O::Thing, "opacity", "number", Scene("how much of it shows"), Frame, Played, "how much of it shows, 0 to 1"),
    // The place.
    of(O::Place, "name", "text", Rom("backdrops.txt"), Fixed, Later(4), "its name"),
    of(O::Place, "size", "point", Rom("grounds/, its tiles × 8 px"), Fixed, Played, "how wide and high it is"),
    of(O::Place, "width", "distance", Rom("grounds/, its tiles × 8 px"), Fixed, Played, "how wide it is").alias("size.x"),
    of(O::Place, "height", "distance", Rom("grounds/, its tiles × 8 px"), Fixed, Played, "how high it is").alias("size.y"),
    of(O::Place, "centre", "point", Derived("half its size"), Fixed, Played, "its middle"),
    of(O::Place, "edges", "area", Derived("its size"), Fixed, Later(4), "its edges, as an area"),
    of(
        O::Place,
        "ground_at",
        "text",
        Rom("grounds/ (assets::tables::grounds, engine/src/base/ground.rs)"),
        Fixed,
        Played,
        "what the ground is there: walk or wall",
    )
    .takes("p:point"),
    of(O::Place, "walkable", "bool", Derived("the grid, and the bodies there if collisions are on"), Frame, Played, "whether one can stand there")
        .takes("p:point"),
    of(O::Place, "free_near", "point", Derived("the grid: the nearest free tile"), Frame, Played, "the nearest point one can stand on").takes("p:point"),
    of(O::Place, "path", "list<point>", Derived("the grid: a way round the walls"), Frame, Played, "a way from one point to another").takes("a:point b:point"),
    of(O::Place, "spots", "list<point>", Film("the decor's spots, the film's `spot`"), Fixed, Played, "its spots, by name"),
    of(O::Place, "entrances", "list<point>", Film("the decor's ways in (levels.txt, .decor)"), Fixed, Played, "its ways in"),
    of(O::Place, "exits", "list<point>", Film("the decor's ways out (levels.txt, .decor)"), Fixed, Played, "its ways out"),
    of(O::Place, "zones", "list<area>", Film("the decor's zones (.decor)"), Fixed, Later(4), "its zones"),
    of(O::Place, "upper_layer_at", "bool", Film("the decor's upper layer"), Fixed, Later(4), "whether the upper layer covers there").takes("p:point"),
    of(O::Place, "music", "music", Rom("library/place_songs.txt"), Fixed, Later(4), "its own music"),
    of(O::Place, "palette", "list<colour>", Derived("the colours of its tileset, for a tint"), Fixed, Later(4), "its colours"),
    of(O::Place, "residents", "list<pokemon>", Film("the decor's [life]"), Frame, Later(4), "who lives there"),
    of(O::Place, "daytime", "text", Scene("the time of day"), Frame, Later(4), "the time of day"),
    of(O::Place, "weather", "text", Scene("the weather"), Frame, Later(4), "the weather"),
    // The camera.
    of(O::Camera, "centre", "point", Scene("where the view is told to be (stage/camera/)"), Frame, Played, "what the view is on"),
    of(O::Camera, "zoom", "number", Scene("stage/camera/"), Frame, Played, "how close the view is (1: as the game)"),
    of(O::Camera, "view", "area", Derived("256×192 round its centre, at its zoom"), Frame, Played, "what shows of the place"),
    of(O::Camera, "follows", "pokemon?", Scene("stage/camera/"), Frame, Played, "who the view follows"),
    of(O::Camera, "gliding", "bool", Scene("stage/camera/"), Frame, Played, "whether it glides somewhere"),
    of(O::Camera, "shaking", "bool", Scene("stage/camera/"), Frame, Played, "whether it shakes or quakes"),
    of(O::Camera, "sees", "bool", Derived("the view and what is shown"), Frame, Played, "whether that shows in the view").takes("x:point"),
    of(O::Camera, "to_screen", "point", Derived("the view"), Frame, Played, "where a point of the place shows on the screen").takes("p:point"),
    of(O::Camera, "box", "text", Scene("the dialogue box: top, bottom, none"), Frame, Later(4), "where the dialogue box is"),
    // An effect.
    of(O::Effect, "frames", "number", Rom("effects.txt, effects/"), Fixed, Read, "how many frames it has"),
    of(O::Effect, "duration", "duration", Rom("effects.txt: its frames' durations added"), Fixed, Read, "how long it lasts"),
    of(O::Effect, "hit_at", "duration", Rom("effects.txt: its marked frame, else its half"), Fixed, Later(4), "when it strikes"),
    of(O::Effect, "size", "point", Rom("effects.txt: its cell"), Fixed, Read, "how wide and high it is"),
    of(O::Effect, "screen_wide", "bool", Rom("effects.txt"), Fixed, Read, "whether it covers the whole screen (its rain)"),
    of(O::Effect, "sound", "sound?", Rom("effects.txt"), Fixed, Read, "the sound it plays"),
    of(O::Effect, "playing", "bool", Scene("an effect started (`& as fx`)"), Frame, Later(3), "whether it plays still"),
    of(O::Effect, "at", "point", Scene("an effect started"), Frame, Later(3), "where it plays"),
    of(O::Effect, "frame", "number", Scene("an effect started"), Frame, Later(3), "the frame it is at"),
    // A sound.
    of(O::Sound, "length", "duration", Rom("measured in sound.bin, as `resources sounds` does"), Fixed, Later(4), "how long it lasts"),
    of(O::Sound, "playing", "bool", Scene("the sounds playing"), Frame, Later(4), "whether it plays"),
    of(O::Sound, "volume", "number", Scene("the sounds playing"), Frame, Later(4), "how loud it plays"),
    of(O::Sound, "pan", "number", Scene("the sounds playing"), Frame, Later(4), "from left (-1) to right (1)"),
    // The music.
    of(O::Music, "name", "text", Rom("the songs' names"), Fixed, Later(4), "its name"),
    of(O::Music, "length", "duration", Rom("the song"), Fixed, Later(4), "how long it lasts"),
    of(O::Music, "clock", "duration", Scene("how long it has played (MUSIC_CLOCK)"), Frame, Played, "how long it has played"),
    of(O::Music, "volume", "number", Scene("the music playing"), Frame, Later(4), "how loud it plays"),
    // A team (and what a list of Pokémon has).
    of(O::Team, "count", "number", Film("its members"), Frame, Played, "how many it has"),
    of(O::Team, "first", "pokemon", Film("its members"), Frame, Played, "its first"),
    of(O::Team, "random", "pokemon", Derived("one of them, by the scene's chance"), Frame, Played, "one of them, by chance"),
    of(O::Team, "centre", "point", Derived("the middle of their feet"), Frame, Played, "where they are, on the whole"),
    of(O::Team, "leader", "pokemon", Film("its first"), Frame, Played, "who leads it"),
    of(O::Team, "spread", "distance", Derived("how far the farthest is from their centre"), Frame, Later(4), "how far apart they are"),
    of(O::Team, "alive", "list<pokemon>", Derived("those not knocked out"), Frame, Later(4), "those still standing"),
    of(O::Team, "nearest", "pokemon", Derived("distances from their feet"), Frame, Played, "the one nearest that point").takes("p:point"),
    of(O::Team, "farthest", "pokemon", Derived("distances from their feet"), Frame, Played, "the one farthest from that point").takes("p:point"),
    // A crowd: a team, and more.
    of(O::Crowd, "species", "text", Film("`crowd bidoof 12 area`"), Fixed, Later(4), "its species"),
    of(O::Crowd, "area", "area", Film("`crowd bidoof 12 area`"), Fixed, Later(4), "where it stands"),
    // A task.
    of(O::Task, "running", "bool", Scene("the task machine"), Frame, Played, "whether it goes on"),
    of(O::Task, "done", "bool", Scene("the task machine"), Frame, Played, "whether it ended of itself"),
    of(O::Task, "stopped", "bool", Scene("the task machine"), Frame, Played, "whether it was stopped"),
    of(O::Task, "elapsed", "duration", Scene("the task machine"), Frame, Played, "how long it has gone on"),
    of(O::Task, "left", "duration?", Derived("its lines' known times"), Frame, Later(3), "how long it still lasts, when known"),
    of(O::Task, "result", "number", Scene("what its recipe returned (`return n`)"), Frame, Played, "what its recipe gave back, once it is over"),
    of(O::Task, "ends", "event", Scene("the task machine"), Frame, Later(3), "the event of its end"),
    // An event.
    of(O::Event, "happened", "bool", Scene("the events tested each frame"), Frame, Played, "whether it has happened"),
    of(O::Event, "count", "number", Scene("the events tested each frame"), Frame, Played, "how many times it has happened"),
    of(O::Event, "who", "pokemon?", Scene("what made it happen"), Frame, Played, "its subject"),
    of(O::Event, "other", "pokemon?", Scene("what made it happen"), Frame, Played, "the other one in it"),
    of(O::Event, "at", "point?", Scene("what made it happen"), Frame, Played, "where it happened"),
    of(O::Event, "time", "duration?", Scene("what made it happen"), Frame, Played, "when it happened"),
    // A point.
    of(O::Point, "x", "distance", Derived("the point"), Fixed, Played, "from left to right"),
    of(O::Point, "y", "distance", Derived("the point"), Fixed, Played, "from top to bottom"),
    // A vector.
    of(O::Vector, "x", "number", Derived("the vector"), Fixed, Played, "across"),
    of(O::Vector, "y", "number", Derived("the vector"), Fixed, Played, "down"),
    of(O::Vector, "length", "distance", Derived("the vector"), Fixed, Played, "how long it is"),
    of(O::Vector, "direction", "vector", Derived("the vector, of length 1"), Fixed, Played, "its way, of length 1"),
    of(O::Vector, "turned", "vector", Derived("the vector"), Fixed, Played, "turned by that angle, clockwise").takes("a:angle"),
];

/// A property of that owner (or of what it is too: a crowd's of a team), by
/// its name.
pub fn readable(owner: Owner, name: &str) -> Option<&'static Readable> {
    READABLE.iter().find(|prop| prop.owner == owner && prop.name == name).or_else(|| owner.also().and_then(|also| readable(also, name)))
}

/// The properties of that owner, its own and those it has too.
pub fn readables(owner: Owner) -> impl Iterator<Item = &'static Readable> {
    READABLE.iter().filter(move |prop| prop.owner == owner || owner.also() == Some(prop.owner))
}

/// The property of that owner nearest a name not known (`hed`: `head`).
pub fn nearest_readable(owner: Owner, name: &str) -> Option<&'static str> {
    let near = |own: &str| Some(distance(name, own)).filter(|far| *far <= (own.len().max(name.len()) / 2).max(1)).map(|far| -(far as f64));
    nearest(readables(owner).map(|prop| prop.name), 1, near).first().copied()
}

/// Whether some owner has a property of that name.
pub fn any_readable(name: &str) -> bool {
    READABLE.iter().any(|prop| prop.name == name)
}

/// The registry as tables for the docs (`film/FILMS.md` keeps them,
/// checked by `film/src/tests/docs.rs`): a table an owner.
pub fn values_table() -> String {
    let mut out = String::new();
    for owner in Owner::ALL {
        out.push_str(&format!("\n**`{}`**\n\n| Property | Type | Source | Live | In a line | What it is |\n|---|---|---|---|---|---|\n", owner.name()));
        for prop in READABLE.iter().filter(|prop| prop.owner == owner) {
            let doc = match prop.alias {
                Some(of) => format!("{} (also `{of}`)", prop.doc),
                None => prop.doc.to_string(),
            };
            out.push_str(&format!(
                "| `{}` | {} | {} | {} | {} | {doc} |\n",
                prop.written(),
                prop.ty.replace('<', "&lt;").replace('>', "&gt;"),
                prop.source.said(),
                prop.live.said(),
                prop.ready.said()
            ));
        }
    }
    out
}

/// A value read: on the stage (`Stage::read`), or from the game's data.
#[derive(Clone, Debug, PartialEq)]
pub enum Reading {
    Number(f64),
    Bool(bool),
    Point(Vec2),
    Text(String),
    Texts(Vec<String>),
    /// Someone or something, or none.
    Who(Option<Who>),
    Many(Vec<Who>),
    Points(Vec<Vec2>),
    /// Left, top, width, height.
    Area([f32; 4]),
}

impl Reading {
    /// As the engine keeps numbers: one, or two for a point (a yes is 1).
    pub fn numbers(&self) -> Option<(f64, f64)> {
        match self {
            Reading::Number(number) => Some((*number, 0.0)),
            Reading::Bool(yes) => Some((f64::from(u8::from(*yes)), 0.0)),
            Reading::Point(at) => Some((f64::from(at.x), f64::from(at.y))),
            _ => None,
        }
    }
}
