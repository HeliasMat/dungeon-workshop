//! An actor's four channels: movement (walk, run, go, jump, follow, chase,
//! wander), gaze (turn, face, look), body (poses and gestures) and speech
//! (a line, a bubble). An order on a channel overtakes the one that held
//! it, and only that one: who walks while another task makes him talk
//! does both. Two courses ordering the same channel of the same actor in
//! the same frame is told ([`Overtaken`], `R-OVERTAKEN`): almost always a
//! slip of the pen.

use std::collections::{HashMap, HashSet};

use super::Runner;
use crate::beat::*;
use crate::who::Who;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Channel {
    Movement,
    Gaze,
    Body,
    Speech,
}

impl Channel {
    pub fn name(self) -> &'static str {
        match self {
            Channel::Movement => "movement",
            Channel::Gaze => "gaze",
            Channel::Body => "body",
            Channel::Speech => "speech",
        }
    }
}

/// Who holds a channel: the course that gave its last order, the film's
/// line it was, the frame.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Holder {
    by: Runner,
    line: i32,
    frame: u64,
}

/// Two orders on one channel in one frame, from two courses: the first
/// line and the one that overtook it.
#[derive(Clone, Debug, PartialEq)]
pub struct Overtaken {
    pub who: Who,
    pub channel: Channel,
    pub first: i32,
    pub then: i32,
    pub frame: u64,
}

/// Who holds each channel of each actor, and who lost one.
#[derive(Clone, Debug, Default)]
pub struct Channels {
    held: HashMap<(Who, Channel), Holder>,
    /// The courses that lost a channel to another, and not ordered it since.
    lost: HashSet<(Runner, Who, Channel)>,
}

impl Channels {
    /// A course orders a channel (in a film's line, at a frame): it holds
    /// it now. Two courses in one frame, both of the film's lines: told.
    pub fn take(&mut self, who: Who, channel: Channel, by: Runner, line: i32, frame: u64) -> Option<Overtaken> {
        self.lost.remove(&(by, who, channel));
        let before = self.held.insert((who, channel), Holder { by, line, frame });
        let before = before.filter(|before| before.by != by)?;
        self.lost.insert((before.by, who, channel));
        (before.frame == frame && before.line > 0 && line > 0 && before.line != line).then_some(Overtaken {
            who,
            channel,
            first: before.line,
            then: line,
            frame,
        })
    }

    /// Whether a course lost that channel to another since it last ordered it.
    pub fn lost(&self, by: Runner, who: Who, channel: Channel) -> bool {
        self.lost.contains(&(by, who, channel))
    }

    /// The channels a course holds now.
    pub fn held_by(&self, by: Runner) -> Vec<(Who, Channel)> {
        let mut held: Vec<(Who, Channel)> = self.held.iter().filter(|(_, holder)| holder.by == by).map(|(key, _)| *key).collect();
        held.sort_by_key(|(who, channel)| (who.number(), *channel));
        held
    }

    /// A course over by itself: its last orders still hold (another in
    /// the same frame overtakes them, told), it has lost nothing.
    pub fn over(&mut self, by: Runner) {
        self.lost.retain(|(course, ..)| *course != by);
    }

    /// A course stopped: it holds nothing, has lost nothing.
    pub fn release(&mut self, by: Runner) {
        self.held.retain(|_, holder| holder.by != by);
        self.lost.retain(|(course, ..)| *course != by);
    }
}

/// Who a beat acts on, and on which channel.
pub(crate) fn of(beat: &Beat) -> Vec<(Who, Channel)> {
    use Channel::*;
    let one = |who: &Who, channel: Channel| vec![(*who, channel)];
    match beat {
        Beat::Motion(
            MotionBeat::Go { who, .. }
            | MotionBeat::Walk { who, .. }
            | MotionBeat::WalkTo { who, .. }
            | MotionBeat::Path { who, .. }
            | MotionBeat::Step { who, .. }
            | MotionBeat::Orbit { who, .. }
            | MotionBeat::OrbitAround { who, .. }
            | MotionBeat::Resume(who)
            | MotionBeat::Follow { who, .. }
            | MotionBeat::Approach { who, .. }
            | MotionBeat::Flee { who, .. }
            | MotionBeat::Chase { who, .. }
            | MotionBeat::Wander { who, .. },
        )
        | Beat::Place(PlaceBeat::Goes { who, .. } | PlaceBeat::Arrives { who, .. } | PlaceBeat::Leaves { who, .. } | PlaceBeat::Roams { who, .. })
        | Beat::Body(BodyBeat::Jump { who, .. }) => one(who, Movement),
        Beat::Place(PlaceBeat::Flock { who, .. } | PlaceBeat::Advance { who, .. }) => who.iter().map(|who| (*who, Movement)).collect(),
        Beat::Body(
            BodyBeat::Turn { who, .. }
            | BodyBeat::Face { who, .. }
            | BodyBeat::LookAt { who, .. }
            | BodyBeat::TurnAround(who)
            | BodyBeat::TurnBy { who, .. }
            | BodyBeat::TurnSlow { who, .. },
        ) => one(who, Gaze),
        Beat::Body(
            BodyBeat::Pose { who, .. }
            | BodyBeat::Anim { who, .. }
            | BodyBeat::Hop { who, .. }
            | BodyBeat::Spin { who, .. }
            | BodyBeat::Tremble { who, .. }
            | BodyBeat::Bounce { who, .. }
            | BodyBeat::Fidget { who, .. }
            | BodyBeat::Float { who, .. },
        ) => one(who, Body),
        Beat::Speech(SpeechBeat::Bubble { who, .. }) | Beat::Course(Course::Say { entity: Some(who), .. }) => one(who, Speech),
        _ => Vec::new(),
    }
}
