//! The tasks played beside the scene's course, a frame at a time (see
//! `script`): each in the order it was made, up to what it waits for;
//! started, stopped with all it started, over once its own are.

use super::*;
use crate::script::{Body, Channel, Spawn, TaskId, task_var};

/// How many beats a task plays at most in a frame: one going round in
/// circles without a wait goes on in the next.
const AT_ONCE: usize = 4096;

/// What playing a task's passage came to.
enum Stepped {
    /// It waits (or plays on in the next frame).
    Waits,
    /// It got to its end.
    Over,
    /// It was stopped meanwhile (by itself, or another).
    Gone,
}

impl Director {
    /// The tasks play their frame, in the order they were made; those
    /// started meanwhile, from the next frame.
    pub(super) fn run_tasks(&mut self, at: Mark, stage: &mut Stage, frames: f32, focus: Vec2, calls: &mut Vec<Call>) {
        for id in self.schedule.tasks.order() {
            let Some(task) = self.schedule.tasks.get_mut(id) else { continue };
            task.elapsed += frames;
            if let Some(name) = task.name.clone() {
                let elapsed = task.elapsed as f64;
                self.vars.insert(task_var(&name, "elapsed"), elapsed);
            }
            let Some(task) = self.schedule.tasks.get_mut(id) else { continue };
            match task.body.clone() {
                Body::Later(beat) => {
                    task.pause -= frames;
                    if task.pause <= 0.0 {
                        self.played_by(Some(id), |director| director.happen(beat, stage, focus, calls));
                        self.finish(id);
                    }
                }
                Body::Again { between, more, beat } => {
                    task.pause -= frames;
                    if task.pause <= 0.0 {
                        let drawn = self.played_by(Some(id), |director| director.chance(more as u32 + 1)) as f32;
                        if let Some(task) = self.schedule.tasks.get_mut(id) {
                            task.pause += between + drawn;
                        }
                        self.played_by(Some(id), |director| director.happen(beat, stage, focus, calls));
                    }
                }
                // (A passage of another scene: over with it.)
                Body::Passage { at: there } if (there.event, there.scene) != (at.event, at.scene) => self.stop_task(id, stage, calls),
                Body::Passage { .. } if task.joining => {
                    if self.schedule.tasks.children(Some(id)).next().is_none() {
                        self.finish(id);
                    }
                }
                Body::Passage { .. } => {
                    if let Stepped::Over = self.step_passage(id, stage, frames, focus, calls, false) {
                        self.passage_over(id, stage, calls);
                    }
                }
            }
        }
    }

    /// Plays something as a course plays it (its chance, its channels,
    /// its lines), then back to the one playing before.
    fn played_by<T>(&mut self, by: Runner, play: impl FnOnce(&mut Director) -> T) -> T {
        let before = std::mem::replace(&mut self.schedule.tasks.playing, by);
        let made = play(self);
        self.schedule.tasks.playing = before;
        made
    }

    /// Plays a task's passage up to what it waits for (`at_once`: all of it,
    /// its waits let go, as its `on stop` plays). What it came to.
    fn step_passage(&mut self, id: TaskId, stage: &mut Stage, frames: f32, focus: Vec2, calls: &mut Vec<Call>, at_once: bool) -> Stepped {
        if let Some(task) = self.schedule.tasks.get_mut(id)
            && task.pause > 0.0
        {
            task.pause -= frames;
            if task.pause > 0.0 {
                return Stepped::Waits;
            }
        }
        self.played_by(Some(id), |director| director.passage_beats(id, stage, focus, calls, at_once))
    }

    fn passage_beats(&mut self, id: TaskId, stage: &mut Stage, focus: Vec2, calls: &mut Vec<Call>, at_once: bool) -> Stepped {
        for _ in 0..AT_ONCE {
            let Some(Body::Passage { at: mut here }) = self.schedule.tasks.get(id).map(|task| task.body.clone()) else {
                return Stepped::Gone;
            };
            let Some(beat) = self.beat(here).cloned() else {
                return Stepped::Over;
            };
            let beat = self.drawn(beat);
            here.beat += 1;
            let hurrying = self.hurrying() || at_once;
            let waits = match self.way_on(&beat, &mut here, stage) {
                // (Where the ways took it: an if, a loop, a goto.)
                Some(waits) => {
                    self.moved_to(id, here);
                    waits && !at_once
                }
                None => {
                    self.moved_to(id, here);
                    match beat {
                        // (A line said meanwhile: once no other is on screen, it goes
                        // by itself after its time; played at once, not said.)
                        Beat::Course(Course::Say { .. }) if hurrying => false,
                        Beat::Course(Course::Say { .. }) if self.reading || self.hold.is_some() => true,
                        Beat::Course(Course::Say { entity, face, text, name, .. }) => {
                            if let Some(who) = entity {
                                self.claim_one(who, Channel::Speech);
                            }
                            self.say(entity, face, &text, name, stage, focus, calls);
                            (self.said_meanwhile, self.schedule.said_by) = (true, Some(id));
                            self.timed = Some(line_frames("", &text, false) as f32);
                            false
                        }
                        Beat::Speech(SpeechBeat::Said) => self.reading && !hurrying,
                        Beat::Flow(FlowBeat::Return) | Beat::Course(_) => return Stepped::Over,
                        Beat::Flow(FlowBeat::Wait(_)) if hurrying => false,
                        Beat::Flow(FlowBeat::Wait(frames)) => match self.schedule.tasks.get_mut(id) {
                            Some(task) => {
                                task.pause += frames.0;
                                if task.pause > 0.0 {
                                    return Stepped::Waits;
                                }
                                false
                            }
                            None => return Stepped::Gone,
                        },
                        // (What only the scene's own course does.)
                        Beat::Flow(FlowBeat::Label(_)) | Beat::Flow(FlowBeat::GotoScene(_)) => false,
                        beat => {
                            self.happen(beat, stage, focus, calls);
                            false
                        }
                    }
                }
            };
            if waits {
                here.beat -= 1;
                self.moved_to(id, here);
                return Stepped::Waits;
            }
            if self.schedule.tasks.get(id).is_none() {
                return Stepped::Gone;
            }
        }
        Stepped::Waits
    }

    /// Where a task's passage is now.
    fn moved_to(&mut self, id: TaskId, here: Mark) {
        if let Some(Body::Passage { at }) = self.schedule.tasks.get_mut(id).map(|task| &mut task.body) {
            *at = here;
        }
    }

    /// A task's passage at its end: those it started that never end
    /// stopped; it is over once the others are.
    fn passage_over(&mut self, id: TaskId, stage: &mut Stage, calls: &mut Vec<Call>) {
        let endless: Vec<TaskId> = self.schedule.tasks.children(Some(id)).filter(|task| task.endless).map(|task| task.id).collect();
        for child in endless {
            self.stop_task(child, stage, calls);
        }
        let waits = self.schedule.tasks.children(Some(id)).next().is_some();
        match waits {
            true => {
                if let Some(task) = self.schedule.tasks.get_mut(id) {
                    task.joining = true;
                }
            }
            false => self.finish(id),
        }
    }

    /// A task over by itself: what reads it told so.
    fn finish(&mut self, id: TaskId) {
        let Some(task) = self.schedule.tasks.remove(id) else { return };
        self.task_over(&task, crate::script::TaskState::Done);
        if let Some(label) = &task.label {
            self.vars.insert(format!("{label}_done"), 1.0);
        }
        if let Some(name) = &task.name {
            for (what, value) in [("running", 0.0), ("done", 1.0), ("stopped", 0.0)] {
                self.vars.insert(task_var(name, what), value);
            }
        }
        self.schedule.tasks.channels.over(Some(id));
        self.thread_ends(id);
    }

    /// A task started (`FlowBeat::Task`, `After`, `Every`), held by the one playing.
    pub(super) fn start_task(&mut self, label: Option<String>, name: Option<String>, body: Body, pause: f32, endless: bool, from: Mark) -> TaskId {
        let parent = self.schedule.tasks.playing;
        let id = self.schedule.tasks.spawn(Spawn { parent, label: label.clone(), name: name.clone(), body, pause, endless, from });
        if let Some(label) = &label {
            self.vars.insert(format!("{label}_done"), 0.0);
            self.thread_named(id, label);
        }
        if let Some(name) = &name {
            for (what, value) in [("running", 1.0), ("done", 0.0), ("stopped", 0.0), ("elapsed", 0.0)] {
                self.vars.insert(task_var(name, what), value);
            }
        }
        id
    }

    /// The passage after a label started as a task.
    pub(super) fn start_passage(&mut self, label: String, name: Option<String>, endless: bool) {
        let Some(at) = self.at else { return };
        let Some(past) = self.past_label(at, &label) else { return };
        let from = Mark { beat: past, ..at };
        self.start_task(Some(label), name, Body::Passage { at: from }, 0.0, endless, from);
    }

    /// The tasks a `cancel` names stopped (see `Tasks::named`).
    pub(super) fn cancel(&mut self, which: &str, stage: &mut Stage, calls: &mut Vec<Call>) {
        for id in self.schedule.tasks.named(which) {
            self.stop_task(id, stage, calls);
        }
    }

    /// A task stopped, all it started first (see `Tasks::stopping`).
    pub(super) fn stop_task(&mut self, id: TaskId, stage: &mut Stage, calls: &mut Vec<Call>) {
        for one in self.schedule.tasks.stopping(id) {
            self.cut(one, stage, calls);
        }
    }

    /// A task cut short: what it held ends cleanly (a walk where it is, a
    /// line said closed, a bubble gone; what is atomic finishes, see
    /// `Stage::cut_moves`), then its `on stop` plays, at once.
    fn cut(&mut self, id: TaskId, stage: &mut Stage, calls: &mut Vec<Call>) {
        for (who, channel) in self.schedule.tasks.channels.held_by(Some(id)) {
            match channel {
                Channel::Movement => _ = stage.cut_moves(who),
                Channel::Speech => stage.words.bubbles.retain(|bubble| bubble.who != who),
                Channel::Gaze | Channel::Body => {}
            }
        }
        if self.reading && self.schedule.said_by == Some(id) {
            (self.reading, self.timed, self.schedule.said_by) = (false, None, None);
            calls.push(Call::LineGone);
        }
        self.schedule.tasks.channels.release(Some(id));
        let on_stop = self.schedule.tasks.get_mut(id).and_then(|task| {
            let on_stop = task.on_stop.take()?;
            (task.body, task.pause) = (Body::Passage { at: on_stop }, 0.0);
            Some(())
        });
        if on_stop.is_some() {
            self.step_passage(id, stage, 0.0, Vec2::ZERO, calls, true);
            // (Nothing it started outlives it.)
            let started: Vec<TaskId> = self.schedule.tasks.children(Some(id)).map(|task| task.id).collect();
            for child in started {
                self.stop_task(child, stage, calls);
            }
        }
        let Some(task) = self.schedule.tasks.remove(id) else { return };
        self.task_over(&task, crate::script::TaskState::Stopped);
        if let Some(label) = &task.label {
            self.vars.insert(format!("{label}_done"), 1.0);
        }
        if let Some(name) = &task.name {
            for (what, value) in [("running", 0.0), ("done", 0.0), ("stopped", 1.0)] {
                self.vars.insert(task_var(name, what), value);
            }
        }
        self.schedule.tasks.channels.release(Some(id));
        self.thread_ends(id);
    }

    /// The task playing tidies up with the passage after that label, if stopped.
    pub(super) fn on_stop(&mut self, label: &str) {
        let (Some(id), Some(at)) = (self.schedule.tasks.playing, self.at) else { return };
        let Some(past) = self.past_label(at, label) else { return };
        if let Some(task) = self.schedule.tasks.get_mut(id) {
            task.on_stop = Some(Mark { beat: past, ..at });
        }
    }

    /// The tasks a new scene leaves: none of the passages, nor what never
    /// ends; what was to happen later still does (the game's own blows).
    pub(super) fn scene_changes(&mut self, stage: &mut Stage, calls: &mut Vec<Call>) {
        self.note_cut_tasks(stage);
        let ending: Vec<TaskId> =
            self.schedule.tasks.iter().filter(|task| task.parent.is_none() && !matches!(task.body, Body::Later(_))).map(|task| task.id).collect();
        for id in ending {
            self.stop_task(id, stage, calls);
        }
    }

    /// The tasks the scene's end cuts while they move someone on the screen
    /// (those that never end of themselves too: a wander, a whenever), told
    /// once each by their line (`R-CUT-TASK`).
    pub(super) fn note_cut_tasks(&mut self, stage: &Stage) {
        let moving =
            |who: &Who| stage.cast.get(who).is_some_and(|actor| (actor.way.left > 0.0 || !actor.way.route.is_empty()) && stage.in_view(actor.position));
        let cut: Vec<i32> = self
            .schedule
            .tasks
            .iter()
            .filter(|task| task.line > 0)
            .filter(|task| self.schedule.tasks.channels.held_by(Some(task.id)).iter().any(|(who, channel)| *channel == Channel::Movement && moving(who)))
            .map(|task| task.line)
            .collect();
        for line in cut {
            if self.schedule.cut.len() < 100 && !self.schedule.cut.contains(&line) {
                self.schedule.cut.push(line);
            }
        }
    }

    /// The film's lines of the tasks cut at their scene's end while they
    /// moved someone on the screen (`R-CUT-TASK`).
    pub fn cut_tasks(&self) -> &[i32] {
        &self.schedule.cut
    }

    /// The channels a beat orders, taken by the one playing it.
    pub(super) fn claim(&mut self, beat: &Beat) {
        for (who, channel) in crate::script::claims(beat) {
            self.claim_one(who, channel);
        }
    }

    pub(super) fn claim_one(&mut self, who: Who, channel: Channel) {
        let by = self.schedule.tasks.playing;
        // (Only the film's lines are told: what plays later or again is a
        // beat of the game's, a line of none.)
        let line = match by.and_then(|id| self.schedule.tasks.get(id)) {
            Some(task) if matches!(task.body, Body::Passage { .. }) => task.line,
            Some(_) => 0,
            None => self.schedule.main_line,
        };
        let frame = self.clocks.clock.round() as u64;
        if let Some(seen) = self.schedule.tasks.channels.take(who, channel, by, line, frame)
            && self.schedule.overtaken.len() < 100
        {
            self.schedule.overtaken.push(seen);
        }
    }

    /// Whether the one playing lost someone's moves to another course: it
    /// waits for them no more.
    pub(super) fn lost_moves(&self, who: Who) -> bool {
        self.schedule.tasks.channels.lost(self.schedule.tasks.playing, who, Channel::Movement)
    }
}
