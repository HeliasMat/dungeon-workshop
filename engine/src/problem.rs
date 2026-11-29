//! The engine's codes of what is wrong in a scene (a `diagnostics::Diagnostic`
//! says it), and a line that cannot be read.

use std::fmt;

/// The stable codes of the problems, the one place they are given: `E-`
/// for an error (the film does not play as written), `R-` for a remark (it
/// plays as asked, to be looked at), then the family (`PROP`, `VALUE`,
/// `NODE`...), then what. A code is never renamed nor given another
/// meaning: new ones are added. [`codes::ALL`] tells each.
/// What a rehearsal sees as a film plays, by its kind (`Seen::kind`): each
/// with its word, its code as a remark, what it is, whether it counts (a
/// remark; the others are details), and whether `check --strict` fails on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SeenKind {
    View,
    Absent,
    Wall,
    On,
    Stuck,
    Through,
    Fast,
    Pops,
    Sound,
    Frame,
    Field,
    Thing,
    Cut,
    Crowd,
    Line,
    Item,
    Painted,
    Place,
    /// Someone walks out of the picture and stays there, never gone (no
    /// exit, fade or smoke): a body left about off the frame.
    Strays,
    /// A bar of life over one fainted, fading out or gone.
    Bar,
    /// A thing held that covers most of who holds it.
    Covered,
    /// An animation asked of someone its sprite does not have, or a way
    /// with no steps: its idle shows instead.
    Unanimated,
    /// Two courses (the scene's, a task) order the same channel of one
    /// actor in the same frame: the first overtaken at once.
    Overtaken,
    /// A `when` whose event never happened in its scene, as it played.
    Never,
    /// A task cut at its scene's end while it moved someone on the screen.
    CutTask,
    /// Someone slid far up the screen on the ground, as if it rose: behind
    /// what stands lower, under the place's upper layer.
    Climbs,
    /// Who speaks is hidden more than half, by the place's upper layer or
    /// by someone or something drawn in front of them.
    Hidden,
    Other,
}

impl SeenKind {
    /// Every kind but `Other`.
    pub const ALL: [SeenKind; 27] = [
        SeenKind::View,
        SeenKind::Absent,
        SeenKind::Wall,
        SeenKind::On,
        SeenKind::Stuck,
        SeenKind::Through,
        SeenKind::Fast,
        SeenKind::Pops,
        SeenKind::Sound,
        SeenKind::Frame,
        SeenKind::Field,
        SeenKind::Thing,
        SeenKind::Cut,
        SeenKind::Crowd,
        SeenKind::Line,
        SeenKind::Item,
        SeenKind::Painted,
        SeenKind::Place,
        SeenKind::Strays,
        SeenKind::Bar,
        SeenKind::Covered,
        SeenKind::Unanimated,
        SeenKind::Overtaken,
        SeenKind::Never,
        SeenKind::CutTask,
        SeenKind::Climbs,
        SeenKind::Hidden,
    ];

    /// Its word, its code, what it is.
    const fn told(self) -> (&'static str, &'static str, &'static str) {
        match self {
            SeenKind::View => ("view", "R-PLAY-VIEW", "who speaks is out of the picture, or hidden by the box"),
            SeenKind::Absent => ("absent", "R-PLAY-ABSENT", "the one spoken to is not in the picture"),
            SeenKind::Wall => ("wall", "R-PLAY-WALL", "a body at rest inside the backdrop"),
            SeenKind::On => ("on", "R-PLAY-ON", "two bodies at rest on one another"),
            SeenKind::Stuck => ("stuck", "R-PLAY-STUCK", "a walk that does not move forward"),
            SeenKind::Through => ("through", "R-PLAY-THROUGH", "a walk through the backdrop"),
            SeenKind::Fast => ("fast", "R-PLAY-FAST", "a line gone before it could be read"),
            SeenKind::Pops => ("pops", "R-PLAY-POPS", "someone appears or disappears all at once, in the picture"),
            SeenKind::Sound => ("sound", "R-PLAY-SOUND", "a sound waited for whose length is not known"),
            SeenKind::Frame => ("frame", "R-PLAY-FRAME", "the shot or the fight keeps someone who stays out of the picture"),
            SeenKind::Field => ("field", "R-PLAY-FIELD", "someone of the crowd on a fight's field"),
            SeenKind::Thing => ("thing", "R-PLAY-THING", "a thing put inside the backdrop"),
            SeenKind::Cut => ("cut", "R-PLAY-CUT", "a large body cut by the edge of the picture"),
            SeenKind::Crowd => ("crowd", "R-PLAY-CROWD", "the crowd, placed otherwise than written"),
            SeenKind::Line => ("line", "R-PLAY-LINE", "what the game notes about a line"),
            SeenKind::Item => ("item", "R-PLAY-ITEM", "an item held or put otherwise than written"),
            SeenKind::Painted => ("painted", "R-PLAY-PAINTED", "a variant shown from a side it is not painted from"),
            SeenKind::Place => ("place", "R-PLAY-PLACE", "a place found otherwise than written"),
            SeenKind::Strays => ("strays", "R-PLAY-STRAYS", "someone walks out of the picture and stays there, never gone (no exit, fade or smoke)"),
            SeenKind::Bar => ("bar", "R-PLAY-BAR", "a bar of life shows over one fainted, fading out or gone"),
            SeenKind::Covered => ("covered", "R-PLAY-COVERED", "a thing held covers most of who holds it"),
            SeenKind::Unanimated => ("unanimated", "R-PLAY-UNANIMATED", "an animation its sprite does not have, or a way with no steps: its idle shows"),
            SeenKind::Overtaken => (
                "overtaken",
                "R-OVERTAKEN",
                "two tasks order the same channel of one actor in the same frame (moving, looking, a pose, speaking): the first is overtaken at once",
            ),
            SeenKind::Never => ("never", "R-NEVER", "a `when` whose event never happened in its scene, as it played: its lines never played"),
            SeenKind::CutTask => {
                ("cut_task", "R-CUT-TASK", "a task cut at its scene's end while it moved someone on the screen: its move stopped where it was")
            }
            SeenKind::Climbs => (
                "climbs",
                "R-PLAY-CLIMBS",
                "someone slides far up the screen on the ground as if rising: drawn behind what stands lower, under the place's top (rise, shift … high, fly)",
            ),
            SeenKind::Hidden => (
                "hidden",
                "R-PLAY-HIDDEN",
                "who speaks is hidden more than half, by the decor's top (a roof, a crown) or by someone or something in front of them",
            ),
            SeenKind::Other => ("other", "R-PLAY-OTHER", "what the game sees, of another kind"),
        }
    }

    pub const fn word(self) -> &'static str {
        self.told().0
    }

    pub const fn code(self) -> &'static str {
        self.told().1
    }

    pub const fn meaning(self) -> &'static str {
        self.told().2
    }

    /// By its word (`Other` for none).
    pub fn named(word: &str) -> SeenKind {
        SeenKind::ALL.into_iter().find(|kind| kind.word() == word).unwrap_or(SeenKind::Other)
    }

    /// What is seen wrong on the screen, whatever the scene means: a remark;
    /// any other kind, a detail.
    pub const fn counts(self) -> bool {
        matches!(
            self,
            SeenKind::View
                | SeenKind::Absent
                | SeenKind::Wall
                | SeenKind::On
                | SeenKind::Stuck
                | SeenKind::Through
                | SeenKind::Fast
                | SeenKind::Pops
                | SeenKind::Sound
                | SeenKind::Strays
                | SeenKind::Bar
                | SeenKind::Covered
                | SeenKind::Unanimated
                | SeenKind::Overtaken
                | SeenKind::Never
                | SeenKind::Climbs
                | SeenKind::Hidden
        )
    }

    /// What `scene_player check --strict` fails on: the defects a film must
    /// never ship with, each time it is seen (never a detail there).
    pub const fn strict(self) -> bool {
        matches!(self, SeenKind::Strays | SeenKind::Bar | SeenKind::Covered | SeenKind::Unanimated)
    }
}

impl fmt::Display for SeenKind {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        out.write_str(self.word())
    }
}

pub mod codes {
    /// No property has that name (the nearest are given).
    pub const PROP_UNKNOWN: &str = "E-PROP-UNKNOWN";
    /// That kind of node has no such property (`radius` on a body).
    pub const PROP_KIND: &str = "E-PROP-KIND";
    /// A property given without its value.
    pub const VALUE_MISSING: &str = "E-VALUE-MISSING";
    /// A value that is not of the property's type (`red` for an angle).
    pub const VALUE_TYPE: &str = "E-VALUE-TYPE";
    /// A value no node can take: not a finite number, a negative size.
    pub const VALUE_IMPOSSIBLE: &str = "E-VALUE-IMPOSSIBLE";
    /// No node of the scene has that name.
    pub const NODE_UNKNOWN: &str = "E-NODE-UNKNOWN";
    /// No kind of node made by `node` has that name.
    pub const NODE_KIND: &str = "E-NODE-KIND";
    /// A node's name already someone's or something's of the scene.
    pub const NODE_TAKEN: &str = "E-NODE-TAKEN";
    /// A node that cannot hang on another (the caption, an emitter, a crowd).
    pub const ATTACH_KIND: &str = "E-ATTACH-KIND";
    /// A node hung on itself, or on one that hangs on it.
    pub const ATTACH_LOOP: &str = "E-ATTACH-LOOP";
    /// A rig's file not found, or not read.
    pub const RIG_FILE: &str = "E-RIG-FILE";
    /// A line of a rig's file that is wrong: its line said.
    pub const RIG_LINE: &str = "E-RIG-LINE";
    /// A character's sprite sheet not found, or its cells wrong.
    pub const SHEET_FILE: &str = "E-CHARACTER-SHEET";
    /// An animation of a character wrong: its cells, its pace, its row.
    pub const SHEET_ANIM: &str = "E-CHARACTER-ANIM";
    /// A track of a property that does not animate (`prop` sets it).
    pub const TRACK_STILL: &str = "E-TRACK-PROP-STILL";
    /// An ease no one knows.
    pub const EASE_UNKNOWN: &str = "E-EASE-UNKNOWN";
    /// A track waited for that never ends (it loops).
    pub const TRACK_ENDLESS: &str = "R-TRACK-ENDLESS";
    /// A line of `anim` or of a `keys` block that does not read.
    pub const TRACK_FORM: &str = "E-TRACK-FORM";
    /// A key of a `keys` block that does not read: its time, its value.
    pub const TRACK_KEY: &str = "E-TRACK-KEY";
    /// A path no `path` line made.
    pub const PATH_UNKNOWN: &str = "E-PATH-UNKNOWN";
    /// A path's points that do not read, or fewer than two.
    pub const PATH_POINTS: &str = "E-PATH-POINTS";
    /// A value past what the registry advises: played as asked.
    pub const OUT_OF_RANGE: &str = "R-OUT-OF-RANGE";

    /// A place the stage could not find as written, as the film played.
    pub const SEEN_WRONG: &str = "E-PLAY-PLACE";
    /// What a rehearsal saw, of no kind of its own.
    pub const SEEN_OTHER: &str = "R-PLAY-OTHER";

    /// The code of what a rehearsal saw: by its kind, a remark; wrong (the
    /// film does not play as written), [`SEEN_WRONG`].
    pub fn seen(kind: super::SeenKind, wrong: bool) -> &'static str {
        match wrong {
            true => SEEN_WRONG,
            false => kind.code(),
        }
    }

    /// The codes of what a rehearsal sees, with what each means.
    pub fn seen_all() -> Vec<(&'static str, &'static str)> {
        let seen = super::SeenKind::ALL.iter().map(|kind| (kind.code(), kind.meaning()));
        seen.chain([(SEEN_WRONG, "a place the scene does not find as written"), (SEEN_OTHER, super::SeenKind::Other.meaning())]).collect()
    }

    /// Every code of the engine, with what it means: those given here, then
    /// those of what a rehearsal sees.
    pub fn every() -> Vec<(&'static str, &'static str)> {
        ALL.iter().copied().chain(seen_all()).collect()
    }

    /// Every code, with what it means.
    pub const ALL: &[(&str, &str)] = &[
        (PROP_UNKNOWN, "no property has this name (the nearest are given)"),
        (PROP_KIND, "this kind of node does not have this property"),
        (VALUE_MISSING, "a property without its value"),
        (VALUE_TYPE, "a value that is not of the property's type"),
        (VALUE_IMPOSSIBLE, "a value no node can take: not a finite number, a negative size"),
        (NODE_UNKNOWN, "no node of the scene has this name"),
        (NODE_KIND, "no kind of node has this name"),
        (NODE_TAKEN, "this name is already someone's or something's in the scene"),
        (ATTACH_KIND, "this node does not attach (the caption, an emitter, a crowd)"),
        (ATTACH_LOOP, "a node attached to itself, or to a node already hanging on it"),
        (RIG_FILE, "a rig's file not found or not readable"),
        (RIG_LINE, "a wrong line in a rig's file (its line is given)"),
        (SHEET_FILE, "a character's sheet not found, or its cells wrong"),
        (SHEET_ANIM, "a character's animation wrong: its cells, its pace, its row"),
        (TRACK_STILL, "a track of a property that does not animate (set sets it at once)"),
        (EASE_UNKNOWN, "an unknown ease (the “Eases” list in film/FILMS.md)"),
        (TRACK_ENDLESS, "a looping track never ends: the film does not wait for it (“&”, “stop anim”)"),
        (TRACK_FORM, "a badly formed anim or keys line: <prop> [from] -> <to> in 2s"),
        (TRACK_KEY, "an unreadable key of a keys block: <t> <value> [ease]"),
        (PATH_UNKNOWN, "a path no “path” line made"),
        (PATH_POINTS, "the points of a path: x y, x y, … (two at least)"),
        (OUT_OF_RANGE, "a value outside what the registry advises, played as it is"),
    ];
}

/// Why a line cannot be read as a beat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    /// There is nothing on it.
    Empty,
    /// No command has that name; the nearest one, if any is near.
    Unknown { word: String, close: Option<&'static str> },
    /// The command is known, what follows it is not what it wants.
    Malformed { word: String },
}

impl fmt::Display for ParseError {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::Empty => write!(out, "empty line"),
            ParseError::Unknown { word, close: Some(close) } => write!(out, "unknown command “{word}” (“{close}”?)"),
            ParseError::Unknown { word, close: None } => write!(out, "unknown command “{word}”"),
            ParseError::Malformed { word } => write!(out, "“{word}” badly written (see COMMANDS.md)"),
        }
    }
}

impl std::error::Error for ParseError {}

/// What fills a hole of a message the engine writes: words, or someone it
/// names.
pub(crate) enum Arg {
    Words(String),
    Who(crate::who::Who),
}

impl From<crate::who::Who> for Arg {
    fn from(who: crate::who::Who) -> Self {
        Arg::Who(who)
    }
}

impl From<String> for Arg {
    fn from(words: String) -> Self {
        Arg::Words(words)
    }
}

impl From<&str> for Arg {
    fn from(words: &str) -> Self {
        Arg::Words(words.to_string())
    }
}

/// A message the engine writes, its holes (`{}`) filled in turn: those it
/// names are written as a film's tools read them (`species m25`), and a
/// Pokémon of the scene is kept typed (`Said::mentions`), to be said by the
/// name the film gives (`film::Written::by_name`). See `told!`.
pub(crate) fn telling(template: &str, args: impl IntoIterator<Item = Arg>) -> diagnostics::Said {
    use crate::who::Who;
    let mut args = args.into_iter();
    let mut pieces = template.split("{}");
    let mut said = diagnostics::Said::default().words(pieces.next().unwrap_or_default());
    for piece in pieces {
        said = match args.next() {
            Some(Arg::Words(words)) => said.words(&words),
            Some(Arg::Who(who)) => {
                let written = format!("species {who}");
                match who {
                    Who::Monster(species) => said.naming(&written, species, 0),
                    Who::Another { species, copy } => said.naming(&written, species, copy),
                    _ => said.words(&written),
                }
            }
            None => said,
        };
        said = said.words(piece);
    }
    said
}

/// `told!("{} walks through the backdrop, {}", who, where)`: a message, as
/// [`telling`] writes it.
macro_rules! told {
    ($template:literal $(, $arg:expr)* $(,)?) => {
        $crate::problem::telling($template, [$($crate::problem::Arg::from($arg)),*])
    };
}
pub(crate) use told;

/// A point as whoever writes a scene reads it: `(300, 150)`.
pub(crate) fn point(at: glam::Vec2) -> String {
    format!("({}, {})", at.x.round(), at.y.round())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_unique_and_said() {
        for (at, (code, meaning)) in codes::ALL.iter().enumerate() {
            assert!(code.starts_with("E-") || code.starts_with("R-"), "{code}");
            assert!(!meaning.is_empty());
            assert!(codes::ALL[..at].iter().all(|(other, _)| other != code), "{code} twice");
        }
        let every = codes::every();
        for (at, (code, _)) in every.iter().enumerate() {
            assert!(every[..at].iter().all(|(other, _)| other != code), "{code} twice");
        }
    }

    #[test]
    fn what_is_seen_has_a_code_by_its_kind() {
        assert_eq!(codes::seen(SeenKind::View, false), "R-PLAY-VIEW");
        assert_eq!(codes::seen(SeenKind::Place, true), codes::SEEN_WRONG);
        assert_eq!(codes::seen(SeenKind::Other, false), codes::SEEN_OTHER);
        for kind in SeenKind::ALL {
            assert_eq!(SeenKind::named(kind.word()), kind);
        }
    }

    #[test]
    fn those_a_message_names_are_kept_typed_as_it_writes_them() {
        use crate::who::Who;
        let said = told!("{} hides {} from {}.", Who::Monster(25), Who::Another { species: 25, copy: 2 }, Who::Character(0));
        assert_eq!(said.text, "species m25 hides species m25.2 from species 0.");
        let named: Vec<(u16, u16, &str)> = said.mentions.iter().map(|mention| (mention.species, mention.copy, mention.at.of(&said.text))).collect();
        assert_eq!(named, [(25, 0, "species m25"), (25, 2, "species m25.2")]);
    }
}
