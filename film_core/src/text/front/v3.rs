//! What the language's v3 adds, as far as it plays today: `do` … `end`
//! (`end &` beside the film), `track who`, `stop` of an `every`, `wait until
//! test`, the values read on someone, the camera, the place (the
//! registry's, `engine::props::READABLE`), a path or a calculation with no
//! braces in a line. What needs the task machine, the events or the live
//! values of the steps after is read and checked, then told not played yet
//! (`E-NOT-YET`), never left to do nothing.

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
                    let opening = beside.named.as_ref().map_or("beside".to_string(), |name| format!("beside {}", name.text));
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
            Opening::Race => self.not_played(block.opening_span, "“race”", 3),
            Opening::OnStop => self.not_played(block.opening_span, "“on stop”", 3),
            Opening::Whenever(_) => self.not_played(block.opening_span, "“whenever”", 5),
            Opening::When(event) => self.not_played(event_span(event), "“when” on an event", 5),
            _ => {}
        }
    }

    /// `stop name`, `line until event`, `line within 3s`.
    pub(super) fn v3_stmt(&mut self, stmt: &Stmt, number: usize) {
        match &stmt.kind {
            // (An `every … as name`: as `cease name` stops it.)
            Kind::Stop(name) if self.everies.contains(&name.text) => self.flow(number, crate::emit::set(format!("_active_{}", name.text), Value::Number(0.0))),
            Kind::Stop(name) => self.not_played(stmt.span, &format!("“stop {}”", name.text), 3),
            // (`wait until test`: until it holds.)
            Kind::Until { line, event: Event::Becomes(test) } if matches!(&line.kind, Kind::Call(call) if call.word.text == "wait" && call.args.is_empty()) => {
                self.wait_until(test, number);
            }
            Kind::Until { event, .. } => {
                let step = if matches!(event, Event::Becomes(_)) { 3 } else { 5 };
                self.not_played(stmt.span, "a line “until” an event", step);
            }
            Kind::Within { .. } => self.not_played(stmt.span, "a line “within” a time", 3),
            _ => {}
        }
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
            // (A point kept as a value, `let p = a.head`: the values of step 4.)
            (true, None, false) => {
                let what = format!("“{}”, a point kept as a value (its “.x” and its “.y” are read today)", language::format::expression(value));
                self.not_played(value.span, &what, 4);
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

/// Where an event is written.
fn event_span(event: &Event) -> Span {
    match event {
        Event::Happens(Happening { span, .. }) => *span,
        Event::Arrives(Name { span, .. }) | Event::Leaves(Name { span, .. }) | Event::Knocked(Name { span, .. }) => *span,
        Event::Becomes(test) => test.span,
        Event::Either(first, second) => event_span(first).to(event_span(second)),
    }
}
