//! The events of the language's v3 (step 5): what a film waits for, tests
//! or reacts to (`when`, `whenever`, `until`, a `race`'s branch), each a
//! [`Watch`] the director keeps, by its number, from the line that arms it
//! (`watch <n> …`) to the scene's end.
//!
//! How they are tested, the same every time the film plays:
//!
//! - **After the stage moved.** At the start of each frame, before any task
//!   or the scene's course plays, every watch is tested on the stage as the
//!   frame before left it, in the order of its number (the order the film
//!   writes them in). What reacts then plays in that frame; nothing it does
//!   is tested before the next one: an event set off in a frame is seen by
//!   the others only in the next.
//! - **On a change.** A watch happens when one of its conditions ([`Leaf`],
//!   `e1 or e2`, `any g …`: each one of them) goes from false to true; armed,
//!   each is read as it is then, so one already true waits to be false
//!   first. `after 2s` counts from the arming.
//! - **Only the pairs written.** `a sees b` tests a and b, never everyone
//!   against everyone; its line of sight is short, a step every 4 pixels
//!   on the place's 8-pixel grid.
//!
//! What happened is kept in the director's numbers: `_ev<n>` (those not
//! yet taken by what waits for it), `_ev<n>_count`, `_ev<n>_who`,
//! `_ev<n>_other` (their numbers), `_ev<n>_at_x`, `_ev<n>_at_y`,
//! `_ev<n>_time` (the scene's frame).

use glam::Vec2;

use crate::stage::{BodyPart, Stage};
use crate::who::Who;

/// How wide a gaze is, the whole cone, in degrees; how far it goes.
pub const GAZE: f32 = 90.0;
pub const SIGHT: f32 = 120.0;
/// Below this opacity one is not seen.
const FAINT: f32 = 0.5;

/// What happens, of one or two.
#[derive(Clone, Debug, PartialEq)]
pub enum Leaf {
    /// Their feet that near (pixels).
    Near {
        a: String,
        b: String,
        within: f32,
    },
    /// b in a's gaze, no wall between, not hidden (`could`: hidden or not).
    Sees {
        a: String,
        b: String,
        within: f32,
        could: bool,
    },
    /// Their footprints and their heights overlap.
    Hits {
        a: String,
        b: String,
    },
    /// Its animation on the step that strikes.
    Strikes(String),
    /// Gone from the stage (a grenade blown up).
    GoesOff(String),
    /// No life left.
    Ko(String),
    /// Standing, its way over; on its way.
    Arrives(String),
    Leaves(String),
    /// So many frames from the arming.
    After(f32),
    /// On the ground, not in the air: from the air, it lands.
    Lands(String),
    /// Its line showing (the box, a bubble); its line closed.
    Says(String),
    Said(String),
    /// One of its kind gone from the stage (`any grenade goes_off`: each
    /// of `grenade`, `grenade2`, one made `new`…), each time one goes.
    AnyGoesOff(String),
}

/// What a leaf found: true or not, who and where.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Found {
    pub holds: bool,
    pub who: Option<Who>,
    pub other: Option<Who>,
    pub at: Option<Vec2>,
}

/// An event watched: its conditions (any of them), each as it was.
#[derive(Clone, Debug, PartialEq)]
pub struct Watch {
    pub leaves: Vec<Leaf>,
    pub was: Vec<bool>,
    /// Where each one's subject was last seen (a thing gone: where it went off).
    pub last: Vec<Option<Vec2>>,
    /// The scene's frame it was armed at.
    pub armed: f32,
    /// Waited for once (`when`): told if it never happens (`R-NEVER`).
    pub once: bool,
    /// The film's line that armed it.
    pub line: i32,
    pub count: u32,
    /// For each `any … goes_off`, those of its kind on the stage when last
    /// tested, and where.
    pub members: Vec<Vec<(Who, Vec2)>>,
}

/// Whether two are of one kind: the same species, object, item or drawing,
/// whichever copy (`d0`, `d0.3`).
pub fn of_a_kind(a: Who, b: Who) -> bool {
    let kind = |one: Who| one.to_string().split('.').next().map(str::to_string);
    kind(a) == kind(b)
}

impl Watch {
    /// Those of a kind on the stage now, and where.
    pub fn of_kind(stage: &Stage, kind: Option<Who>) -> Vec<(Who, Vec2)> {
        let Some(kind) = kind else { return Vec::new() };
        stage.cast.iter().filter(|(one, _)| of_a_kind(**one, kind)).map(|(one, actor)| (*one, actor.position)).collect()
    }
}

impl Leaf {
    /// Whether it is a state that holds for a while (near, sees, hits, ko,
    /// gone), not a change that only happens (arrives, lands, said): a line
    /// waiting for a state that holds already goes on.
    pub fn is_state(&self) -> bool {
        matches!(self, Leaf::Near { .. } | Leaf::Sees { .. } | Leaf::Hits { .. } | Leaf::Ko(_) | Leaf::GoesOff(_) | Leaf::Strikes(_))
    }

    /// The leaves written as the engine's words: `near a b 40`, `sees a b
    /// 120 [could]`, `hits a b`, `strikes a`, `goes_off a`, `ko a`,
    /// `arrives a`, `leaves a`, `after 30`.
    pub fn read(words: &[String]) -> Option<Leaf> {
        let word = |at: usize| words.get(at).cloned();
        let number = |at: usize| words.get(at).and_then(|word| word.parse::<f32>().ok());
        Some(match words.first()?.as_str() {
            "near" => Leaf::Near { a: word(1)?, b: word(2)?, within: number(3)? },
            "sees" => Leaf::Sees { a: word(1)?, b: word(2)?, within: number(3).unwrap_or(SIGHT), could: word(4).as_deref() == Some("could") },
            "hits" => Leaf::Hits { a: word(1)?, b: word(2)? },
            "strikes" => Leaf::Strikes(word(1)?),
            "goes_off" if word(2).as_deref() == Some("any") => Leaf::AnyGoesOff(word(1)?),
            "goes_off" => Leaf::GoesOff(word(1)?),
            "lands" => Leaf::Lands(word(1)?),
            "says" => Leaf::Says(word(1)?),
            "said" => Leaf::Said(word(1)?),
            "ko" => Leaf::Ko(word(1)?),
            "arrives" => Leaf::Arrives(word(1)?),
            "leaves" => Leaf::Leaves(word(1)?),
            "after" => Leaf::After(number(1)?),
            _ => return None,
        })
    }

    /// As the engine writes it.
    #[cfg(test)]
    pub fn words(&self) -> Vec<String> {
        let owned = |words: &[&str]| words.iter().map(|word| word.to_string()).collect::<Vec<_>>();
        match self {
            Leaf::Near { a, b, within } => owned(&["near", a, b, &within.to_string()]),
            Leaf::Sees { a, b, within, could } => {
                let mut words = owned(&["sees", a, b, &within.to_string()]);
                if *could {
                    words.push("could".to_string());
                }
                words
            }
            Leaf::Hits { a, b } => owned(&["hits", a, b]),
            Leaf::Strikes(a) => owned(&["strikes", a]),
            Leaf::GoesOff(a) => owned(&["goes_off", a]),
            Leaf::Ko(a) => owned(&["ko", a]),
            Leaf::Arrives(a) => owned(&["arrives", a]),
            Leaf::Leaves(a) => owned(&["leaves", a]),
            Leaf::After(frames) => owned(&["after", &frames.to_string()]),
            Leaf::Lands(a) => owned(&["lands", a]),
            Leaf::Says(a) => owned(&["says", a]),
            Leaf::Said(a) => owned(&["said", a]),
            Leaf::AnyGoesOff(a) => owned(&["goes_off", a, "any"]),
        }
    }

    /// Whether it holds now, no one speaking.
    #[cfg(test)]
    pub fn test(&self, stage: &Stage, who: &dyn Fn(&str) -> Option<Who>, hidden: &dyn Fn(Who) -> bool, since: f32) -> Found {
        self.test_with(stage, who, hidden, &|_| false, since)
    }

    /// Whether it holds now: `who` names someone by his word (his code, a
    /// number holding him), `hidden` whether someone hides (`hide`),
    /// `speaking` whether his line shows, `since` the frames from the
    /// arming. (`AnyGoesOff` is the director's, who keeps who was there.)
    pub fn test_with(
        &self,
        stage: &Stage,
        who: &dyn Fn(&str) -> Option<Who>,
        hidden: &dyn Fn(Who) -> bool,
        speaking: &dyn Fn(Who) -> bool,
        since: f32,
    ) -> Found {
        let feet = |one: Who| stage.cast.get(&one).map(|actor| actor.position);
        let two = |a: &str, b: &str| Some((who(a)?, who(b)?));
        let found = |holds: bool, a: Option<Who>, b: Option<Who>| Found { holds, who: a, other: b, at: a.and_then(feet) };
        match self {
            Leaf::Near { a, b, within } => match two(a, b) {
                Some((a, b)) => found(feet(a).zip(feet(b)).is_some_and(|(p, q)| p.distance(q) <= *within), Some(a), Some(b)),
                None => Found::default(),
            },
            Leaf::Sees { a, b, within, could } => match two(a, b) {
                Some((a, b)) => found(stage.gaze(a, b, *within) && (*could || !hides(stage, b, hidden)), Some(a), Some(b)),
                None => Found::default(),
            },
            Leaf::Hits { a, b } => match two(a, b) {
                Some((a, b)) => found(stage.touch(a, b), Some(a), Some(b)),
                None => Found::default(),
            },
            Leaf::Strikes(a) => {
                let a = who(a);
                let striking = a.and_then(|a| stage.cast.get(&a)?.showing).is_some_and(|showing| showing.mark == assets_hit_mark());
                found(striking, a, None)
            }
            Leaf::GoesOff(a) => {
                let a = who(a);
                Found { holds: a.is_some_and(|a| !stage.cast.contains_key(&a)), who: a, other: None, at: None }
            }
            Leaf::Ko(a) => {
                let a = who(a);
                // (No life left in his bar, or fainted with none: lying in
                // his Faint animation, held.)
                let actor = a.and_then(|a| stage.cast.get(&a));
                let fainted = actor.is_some_and(|actor| actor.staged == Some(FAINT_GROUP));
                found(actor.and_then(|actor| actor.bar).is_some_and(|life| life <= 0.0) || fainted, a, None)
            }
            Leaf::Arrives(a) | Leaf::Leaves(a) => {
                let a = who(a);
                let moving = a.and_then(|a| stage.read(a, "moving")) == Some(crate::props::Reading::Bool(true));
                let on = a.is_some_and(|a| stage.cast.contains_key(&a));
                found(on && moving == matches!(self, Leaf::Leaves(_)), a, None)
            }
            Leaf::After(frames) => Found { holds: since >= *frames, ..Found::default() },
            Leaf::Lands(a) => {
                let a = who(a);
                let grounded = a.and_then(|a| stage.cast.get(&a)).is_some_and(|actor| actor.air.arc.is_none() && actor.shown_height() <= 0.5);
                found(grounded, a, None)
            }
            Leaf::Says(a) | Leaf::Said(a) => {
                let a = who(a);
                let says = a.is_some_and(|a| speaking(a) || stage.words.bubbles.iter().any(|bubble| bubble.who == a));
                found(says == matches!(self, Leaf::Says(_)), a, None)
            }
            Leaf::AnyGoesOff(_) => Found::default(),
        }
    }
}

/// The group of the Faint animation (`assets::tables`, "Faint").
const FAINT_GROUP: usize = 33;

/// The step that strikes, as a sprite marks it (`assets::tables::HIT_MARK`).
const fn assets_hit_mark() -> u8 {
    2
}

/// Whether one is hidden from sight: crouched behind something (`hide`),
/// not shown, or faint.
fn hides(stage: &Stage, one: Who, hidden: &dyn Fn(Who) -> bool) -> bool {
    hidden(one) || stage.cast.get(&one).is_none_or(|actor| !actor.seen() || actor.looks.opacity < FAINT) || stage.under_upper(one)
}

impl Stage {
    /// Whether the place's upper layer (tree crowns, roofs) covers one: his
    /// head and his middle under it, as it is drawn over him; not one told
    /// a rank over it.
    pub fn under_upper(&self, one: Who) -> bool {
        let (Some(upper), Some(actor)) = (self.place.upper.as_ref(), self.cast.get(&one)) else { return false };
        if self.over_place_upper(one) {
            return false;
        }
        let feet = self.sorted_feet(one);
        [BodyPart::Head, BodyPart::Middle].into_iter().all(|part| upper.covers(self.body_point(one, part).unwrap_or(actor.position), feet))
    }
}

impl Stage {
    /// Whether b is in a's gaze (a cone of `GAZE` round where a faces,
    /// from a's head, so far), its head or its middle, with no wall between:
    /// the place's grid (8 pixels) and the walls of a place one walks in,
    /// a step every 4 pixels.
    pub fn gaze(&self, a: Who, b: Who, within: f32) -> bool {
        let (Some(watcher), Some(_)) = (self.cast.get(&a), self.cast.get(&b)) else { return false };
        let eye = self.body_point(a, BodyPart::Head).unwrap_or(watcher.position);
        let ahead = crate::stage::facing(watcher.direction).normalize_or_zero();
        let half = (GAZE.to_radians() / 2.0).cos();
        [BodyPart::Head, BodyPart::Middle].into_iter().filter_map(|part| self.body_point(b, part)).any(|seen| {
            let gap = seen - eye;
            gap.length() <= within && (gap.length() < 4.0 || gap.normalize().dot(ahead) >= half) && self.clear_between(eye, seen)
        })
    }

    /// Whether nothing solid is on the straight line between two points.
    pub fn clear_between(&self, from: Vec2, to: Vec2) -> bool {
        let steps = ((to - from).length() / 4.0).ceil().max(1.0) as usize;
        (1..steps).all(|step| {
            let at = from + (to - from) * (step as f32 / steps as f32);
            !self.place.ground.as_ref().is_some_and(|ground| ground.blocked(at, 0)) && !self.play.walls.iter().any(|wall| wall.holds(at, 0.0))
        })
    }

    /// Whether two bodies touch: their footprints on the ground (a circle a
    /// quarter of what shows of them wide, 8 to 20 pixels round), and their
    /// heights over it.
    pub fn touch(&self, a: Who, b: Who) -> bool {
        let (Some(first), Some(second)) = (self.cast.get(&a), self.cast.get(&b)) else { return false };
        let reach = |actor: &crate::stage::Actor| actor.drawn.map_or(8.0, |drawn| (drawn.x * actor.looks.scale / 4.0).clamp(8.0, 20.0));
        let tall = |actor: &crate::stage::Actor| actor.drawn.map_or(16.0, |drawn| drawn.y * actor.looks.scale);
        let ground = first.position.distance(second.position) <= reach(first) + reach(second);
        let (low, high) = (first.shown_height(), second.shown_height());
        ground && (low - high).abs() <= (tall(first) + tall(second)) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::Ground;

    fn stage_of(ground: Option<Ground>) -> (Stage, Who, Who) {
        let mut stage = Stage::default();
        stage.place.ground = ground;
        let (guard, agent) = (Who::Monster(198), Who::Monster(25));
        // (The guard faces right, 3; the agent before him.)
        stage.put(guard, Vec2::new(40.0, 80.0), 3);
        stage.put(agent, Vec2::new(120.0, 80.0), 1);
        (stage, guard, agent)
    }

    #[test]
    fn one_sees_in_his_gaze_not_through_a_wall_nor_one_hidden() {
        let (mut stage, guard, agent) = stage_of(None);
        let named = |word: &str| Who::parse(word);
        let nobody = |_: Who| false;
        let sees = Leaf::Sees { a: guard.to_string(), b: agent.to_string(), within: SIGHT, could: false };
        assert!(sees.test(&stage, &named, &nobody, 0.0).holds);
        // (Turned away: out of his gaze.)
        stage.cast.get_mut(&guard).expect("put").direction = 7;
        assert!(!sees.test(&stage, &named, &nobody, 0.0).holds);
        stage.cast.get_mut(&guard).expect("put").direction = 3;
        // (Hidden: not seen; but he could see him.)
        assert!(!sees.test(&stage, &named, &|one| one == agent, 0.0).holds);
        let could = Leaf::Sees { a: guard.to_string(), b: agent.to_string(), within: SIGHT, could: true };
        assert!(could.test(&stage, &named, &|one| one == agent, 0.0).holds);
        // (A wall of the grid between them.)
        let mut rows = vec![vec![false; 30]; 20];
        for row in &mut rows {
            row[10] = true;
        }
        let (stage, ..) = stage_of(Some(Ground::new(rows)));
        assert!(!sees.test(&stage, &named, &nobody, 0.0).holds);
    }

    #[test]
    fn one_under_the_place_s_upper_layer_is_not_seen() {
        let (mut stage, guard, agent) = stage_of(None);
        let named = |word: &str| Who::parse(word);
        let nobody = |_: Who| false;
        let sees = Leaf::Sees { a: guard.to_string(), b: agent.to_string(), within: SIGHT, could: false };
        // (A roof over the agent, meeting the ground below his feet.)
        let (wide, high) = (30, 20);
        let mut lines = vec![0u16; wide * high];
        for row in 0..12 {
            for column in 12..18 {
                lines[row * wide + column] = 96;
            }
        }
        stage.place.upper = Some(crate::stage::UpperLayer { tiles_wide: wide, ground_line: std::sync::Arc::new(lines), ..Default::default() });
        assert!(stage.under_upper(agent));
        assert!(!sees.test(&stage, &named, &nobody, 0.0).holds);
        let could = Leaf::Sees { a: guard.to_string(), b: agent.to_string(), within: SIGHT, could: true };
        assert!(could.test(&stage, &named, &nobody, 0.0).holds);
        // (Below the roof's line: before it, seen.)
        stage.cast.get_mut(&agent).expect("put").position = Vec2::new(120.0, 100.0);
        assert!(!stage.under_upper(agent));
    }

    #[test]
    fn one_lands_speaks_and_is_of_a_kind() {
        let (stage, guard, agent) = stage_of(None);
        let named = |word: &str| Who::parse(word);
        let nobody = |_: Who| false;
        assert!(Leaf::Lands(guard.to_string()).test(&stage, &named, &nobody, 0.0).holds);
        let speaking = |one: Who| one == agent;
        assert!(Leaf::Says(agent.to_string()).test_with(&stage, &named, &nobody, &speaking, 0.0).holds);
        assert!(!Leaf::Said(agent.to_string()).test_with(&stage, &named, &nobody, &speaking, 0.0).holds);
        assert!(Leaf::Said(guard.to_string()).test_with(&stage, &named, &nobody, &speaking, 0.0).holds);
        let (one, copy) = (Who::parse("d0").expect("a drawing"), Who::parse("d0.3").expect("a copy"));
        assert!(of_a_kind(one, copy) && !of_a_kind(one, guard));
        assert_eq!(Leaf::read(&Leaf::AnyGoesOff("d0".into()).words()), Some(Leaf::AnyGoesOff("d0".into())));
    }

    #[test]
    fn near_and_hits_go_by_feet_and_heights() {
        let (mut stage, guard, agent) = stage_of(None);
        let named = |word: &str| Who::parse(word);
        let near = Leaf::Near { a: guard.to_string(), b: agent.to_string(), within: 40.0 };
        assert!(!near.test(&stage, &named, &|_| false, 0.0).holds);
        stage.cast.get_mut(&agent).expect("put").position = Vec2::new(70.0, 80.0);
        assert!(near.test(&stage, &named, &|_| false, 0.0).holds);
        let hits = Leaf::Hits { a: guard.to_string(), b: agent.to_string() };
        assert!(!hits.test(&stage, &named, &|_| false, 0.0).holds);
        stage.cast.get_mut(&agent).expect("put").position = Vec2::new(50.0, 80.0);
        assert!(hits.test(&stage, &named, &|_| false, 0.0).holds);
        assert_eq!(Leaf::read(&near.words()), Some(near));
    }

    #[test]
    fn one_fainted_is_ko_with_no_fight() {
        let (mut stage, _, agent) = stage_of(None);
        let named = |word: &str| Who::parse(word);
        let ko = Leaf::Ko(agent.to_string());
        assert!(!ko.test(&stage, &named, &|_| false, 0.0).holds);
        stage.cast.get_mut(&agent).expect("put").cue(crate::stage::Cue::Anim { group: FAINT_GROUP, play: crate::beat::Play::Hold(0) });
        assert!(ko.test(&stage, &named, &|_| false, 0.0).holds);
    }
}
