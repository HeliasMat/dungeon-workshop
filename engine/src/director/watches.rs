//! The events watched (`script::events`): armed by a line, tested each
//! frame in the order of their numbers, what happened kept in numbers.

use super::*;
use crate::script::events::{Leaf, Watch};

/// A number of an event's (`_ev3_count`).
pub(crate) fn event_var(id: u32, what: &str) -> String {
    match what {
        "" => format!("_ev{id}"),
        what => format!("_ev{id}_{what}"),
    }
}

impl Director {
    /// The film's line the one playing plays now.
    fn line_now(&self) -> i32 {
        match self.schedule.tasks.playing.and_then(|id| self.schedule.tasks.get(id)) {
            Some(task) => task.line,
            None => self.schedule.main_line,
        }
    }

    /// Whether someone hides (`hide`: `_hiding_<his number>` is 1).
    pub(crate) fn hiding(&self, who: Who) -> bool {
        self.vars.get(&format!("_hiding_{}", who.number())).is_some_and(|hiding| *hiding != 0.0)
    }

    /// Whether someone's line shows now (the box he speaks in).
    fn speaking(&self, who: Who) -> bool {
        self.reading && self.manner.last_speaker == Some(who)
    }

    /// An event watched from now on: each of its conditions read as it is
    /// now, so that one already true waits to be false first; waited for by
    /// a line (`now`), a state that holds already (near, sees, hits, ko)
    /// happens at the first test, what only happens (lands, said) does not.
    pub(super) fn arm(&mut self, id: u32, once: bool, now: bool, leaves: &[Vec<String>], stage: &Stage) {
        let leaves: Vec<Leaf> = leaves.iter().filter_map(|leaf| Leaf::read(leaf)).collect();
        let who = |word: &str| self.who_of(word);
        let hidden = |one: Who| self.hiding(one);
        let speaking = |one: Who| self.speaking(one);
        let found: Vec<_> = leaves.iter().map(|leaf| leaf.test_with(stage, &who, &hidden, &speaking, 0.0)).collect();
        let members = leaves
            .iter()
            .map(|leaf| match leaf {
                Leaf::AnyGoesOff(kind) => Watch::of_kind(stage, self.who_of(kind)),
                _ => Vec::new(),
            })
            .collect();
        let watch = Watch {
            was: found.iter().zip(&leaves).map(|(found, leaf)| found.holds && !(now && leaf.is_state())).collect(),
            last: found.iter().map(|found| found.at.or_else(|| found.who.and_then(|one| stage.cast.get(&one).map(|actor| actor.position)))).collect(),
            leaves,
            armed: self.clocks.scene_clock,
            once,
            line: self.line_now(),
            count: 0,
            members,
        };
        for what in ["", "count"] {
            self.vars.insert(event_var(id, what), 0.0);
        }
        self.schedule.watches.insert(id, watch);
    }

    /// Whether a condition of an event holds now (`holds`).
    pub(super) fn holds_now(&self, leaf: &[String], stage: &Stage) -> bool {
        let who = |word: &str| self.who_of(word);
        let hidden = |one: Who| self.hiding(one);
        let speaking = |one: Who| self.speaking(one);
        Leaf::read(leaf).is_some_and(|leaf| leaf.test_with(stage, &who, &hidden, &speaking, 0.0).holds)
    }

    /// Every event tested, in the order of their numbers, on the stage as
    /// it is: one happens when one of its conditions becomes true.
    pub(super) fn test_watches(&mut self, stage: &Stage) {
        if self.schedule.watches.is_empty() {
            return;
        }
        let now = self.clocks.scene_clock;
        let mut happened = Vec::new();
        let ids: Vec<u32> = self.schedule.watches.keys().copied().collect();
        for id in ids {
            let Some(watch) = self.schedule.watches.get(&id) else { continue };
            let since = now - watch.armed;
            let who = |word: &str| self.who_of(word);
            let hidden = |one: Who| self.hiding(one);
            let speaking = |one: Who| self.speaking(one);
            let mut found: Vec<_> = watch.leaves.iter().map(|leaf| leaf.test_with(stage, &who, &hidden, &speaking, since)).collect();
            // (One of a kind gone since the last frame: each time one goes.)
            let mut present = Vec::new();
            for (at, leaf) in watch.leaves.iter().enumerate() {
                let Leaf::AnyGoesOff(kind) = leaf else {
                    present.push(Vec::new());
                    continue;
                };
                let now_there = Watch::of_kind(stage, self.who_of(kind));
                let gone = watch.members[at].iter().find(|(one, _)| !now_there.iter().any(|(there, _)| there == one));
                if let Some((one, at_last)) = gone {
                    found[at] = crate::script::events::Found { holds: true, who: Some(*one), other: None, at: Some(*at_last) };
                }
                present.push(now_there);
            }
            let Some(watch) = self.schedule.watches.get_mut(&id) else { continue };
            let mut first = None;
            for (at, found) in found.iter().enumerate() {
                // (A thing gone: where it was last seen.)
                let at_now = found.at.or_else(|| found.who.and_then(|one| stage.cast.get(&one).map(|actor| actor.position)));
                if found.holds && !watch.was[at] && first.is_none() {
                    first = Some(crate::script::events::Found { at: at_now.or(watch.last[at]), ..*found });
                }
                watch.was[at] = found.holds;
                if at_now.is_some() {
                    watch.last[at] = at_now;
                }
                if let Leaf::AnyGoesOff(_) = watch.leaves[at] {
                    // (Each one gone is once: ready for the next at once.)
                    watch.was[at] = false;
                    watch.members[at] = std::mem::take(&mut present[at]);
                }
            }
            if let Some(found) = first {
                watch.count += 1;
                happened.push((id, watch.count, found));
            }
        }
        // (Told all at once, after all were tested: none sees another's this frame.)
        for (id, count, found) in happened {
            *self.vars.entry(event_var(id, "")).or_insert(0.0) += 1.0;
            self.vars.insert(event_var(id, "count"), f64::from(count));
            let number = |one: Option<Who>| one.map_or(crate::script::query::NOBODY, |one| one.number() as f64);
            self.vars.insert(event_var(id, "who"), number(found.who));
            self.vars.insert(event_var(id, "other"), number(found.other));
            if let Some(at) = found.at {
                self.vars.insert(event_var(id, "at_x"), f64::from(at.x.round()));
                self.vars.insert(event_var(id, "at_y"), f64::from(at.y.round()));
            }
            self.vars.insert(event_var(id, "time"), f64::from(now));
        }
    }

    /// The scene over: its events watched no more, a `when` never set off told.
    pub(super) fn watches_end(&mut self) {
        let watches = std::mem::take(&mut self.schedule.watches);
        for watch in watches.into_values().filter(|watch| watch.once && watch.count == 0 && watch.line > 0) {
            if self.schedule.never.len() < 100 && !self.schedule.never.contains(&watch.line) {
                self.schedule.never.push(watch.line);
            }
        }
    }

    /// The film's lines of the `when`s whose event never happened in their
    /// scene (`R-NEVER`).
    pub fn never_happened(&self) -> &[i32] {
        &self.schedule.never
    }
}
