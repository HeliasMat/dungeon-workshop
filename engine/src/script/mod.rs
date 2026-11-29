//! The task machine: everything a scene plays beside its own course is a
//! task ([`Task`]), held by the one that started it (its parent: none, the
//! scene's course itself). A task is a passage of the scene played from a
//! label (`task <label>`), a beat played later (`after`), or a beat played
//! again and again (`every`). The director steps them every frame, in the
//! order they were made ([`Tasks::order`]), each up to what it waits for.
//!
//! What a task is held to:
//!
//! - **No task outlives its block.** A passage at its end waits for the
//!   tasks it started that end by themselves, and stops those that never
//!   end (an `every`, a wander); a scene that changes stops them all.
//! - **Stopped, a task stops its children first**, the most recent first
//!   ([`Tasks::stopping`]), then each one's lines end cleanly (see
//!   `Director::cut`): a walk stops where it is, a line said closes, what
//!   is short and atomic (a jump in the air, a fade) finishes; then its
//!   `on stop` passage plays, at once.
//! - **Each task has its own chance** ([`Task::rng`]), drawn from the
//!   scene's seed and the place it was started from: a task added does
//!   not change what the others draw.
//! - **An actor has four channels** ([`channels`]): an order on one
//!   overtakes the one before on that channel only.
//!
//! It is deterministic: the same scene, the same frames, the same play.

use crate::beat::Beat;
use crate::who::Who;

pub(crate) mod channels;
pub mod events;
pub mod query;
#[cfg(test)]
mod tests;

pub(crate) use channels::{Channel, Channels, Overtaken};

/// Where the story is: an event, a scene of it, a beat of the scene.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Mark {
    pub event: usize,
    pub scene: usize,
    pub beat: usize,
}

/// A task's number, in the order tasks are made (never given twice in a
/// story).
pub type TaskId = u32;

/// Who plays a beat: the scene's own course (`None`), or a task.
pub type Runner = Option<TaskId>;

/// What a task plays.
#[derive(Clone, Debug, PartialEq)]
pub enum Body {
    /// The passage after a label, up to its `return`: where it is now.
    Passage { at: Mark },
    /// One beat, once its wait is over (`after`).
    Later(Beat),
    /// One beat, again and again (`every`): the frames between two, and as
    /// many more drawn by chance at most.
    Again { between: f32, more: f32, beat: Beat },
}

/// A task (see the module).
#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub id: TaskId,
    /// The task that started it (none: the scene's course).
    pub parent: Runner,
    /// The label it was started from (`thread3`): `{label}_done` is 1 once
    /// it is over; `cancel <label>` stops it.
    pub label: Option<String>,
    /// The film's name for it (`& as chase`): `_task_<name>_running`,
    /// `_done`, `_stopped`, `_elapsed` read it; `cancel <name>` stops it.
    pub name: Option<String>,
    pub body: Body,
    /// The frames it still waits before its next beat.
    pub pause: f32,
    /// It never ends by itself (`every`, `beside` of an `every`): stopped,
    /// not waited for, at its block's end.
    pub endless: bool,
    /// Its passage played at once when it is stopped (`onstop <label>`).
    pub on_stop: Option<Mark>,
    /// Its own chance (see `Tasks::draw`).
    pub rng: u32,
    /// The film's line it plays now (0: none).
    pub line: i32,
    /// The frames it has gone on.
    pub elapsed: f32,
    /// Its passage is over: it waits for the tasks it started to be.
    pub joining: bool,
}

/// What a task is made with (see [`Tasks::spawn`]).
#[derive(Clone, Debug)]
pub struct Spawn {
    pub parent: Runner,
    pub label: Option<String>,
    pub name: Option<String>,
    pub body: Body,
    pub pause: f32,
    pub endless: bool,
    /// Where it was started from: its chance is drawn from its name (or
    /// its label), else from that place.
    pub from: Mark,
}

/// The tasks of the scene at hand, in the order they were made.
#[derive(Clone, Debug, Default)]
pub struct Tasks {
    list: Vec<Task>,
    next: TaskId,
    /// The task playing now (none: the scene's course).
    pub playing: Runner,
    /// The scene's seed, each task's chance drawn from it.
    pub seed: u32,
    /// How many tasks were started from each place, this scene: the second
    /// started from one line draws otherwise than the first.
    started: std::collections::HashMap<String, u32>,
    pub channels: Channels,
}

impl Tasks {
    /// A task made, held by its parent: its number.
    pub fn spawn(&mut self, spawn: Spawn) -> TaskId {
        let id = self.next;
        self.next += 1;
        // (By its name, the same however many lines are put before it.)
        let Mark { event, scene, beat } = spawn.from;
        let key = spawn.name.clone().or_else(|| spawn.label.clone()).unwrap_or_else(|| format!("{event}:{scene}:{beat}"));
        let hashed = key.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
        let nth = self.started.entry(key).or_insert(0);
        *nth += 1;
        let rng = mix(self.seed ^ mix(hashed) ^ mix(*nth));
        let Spawn { parent, label, name, body, pause, endless, .. } = spawn;
        self.list.push(Task { id, parent, label, name, body, pause, endless, on_stop: None, rng, line: 0, elapsed: 0.0, joining: false });
        id
    }

    /// The tasks' numbers, in the order they were made: the order they play.
    pub fn order(&self) -> Vec<TaskId> {
        self.list.iter().map(|task| task.id).collect()
    }

    pub fn get(&self, id: TaskId) -> Option<&Task> {
        self.list.iter().find(|task| task.id == id)
    }

    pub fn get_mut(&mut self, id: TaskId) -> Option<&mut Task> {
        self.list.iter_mut().find(|task| task.id == id)
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Task> {
        self.list.iter()
    }

    /// The tasks a task (or the scene's course) started, still going.
    pub fn children(&self, of: Runner) -> impl Iterator<Item = &Task> {
        self.list.iter().filter(move |task| task.parent == of)
    }

    /// A task taken off, its children left (see `stopping` for the order
    /// they go in).
    pub fn remove(&mut self, id: TaskId) -> Option<Task> {
        let at = self.list.iter().position(|task| task.id == id)?;
        Some(self.list.remove(at))
    }

    /// A task and all it started, in the order they are stopped: the
    /// children before their parent, the most recent first.
    pub fn stopping(&self, id: TaskId) -> Vec<TaskId> {
        let mut order = Vec::new();
        self.gather(id, &mut order);
        order
    }

    fn gather(&self, id: TaskId, order: &mut Vec<TaskId>) {
        let children: Vec<TaskId> = self.children(Some(id)).map(|task| task.id).collect();
        for child in children.into_iter().rev() {
            self.gather(child, order);
        }
        order.push(id);
    }

    /// Those a `cancel` names: by their label or their film's name; `all`,
    /// every task; `endless`, those that never end by themselves. The
    /// outermost only (stopping them stops the rest).
    pub fn named(&self, which: &str) -> Vec<TaskId> {
        let picked: Vec<&Task> = match which {
            "all" => self.list.iter().collect(),
            "endless" => self.list.iter().filter(|task| task.endless).collect(),
            "again" => self.list.iter().filter(|task| matches!(task.body, Body::Again { .. })).collect(),
            name => self.list.iter().filter(|task| task.label.as_deref() == Some(name) || task.name.as_deref() == Some(name)).collect(),
        };
        let ids: Vec<TaskId> = picked.iter().map(|task| task.id).collect();
        ids.iter().copied().filter(|id| !self.within_any(*id, &ids)).collect()
    }

    /// Whether a task was started, near or far, by one of those.
    fn within_any(&self, id: TaskId, those: &[TaskId]) -> bool {
        let mut at = self.get(id).and_then(|task| task.parent);
        while let Some(parent) = at {
            if those.contains(&parent) {
                return true;
            }
            at = self.get(parent).and_then(|task| task.parent);
        }
        false
    }

    /// A number drawn below `below` from the chance of the one playing
    /// (none: the scene's course, `own`).
    pub fn draw(&mut self, course: Runner, own: &mut u32, below: u32) -> u32 {
        let state = match course.and_then(|id| self.get_mut(id)) {
            Some(task) => &mut task.rng,
            None => own,
        };
        *state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (*state >> 16) % below.max(1)
    }

    /// Every task gone, at once (a stage cleared: nothing to tidy up).
    pub fn clear(&mut self) {
        self.list.clear();
        self.started.clear();
        self.playing = None;
        self.channels = Channels::default();
    }

    /// The places kept of the events from `from` on, one event further (an
    /// event put before them).
    pub fn moved_on(&mut self, from: usize) {
        let on = |mark: &mut Mark| {
            if mark.event >= from {
                mark.event += 1;
            }
        };
        for task in &mut self.list {
            if let Body::Passage { at } = &mut task.body {
                on(at);
            }
            if let Some(at) = &mut task.on_stop {
                on(at);
            }
        }
    }
}

/// A number's bits spread (a step of a hash), for each task's chance.
fn mix(mut bits: u32) -> u32 {
    bits ^= bits >> 16;
    bits = bits.wrapping_mul(0x7feb_352d);
    bits ^= bits >> 15;
    bits = bits.wrapping_mul(0x846c_a68b);
    bits ^ (bits >> 16)
}

/// Where a task is, as the tree of the tasks shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskState {
    Running,
    /// It never ends by itself (an `every`, a `whenever`): stopped at its block's end.
    Endless,
    /// Its passage is over: it waits for those it started.
    Ending,
    Done,
    Stopped,
}

impl TaskState {
    pub fn word(self) -> &'static str {
        match self {
            TaskState::Running => "running",
            TaskState::Endless => "endless",
            TaskState::Ending => "ending",
            TaskState::Done => "done",
            TaskState::Stopped => "stopped",
        }
    }
}

/// A task as `state` and `timing` show it (see `Director::task_tree`): its
/// name (or label), its parent's (none: the scene's course), its state,
/// the film's line it plays (or played last), the frames it has gone on.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskShown {
    pub name: String,
    pub parent: Option<String>,
    pub state: TaskState,
    pub line: i32,
    pub elapsed: f32,
    /// Named by the film (`& as name`), not a thread of its own.
    pub named: bool,
}

/// The numbers a named task keeps up to date, for the film to read
/// (`chase.done`): `_task_<name>_<what>`.
pub fn task_var(name: &str, what: &str) -> String {
    format!("_task_{name}_{what}")
}

/// Who a beat names that it acts on, and on which channel each.
pub(crate) fn claims(beat: &Beat) -> Vec<(Who, Channel)> {
    channels::of(beat)
}
