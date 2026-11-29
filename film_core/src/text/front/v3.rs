//! What the language's v3 adds, as far as it plays today: `do` … `end`
//! (`end &` beside the film), `track who`, `race`, `stop name` of any task
//! named, `line until event`, `line within 3s`, `on stop`, a task's
//! `.done`, `.stopped`, `.running`, `.elapsed`, `wait until test` (the
//! task machine, `engine::script`); the values read on someone, the
//! camera, the place (the registry's, `engine::props::READABLE`), a path or
//! a calculation with no braces in a line. What needs the events or the
//! live values of the steps after is read and checked, then told not
//! played yet (`E-NOT-YET`), never left to do nothing.

use engine::props::{Owner, Ready, readable};
use language::ast::{Happening, Name};
use language::expr::{bare_path, path_parts};

use super::*;

/// The fields a film read before the registry, kept as they were lowered
/// (`position`, `bodypoint`).
const FLAT: [&str; 9] = ["x", "y", "top", "head_x", "head_y", "hands_x", "hands_y", "middle_x", "middle_y"];

/// What a line or a block needs to play, and the step of the v3 that brings it.
pub(super) fn not_yet(span: Span, what: &str, step: u8) -> Diagnostic {
    let brings = match step {
        3 => "the task machine",
        4 => "the live values",
        5 => "the events",
        _ => "the recipes run",
    };
    Diagnostic::error(crate::codes::NOT_YET, span, format!("{what}: read and checked, not played yet (it comes with {brings}, step {step} of the language v3)"))
}

/// The owner a path's name reads on: the camera, the place, else someone
/// or something of the scene.
pub(super) fn owner_of(name: &str) -> Owner {
    match name {
        "camera" => Owner::Camera,
        "place" => Owner::Place,
        "music" => Owner::Music,
        _ => Owner::Pokemon,
    }
}

/// A property of an owner, a thing's if someone's has none of that name.
pub(super) fn property_of(owner: Owner, name: &str) -> Option<&'static engine::props::Readable> {
    readable(owner, name).or_else(|| (owner == Owner::Pokemon).then(|| readable(Owner::Thing, name)).flatten())
}

impl Lower<'_> {
    pub(super) fn not_played(&mut self, span: Span, what: &str, step: u8) {
        let number = self.number(span);
        self.wrong.push((number, not_yet(span, what, step)));
    }

    /// A block of the v3: what plays today, and what does not yet, told.
    pub(super) fn v3_block(&mut self, stmt: &Stmt, block: &Block, number: usize, end: usize) {
        match &block.opening {
            // (A branch: its lines, as one; `end &`, beside the film.)
            Opening::Do => match &stmt.beside {
                Some(beside) => {
                    let named = beside.named.as_ref().or(block.named.as_ref());
                    let opening = named.map_or("beside".to_string(), |name| format!("beside {}", name.text));
                    self.wrapped(opening, block, number, end, true);
                }
                None => {
                    let body = self.apart(&block.body);
                    self.out.extend(body);
                }
            },
            // (Beside the film, its lines who first.)
            Opening::Track(who) => {
                let who = self.put.get(&who.text).cloned().unwrap_or_else(|| who.text.clone());
                let kept = self.track.replace(who);
                self.wrapped("beside".to_string(), block, number, end, true);
                self.track = kept;
            }
            Opening::Race => {
                let branches: Vec<Branch> = block.body.iter().filter(|stmt| !matches!(stmt.kind, Kind::Blank | Kind::Comment(_))).map(Branch::Line).collect();
                if branches.is_empty() {
                    self.error(block.opening_span, "a “race” holds its lines, one a branch");
                    return;
                }
                if !branches.iter().all(|branch| self.ready(branch)) {
                    return;
                }
                // (`end &`: the whole race beside the film.)
                match &stmt.beside {
                    Some(beside) => {
                        let name = beside.named.as_ref().map_or("beside".to_string(), |name| format!("beside {}", name.text));
                        self.open(number, name);
                        self.race(branches, number);
                        self.close();
                    }
                    None => self.race(branches, number),
                }
            }
            // (Played at once if the task it is in is stopped.)
            Opening::OnStop => self.wrapped("_onstop".to_string(), block, number, end, true),
            Opening::Whenever(event) => self.whenever(block, event, number, end),
            Opening::When(event) => self.when_event(block, event, number),
            _ => {}
        }
    }

    /// `stop name`, `line until event`, `line within 3s`.
    pub(super) fn v3_stmt(&mut self, stmt: &Stmt, number: usize) {
        match &stmt.kind {
            // (Any task named by `as name`: a block, a line beside, an `every`, a branch.)
            Kind::Stop(name) => self.flow(number, crate::emit::cancel(crate::words::plain(&name.text))),
            // (`wait until test`: until it holds.)
            Kind::Until { line, event: Event::Becomes(test), .. } if matches!(&line.kind, Kind::Call(call) if call.word.text == "wait" && call.args.is_empty()) =>
            {
                self.wait_until(test, number);
            }
            // (`wait until e`: until the event happens.)
            Kind::Until { line, event, .. } if matches!(&line.kind, Kind::Call(call) if call.word.text == "wait" && call.args.is_empty()) => {
                self.until(event, number);
            }
            // (A race of the line and what waits for the event.)
            Kind::Until { line, event, .. } => {
                let branches = vec![Branch::Line(line), Branch::Until(event)];
                if branches.iter().all(|branch| self.ready(branch)) {
                    self.race(branches, number);
                }
            }
            // (A race of the line and so long.)
            Kind::Within { line, limit } => {
                let Some(frames) = self.frames(limit, number) else { return };
                let branches = vec![Branch::Line(line), Branch::Wait(frames)];
                if branches.iter().all(|branch| self.ready(branch)) {
                    self.race(branches, number);
                }
            }
            _ => {}
        }
    }

    /// Branches played at once, each a task named (its own `as name`, else
    /// one made), the first over wins and the others are stopped (`_race`).
    fn race(&mut self, branches: Vec<Branch>, number: usize) {
        let mut names = Vec::new();
        for branch in branches {
            let (given, stmt) = match &branch {
                Branch::Line(stmt) => branch_named(stmt),
                _ => (None, None),
            };
            let name = given.unwrap_or_else(|| format!("race{}", self.temp()));
            self.open(number, format!("beside {name}"));
            match (branch, stmt) {
                (_, Some(stmt)) => self.stmt(&stmt),
                (Branch::Line(stmt), None) => self.stmt(stmt),
                (Branch::Wait(frames), None) => self.wait_of(number, &frames),
                (Branch::Until(event), None) => self.until(event, number),
            }
            self.close();
            names.push(name);
        }
        self.word(number, "_race", names);
    }

    /// What waits for an event, as far as one is played today: a test, an
    /// arrival, a setting off, so long (`after 2s`), one of two.
    fn until(&mut self, event: &Event, number: usize) {
        match event {
            Event::Becomes(test) => self.wait_until(test, number),
            Event::Arrives(who) => {
                let who = self.put.get(&who.text).cloned().unwrap_or_else(|| who.text.clone());
                self.line_word(number, format!("wait {who}"));
            }
            Event::Leaves(who) => {
                let who = self.put.get(&who.text).cloned().unwrap_or_else(|| who.text.clone());
                self.engine(number, format!("waitmoves {who}"));
            }
            Event::Happens(Happening { verb, measure: Some(measure), .. }) if verb.text == "after" => {
                if let Some(frames) = self.frames(measure, number) {
                    self.wait_of(number, &frames);
                }
            }
            // (Two the engine watches: one watch, either of them.)
            Event::Either(..) if Self::watched_event(event) => self.wait_event(event, number),
            Event::Either(first, second) => self.race(vec![Branch::Until(first), Branch::Until(second)], number),
            Event::Happens(_) | Event::Knocked(_) => self.wait_event(event, number),
        }
    }

    /// Whether a branch plays today: an event of step 5 is told not yet.
    fn ready(&mut self, branch: &Branch) -> bool {
        let Branch::Until(event) = branch else { return true };
        match event {
            Event::Becomes(_) | Event::Arrives(_) | Event::Leaves(_) | Event::Knocked(_) => true,
            Event::Either(first, second) => self.ready(&Branch::Until(first)) && self.ready(&Branch::Until(second)),
            Event::Happens(Happening { verb, .. }) if PLAYED_EVENTS.contains(&verb.text.as_str()) => true,
            other => {
                self.not_played(event_span(other), "a line “until” this event", 5);
                false
            }
        }
    }

    /// A task's number the film reads (`chase.done`): the engine's own.
    pub(super) fn task_read(&mut self, value: &Expr) -> Option<Vec<String>> {
        let (name, _, fields) = path_parts(value)?;
        let [field] = fields.as_slice() else { return None };
        if !self.tasks.contains(name) || readable(Owner::Task, &field.text).is_none_or(|prop| prop.ready != Ready::Played) {
            return None;
        }
        Some(vec![engine::task_var(&crate::words::plain(name), &field.text)])
    }

    /// Waits until a test holds: the engine's own, or one made each frame.
    fn wait_until(&mut self, test: &Expr, number: usize) {
        match self.simple_test(test) {
            Some(test) => self.flow(number, FlowBeat::WaitUntil(test)),
            None => {
                self.flow(number, FlowBeat::While(compared("1", Compare::Equal, "1")));
                let Some(test) = self.test(test, number) else { return };
                self.flow(number, FlowBeat::If(test));
                self.flow(number, FlowBeat::Break);
                self.flow(number, FlowBeat::EndIf);
                self.flow(number, FlowBeat::Wait(Frames(1.0)));
                self.flow(number, FlowBeat::EndWhile);
            }
        }
    }

    /// A line in a `track who`: who first, if its word is said of someone
    /// and it does not name someone first already.
    pub(super) fn tracked(&self, call: &language::ast::Call) -> Option<String> {
        let who = self.track.as_ref()?;
        let first = call.args.first().map(|arg| arg.text.as_str());
        let said_of_someone = self.lexicon.subject_first(who, Some(&call.word.text), &self.text);
        (said_of_someone && first != Some(who.as_str()) && !self.lexicon.subject_first(&call.word.text, first, &self.text)).then(|| who.clone())
    }

    /// Whether a path is one a film read before the registry (`a.x`,
    /// `a.head_y`): lowered as it was.
    pub(super) fn flat_field(value: &Expr) -> bool {
        matches!(&value.kind, ExprKind::Field(base, field) if matches!(base.kind, ExprKind::Name(_)) && FLAT.contains(&field.text.as_str()))
    }

    /// A value read on someone, the camera, the place, as the line plays:
    /// its number (one of a point's: `a.head.x`); a point's two
    /// (`want_point`): `a.head` in a line's place.
    pub(super) fn read_path(&mut self, value: &Expr, number: usize, want_point: bool) -> Option<Vec<String>> {
        if let Some(read) = self.task_read(value) {
            return Some(read);
        }
        let Some((name, _, fields)) = path_parts(value) else {
            self.error(value.span, "a value is read on a name: “a.head.x”, “camera.zoom”");
            return None;
        };
        let owner = owner_of(name);
        let first = fields.first()?;
        // (The typing tells a property not known, or not played yet.)
        let prop = property_of(owner, &first.text)?;
        if prop.ready != Ready::Played {
            let what = format!("“{}”", language::format::expression(value));
            let number = self.number(value.span);
            self.wrong.push((number, not_yet(value.span, &what, prop.ready.step().unwrap_or(4))));
            return None;
        }
        // (`head_x` is `head.x`: one property, one axis.)
        let (base, mut axis) = match prop.alias.and_then(|alias| alias.split_once('.')) {
            Some((base, axis)) => (base.to_string(), Some(axis.to_string())),
            None => (prop.alias.unwrap_or(prop.name).to_string(), None),
        };
        if let Some(second) = fields.get(1) {
            if axis.is_some() || fields.len() > 2 || !matches!(second.text.as_str(), "x" | "y") {
                self.error(second.span, format!("“.{}” is not read on “{}”: a point has “.x” and “.y”", second.text, language::format::expression(value)));
                return None;
            }
            axis = Some(second.text.clone());
        }
        let point = prop.ty.starts_with("point") || prop.ty.starts_with("vector");
        match (point, &axis, want_point) {
            // (A point where a number is wanted.)
            (true, None, false) => {
                self.error(value.span, format!("“{}” is a point, not a number: read its “.x” or its “.y”", language::format::expression(value)));
                return None;
            }
            (false, Some(_), _) if prop.alias.is_none() => {
                self.error(value.span, format!("“{}” is a number, not a point", language::format::expression(value)));
                return None;
            }
            _ => {}
        }
        // (The music's clock: the number the engine keeps.)
        if owner == Owner::Music && base == "clock" {
            return Some(vec!["music_clock".to_string()]);
        }
        let who = self.put.get(name).cloned().unwrap_or_else(|| name.to_string());
        let (x, y) = (self.temp(), self.temp());
        let line = match (owner, base.as_str()) {
            (Owner::Camera | Owner::Place | Owner::Music, _) => format!("readview {}.{base} {x} {y}", owner.name()),
            (_, "feet") => format!("position {who} {x} {y}"),
            (_, "head" | "hands") => format!("bodypoint {who} {base} {x} {y}"),
            (_, "centre") => format!("bodypoint {who} middle {x} {y}"),
            _ => format!("read {who} {base} {x} {y}"),
        };
        self.engine(number, line);
        Some(match axis.as_deref() {
            Some("y") => vec![y],
            Some(_) => vec![x],
            None if point => vec![x, y],
            None => vec![x],
        })
    }

    /// A word of a line that is a path with no braces (`meowth.back`): its
    /// value as the line's words (a point's two), if it reads a property.
    pub(super) fn path_word(&mut self, arg: &Arg, number: usize) -> Option<String> {
        let value = bare_path(&arg.text, arg.span.start)?;
        let (name, _, fields) = path_parts(&value)?;
        // (`who.1`, a recipe's; `f.png`: words.)
        if self.given_value(name).is_some_and(|_| fields.len() == 1 && !engine::props::any_readable(&fields[0].text)) {
            return None;
        }
        property_of(owner_of(name), &fields.first()?.text)?;
        let read = self.read_path(&value, number, true)?;
        Some(read.iter().map(|var| format!("{{{var}}}")).collect::<Vec<_>>().join(" "))
    }

    /// A point written in a line's place, `(300, 200)`: its two numbers.
    pub(super) fn point_word(&mut self, value: &Expr, number: usize) -> Option<String> {
        let ExprKind::Point(x, y) = &value.kind else { return None };
        let mut made = Vec::new();
        for side in [x, y] {
            made.push(match folded(side) {
                Some(known) => number_text(known.round()),
                None => format!("{{{}}}", self.value(side, number)?),
            });
        }
        Some(made.join(" "))
    }
}

/// The events the engine watches (`engine::script::events`).
const PLAYED_EVENTS: [&str; 15] =
    ["near", "sees", "could_see", "hits", "touches", "strikes", "goes_off", "ko", "arrives", "leaves", "after", "ends", "lands", "says", "said"];

/// Where an event is written.
fn event_span(event: &Event) -> Span {
    match event {
        Event::Happens(Happening { span, .. }) => *span,
        Event::Arrives(Name { span, .. }) | Event::Leaves(Name { span, .. }) | Event::Knocked(Name { span, .. }) => *span,
        Event::Becomes(test) => test.span,
        Event::Either(first, second) => event_span(first).to(event_span(second)),
    }
}

/// A branch of a race: a line, so long, what waits for an event.
pub(super) enum Branch<'s> {
    Line(&'s Stmt),
    Wait(String),
    Until(&'s Event),
}

/// A branch's own name (`agent run to exit as escape`, `do as escape`), and
/// the line without it.
fn branch_named(stmt: &Stmt) -> (Option<String>, Option<Stmt>) {
    match &stmt.kind {
        Kind::Block(block) if matches!(block.opening, Opening::Do) => (block.named.as_ref().map(|name| name.text.clone()), None),
        // (`wait until e as caught`: the line without its name.)
        Kind::Until { line, event, named: Some(name) } => {
            let kind = Kind::Until { line: line.clone(), event: event.clone(), named: None };
            (Some(name.text.clone()), Some(Stmt { kind, ..stmt.clone() }))
        }
        Kind::Call(call) if call.args.len() >= 2 && call.args[call.args.len() - 2].text == "as" => {
            let mut call = call.clone();
            let name = call.args.pop().map(|arg| arg.text);
            call.args.pop();
            (name, Some(Stmt { kind: Kind::Call(call), ..stmt.clone() }))
        }
        _ => (None, None),
    }
}

/// The names `as name` gives tasks in these lines: a line beside, a
/// block, a branch of a race (a task's `.done` reads them).
pub(crate) fn task_names(stmts: &[Stmt], into: &mut std::collections::HashSet<String>) {
    for stmt in stmts {
        if let Some(name) = stmt.beside.as_ref().and_then(|beside| beside.named.as_ref()) {
            into.insert(name.text.clone());
        }
        match &stmt.kind {
            Kind::Block(block) => {
                into.extend(block.named.iter().map(|name| name.text.clone()));
                if matches!(block.opening, Opening::Race) {
                    into.extend(block.body.iter().filter_map(|stmt| branch_named(stmt).0));
                }
                task_names(&block.body, into);
                block.parts.iter().for_each(|part| task_names(&part.body, into));
            }
            Kind::Until { line, named, .. } => {
                into.extend(named.iter().map(|name| name.text.clone()));
                task_names(std::slice::from_ref(&**line), into);
            }
            Kind::Within { line, .. } => task_names(std::slice::from_ref(&**line), into),
            _ => {}
        }
    }
}
