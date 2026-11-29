//! The numbers and words a scene keeps.

use super::declare::{Text, declare};
use super::parse::Fields;
use super::*;

/// The numbers and words a scene keeps.
#[derive(Clone, Debug, PartialEq)]
pub enum DataBeat {
    /// A number given a value, added to, or drawn by chance (below that).
    Set {
        var: String,
        value: Value,
    },
    Add {
        var: String,
        value: Value,
    },
    Random {
        var: String,
        from: i32,
        to: i32,
    },
    /// A number given what two others make: added (`+`), taken away (`-`),
    /// multiplied (`*`), divided (`/`), what is left of a division (`%`),
    /// the smaller or the larger (`min`, `max`).
    Calc {
        var: String,
        a: Value,
        op: String,
        b: Value,
    },
    /// A number given how far apart two of the stage are, in pixels.
    Measure {
        var: String,
        a: Who,
        b: Who,
    },
    Position {
        who: Who,
        x: String,
        y: String,
    },
    /// Two numbers given where a part of someone's body is now, as it is
    /// drawn (see `BodyPart`).
    BodyPoint {
        who: Who,
        part: String,
        x: String,
        y: String,
    },
    /// Two numbers given a property of someone or something as it is now,
    /// by its name in the registry (`props::READABLE`): a point its x and
    /// y, a number or a yes (1) its x, 0 its y.
    Read {
        who: Who,
        prop: String,
        x: String,
        y: String,
    },
    /// The same of the camera (`camera.zoom`) or the place (`place.width`).
    ReadView {
        prop: String,
        x: String,
        y: String,
    },
    /// A number given whether one sees another: near enough, in front of
    /// it within that angle (degrees, the whole cone), no wall between.
    Sees {
        var: String,
        who: Who,
        other: Who,
        distance: f32,
        angle: f32,
    },
    /// A value of the registry's (`props::READABLE`) read as it is now and
    /// kept by a name, one way for each type (`script::query`): on
    /// someone or something (his code, or a number that holds someone),
    /// `camera`, `place`, `vector` (given its two numbers), or a list kept
    /// before; given what the property takes, as words (numbers, names of
    /// numbers, someone).
    Get {
        var: String,
        of: String,
        prop: String,
        args: Vec<String>,
    },
    /// An event watched from now on, by its number (`script::events`):
    /// any of its conditions, each as the engine writes it (`near a b
    /// 40`, `sees a b 120`…); `once`, waited for once (`when`); `now`,
    /// waited for by a line (`wait until`, `until`, a race's branch): a
    /// state that holds already (near, sees, hits, ko) happens at once.
    Watch {
        id: u32,
        once: bool,
        now: bool,
        leaves: Vec<Vec<String>>,
    },
    /// An event watched no more.
    Unwatch(u32),
    /// A number given 1 if a condition of an event holds now, else 0
    /// (`holds seen sees a b 120 could`): `a could_see b` as a value.
    Holds {
        var: String,
        leaf: Vec<String>,
    },
    /// A number given 1 if the two are the same, else 0: words kept (a
    /// text, `movement`), someone (by his code, or a number holding him),
    /// a number, a word as written.
    Same {
        var: String,
        a: String,
        b: String,
    },
    /// Words kept by a name (`{name}` in words puts them in).
    SetText {
        var: String,
        text: String,
    },
    /// A countdown, in frames (none: stopped): the seconds left given as
    /// `timer`, 0 once over.
    /// A countdown: the number it is read by (`timer`, or `timer_<name>`
    /// for one named), its frames (none: stopped).
    Timer {
        var: String,
        frames: Option<Frames>,
    },
}

declare! {
    DataBeat;
    hand: "calc", "get", "holds", "random", "same", "settext", "timer", "unwatch", "watch";
    "set" => Set { var: Text, value: Value },
    "add" => Add { var: Text, value: Value = Value::parse("1") },
    "measure" => Measure { var: Text, a: Who, b: Who },
    "sees" => Sees { var: Text, who: Who, other: Who, distance: f32 = 64.0, angle: f32 = 90.0 },
    "position" => Position { who: Who, x: Text, y: Text },
    "bodypoint" => BodyPoint { who: Who, part: Text, x: Text, y: Text },
    "read" => Read { who: Who, prop: Text, x: Text, y: Text },
    "readview" => ReadView { prop: Text, x: Text, y: Text },
}

/// Each of these commands as a film writes it: its forms (`name:kind`, a
/// part between brackets left out, `rest...` the words left) and what it
/// does, for the language and the docs (see `forms`).
pub(in crate::beat) const FORMS: &[Form] = &[
    Form::new("add", &["name:word [value:number]"], "adds (1 by default; `-1` takes away)"),
    Form::new(
        "calc",
        &["name:word a:word op:word b:number"],
        "`+` `-` `*` `/` (decimal: 7 / 2 is 3.5) `div` (whole: 7 div 2 is 3) `%` (the remainder) `min` `max` (a division by 0 gives 0)",
    ),
    Form::new("measure", &["name:word a:word b:number"], "the distance between the two, in pixels"),
    Form::new("position", &["who:code x:coordinate y:coordinate"], "two numbers take where they stand"),
    Form::new(
        "bodypoint",
        &["who:code head_or_hands_or_middle_or_top:word x:coordinate y:coordinate"],
        "two numbers take where a part of them is now, as drawn: their sprite's points (turned and grown with them, in the air as they are), the top of their picture; about where they are on one of usual size when the sprite says none. A film reads them as `a.head_x`, `a.head_y`, `a.hands_x`, `a.hands_y`, `a.middle_x`, `a.middle_y`, `a.top`",
    ),
    Form::new(
        "read",
        &["who:code property:word x:coordinate y:coordinate"],
        "two numbers take a property of them as it is now, by its name in the registry of what a film reads (film/FILMS.md, “What a film reads”): a point its x and y, a number or a yes (1) the first, 0 the second. A film reads them as `a.velocity`, `a.width`, `a.moving`…",
    ),
    Form::new(
        "readview",
        &["property:word x:coordinate y:coordinate"],
        "the same of the camera (`camera.zoom`, `camera.centre`) or the place (`place.width`, `place.centre`)",
    ),
    Form::new(
        "get",
        &["name:word who:code property:word rest..."],
        "a value of the registry of what a film reads (film/FILMS.md, “What a film reads”) as it is now, kept by a name one way for each type: a number as it is, a point as `name_x` `name_y`, a text as words, someone as his number, a list as `name_count` and `name_1`…; read on someone, `camera`, `place`, `vector` (its two numbers given), or a list kept before (`count`, `first`, `item i`, `nearest x y`); given what the property takes (`front 20`, `ground_at x y`, `direction_to b`). A film reads them as `a.front(20px)`, `place.exits`, `v.length`…",
    ),
    Form::new("random", &["name:word n:number", "name:word a:word b:number"], "at random from 0 to n-1 / from a to b"),
    Form::new(
        "watch",
        &["n:number rest..."],
        "an event watched from now on, tested each frame after the stage moved, in the order of its number (`once`: waited for once; `now`: waited for by a line, a state that holds already — near, sees, hits, ko — counted at the first test): `near a b 40`, `sees a b 120 [could]`, `hits a b`, `strikes a`, `goes_off a`, `ko a`, `arrives a`, `leaves a`, `after 30` (frames), several with `or`; each time one goes from false to true, `_ev<n>` and `_ev<n>_count` count it, `_ev<n>_who`, `_ev<n>_other`, `_ev<n>_at_x`, `_ev<n>_at_y`, `_ev<n>_time` tell it. A film writes `when a sees b`, `whenever a hits b`, `until a near b 40px`",
    ),
    Form::new("unwatch", &["n:number"], "the event of that number watched no more"),
    Form::new(
        "holds",
        &["name:word rest..."],
        "1 if a condition of an event (as `watch` writes it: `sees a b 120 could`, `near a b 40`, `hits a b`…) holds now, else 0. A film writes `not guard could_see agent`, `if a near b 30px`",
    ),
    Form::new("same", &["name:word first:word second:word"], "1 if the two are the same (words kept, someone, a number, a word), else 0"),
    Form::new(
        "sees",
        &["name:word watcher:word who:code [distance:number] [angle:number]"],
        "1 if the watcher sees them: close enough (64 pixels), in front of them in this cone (90 degrees), with no wall between them",
    ),
    Form::new("set", &["name:word value:number"], "a value (a number, or another name)"),
    Form::new("settext", &["name:word words..."], "words kept under this name, put into texts by `{name}`; kept in the save"),
    Form::new(
        "timer",
        &["time:duration", "off"],
        "a countdown: `timer` gives the seconds left, 0 at the end (`hud {timer} s`, `waituntil timer == 0`); as many as you like, named: `timer bomb 30s` gives `timer_bomb` (`timer(bomb)` in a film), `timer bomb off`",
    ),
];

pub(super) fn read(fields: &Fields) -> Option<DataBeat> {
    if let Some(beat) = DataBeat::declared(fields) {
        return Some(beat);
    }
    Some(match fields.verb()? {
        // (Each word as written, someone by his code: read as the scene plays.)
        "get" => {
            let words = fields.spelled();
            let (var, of, prop) = (words.get(1)?.clone(), words.get(2)?.clone(), words.get(3)?.clone());
            DataBeat::Get { var, of, prop, args: words[4..].to_vec() }
        }
        // (`watch 3 once near a b 40 or sees b a 120`, `watch 4 now sees a b 120`.)
        "watch" => {
            let words = fields.spelled();
            let id = words.get(1)?.parse().ok()?;
            let once = words.get(2).is_some_and(|word| word == "once");
            let now = words.get(2).is_some_and(|word| word == "now");
            let rest = &words[if once || now { 3 } else { 2 }..];
            let leaves: Vec<Vec<String>> = rest.split(|word| word == "or").map(<[String]>::to_vec).collect();
            if leaves.iter().any(|leaf| crate::script::events::Leaf::read(leaf).is_none()) {
                return None;
            }
            DataBeat::Watch { id, once, now, leaves }
        }
        "unwatch" => DataBeat::Unwatch(fields.spelled().get(1)?.parse().ok()?),
        "holds" => {
            let words = fields.spelled();
            let leaf = words.get(2..)?.to_vec();
            crate::script::events::Leaf::read(&leaf)?;
            DataBeat::Holds { var: words.get(1)?.clone(), leaf }
        }
        "same" => {
            let words = fields.spelled();
            if words.len() != 4 {
                return None;
            }
            DataBeat::Same { var: words[1].clone(), a: words[2].clone(), b: words[3].clone() }
        }
        "settext" => DataBeat::SetText { var: fields.named(1, "a name")?.to_string(), text: fields.named(2, "words")?.trim().to_string() },
        // (`timer 30s`, `timer off`; named, as many as wanted: `timer bomb 30s`.)
        "timer" => {
            let (var, time) = match (fields.has(1), fields.has(2)) {
                (true, true) => (format!("{}_{}", TIMER, fields.named(1, "a name")?), 2),
                (true, false) => (TIMER.to_string(), 1),
                _ => return None,
            };
            DataBeat::Timer {
                var,
                frames: match fields.word(time) {
                    Some("off") => None,
                    _ => Some(Frames(fields.frames(time)? as f32)),
                },
            }
        }
        "calc" => DataBeat::Calc {
            var: fields.named(1, "a name")?.to_string(),
            a: fields.value(2)?,
            op: fields
                .lookup(3, "a sign (+ - * / div % min max)", |op| matches!(op, "+" | "-" | "*" | "/" | "div" | "%" | "min" | "max").then(|| op.to_string()))?,
            b: fields.value(4)?,
        },
        // (`random <name> <n>`: 0 to n-1; `random <name> <a> <b>`: a to b.)
        "random" => {
            let var = || Some(fields.named(1, "a name")?.to_string());
            match (fields.whole(2)?, fields.has(3).then(|| fields.whole(3)).flatten()) {
                (from, Some(to)) => DataBeat::Random { var: var()?, from: from.min(to), to: from.max(to) },
                (below, None) => DataBeat::Random { var: var()?, from: 0, to: (below - 1).max(0) },
            }
        }
        _ => return None,
    })
}

/// The seconds a countdown has left (see `DataBeat::Timer`).
pub(crate) const TIMER: &str = "timer";
