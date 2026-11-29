//! The events of the language's v3 (step 5): `when e … end` (once),
//! `whenever e … end` (each time, a task that never ends by itself),
//! `line until e`, a `race`'s branch, `wait until e`. Each event is
//! watched by the engine from the line that arms it (`watch <n> …`,
//! `engine::script::events`), its conditions the engine's words: `a near b
//! 40px`, `a sees b [within d]`, `a could_see b`, `a hits b`, `a touches
//! b`, `a strikes`, `g goes_off`, `a is ko`, `a arrives`, `a leaves`,
//! `after 2s`, `e1 or e2`, `any team …` (each of them). Only the pairs
//! written are tested, in the order the film writes them.
//!
//! What waits for one waits until `_ev<n>` is past 0; `whenever` takes
//! each time once (one set off again while its lines play is one more
//! time, not one more each). `whenever e as name` names its task and the
//! event, read within: `name.who`, `name.other`, `name.at`, `name.time`,
//! `name.count`, `name.happened`.

use language::ast::{Happening, Name};

use super::live::Val;
use super::*;

/// The number counting how many times an event happened.
pub(super) fn count_var(id: u32) -> String {
    format!("_ev{id}_count")
}

/// The number of an event's set off and not yet taken.
fn pending_var(id: u32) -> String {
    format!("_ev{id}")
}

/// How near is near, how far a gaze goes, when the film says not.
const NEAR: f64 = 16.0;
const SIGHT: f64 = 120.0;

impl Lower<'_> {
    /// `let seen = …`: an event is kept by `whenever … as name` only.
    pub(super) fn assign_event(&mut self, _var: &str, _value: &Expr, _number: usize) -> bool {
        false
    }

    /// Whether the engine watches that event (else a test, waited for as before).
    pub(super) fn watched_event(event: &Event) -> bool {
        match event {
            Event::Becomes(_) => false,
            Event::Either(first, second) => Self::watched_event(first) && Self::watched_event(second),
            _ => true,
        }
    }

    /// Someone an event names: his name (put in), a number holding him
    /// (`let n = squad.nearest(p)`), each of a team (`any`).
    fn event_who(&mut self, name: &Name, any: bool) -> Option<Vec<String>> {
        let value = Expr { kind: ExprKind::Name(name.text.clone()), span: name.span };
        match self.live(&value, self.number(name.span))? {
            Val::Who(who, _) if !any => Some(vec![who]),
            Val::Team(members, _) if any => Some(members),
            other => {
                let wanted = if any { "a team (“any squad …”)" } else { "someone" };
                self.error(name.span, format!("“{}” is {}, where {wanted} is wanted", name.text, other.said()));
                None
            }
        }
    }

    /// A distance, a time as the engine writes it: pixels, frames.
    fn measured(&mut self, measure: Option<&Expr>, usual: f64, time: bool, number: usize) -> Option<String> {
        let Some(measure) = measure else { return Some(number_text(usual)) };
        match time {
            true => self.frames(measure, number),
            false => match folded(measure) {
                Some(pixels) => Some(number_text(pixels)),
                None => self.value(measure, number),
            },
        }
    }

    /// The engine's words of each condition of an event; none if one is not
    /// played (told).
    fn leaves(&mut self, event: &Event, number: usize) -> Option<Vec<String>> {
        let one = |who: &str, verb: &str| format!("{verb} {who}");
        Some(match event {
            Event::Arrives(who) => self.event_who(who, false)?.iter().map(|who| one(who, "arrives")).collect(),
            Event::Leaves(who) => self.event_who(who, false)?.iter().map(|who| one(who, "leaves")).collect(),
            Event::Knocked(who) => self.event_who(who, false)?.iter().map(|who| one(who, "ko")).collect(),
            Event::Either(first, second) => {
                let mut leaves = self.leaves(first, number)?;
                leaves.extend(self.leaves(second, number)?);
                leaves
            }
            Event::Becomes(test) => {
                self.error(test.span, "a test is waited for alone (“wait until test”), not with an event (“or”)");
                return None;
            }
            Event::Happens(Happening { span, any, who, verb, other, measure, .. }) => {
                let verb = verb.text.as_str();
                if verb == "after" {
                    return Some(vec![format!("after {}", self.measured(measure.as_ref(), 0.0, true, number)?)]);
                }
                // (`any grenade goes_off`: each thing of that kind, `grenade2`, one made `new`.)
                if *any
                    && verb == "goes_off"
                    && !matches!(self.live(&Expr { kind: ExprKind::Name(who.text.clone()), span: who.span }, number), Some(Val::Team(..)))
                {
                    let kind = self.put.get(&who.text).cloned().unwrap_or_else(|| who.text.clone());
                    return Some(vec![format!("goes_off {kind} any")]);
                }
                let subjects = self.event_who(who, *any)?;
                let other = match (other, verb) {
                    (Some(other), _) => Some(self.event_who(other, false)?.remove(0)),
                    (None, "near" | "sees" | "could_see" | "hits" | "touches") => {
                        self.error(*span, format!("“{verb}” is between two: “{} {verb} b”", who.text));
                        return None;
                    }
                    (None, _) => None,
                };
                let mut leaves = Vec::new();
                for subject in subjects {
                    leaves.push(match (verb, &other) {
                        ("near", Some(other)) => format!("near {subject} {other} {}", self.measured(measure.as_ref(), NEAR, false, number)?),
                        ("sees" | "could_see", Some(other)) => {
                            let could = if verb == "could_see" { " could" } else { "" };
                            format!("sees {subject} {other} {}{could}", self.measured(measure.as_ref(), SIGHT, false, number)?)
                        }
                        ("hits" | "touches", Some(other)) => format!("hits {subject} {other}"),
                        ("strikes", None) => one(&subject, "strikes"),
                        ("goes_off", None) => one(&subject, "goes_off"),
                        ("ko", None) => one(&subject, "ko"),
                        ("arrives", None) => one(&subject, "arrives"),
                        ("leaves", None) => one(&subject, "leaves"),
                        ("lands", None) => one(&subject, "lands"),
                        ("says", None) => one(&subject, "says"),
                        ("said", None) => one(&subject, "said"),
                        _ => {
                            self.not_played(*span, &format!("the event “{verb}”"), 5);
                            return None;
                        }
                    });
                }
                leaves
            }
        })
    }

    /// `guard could_see agent`, `a near b 30px` in a calculation: 1 if it
    /// holds as the line plays, else 0 (`holds`), the name of that number.
    pub(super) fn relation(&mut self, value: &Expr, number: usize) -> Option<String> {
        let ExprKind::Relation(verb, a, b, measure) = &value.kind else { return None };
        let named = |side: &Expr| match &side.kind {
            ExprKind::Name(name) => Some(Name { text: name.clone(), span: side.span }),
            _ => None,
        };
        let (Some(who), Some(other)) = (named(a), named(b)) else {
            self.error(value.span, format!("“{verb}” is between two named: “guard {verb} agent”", verb = verb.text));
            return None;
        };
        let happening = Happening {
            span: value.span,
            any: false,
            who,
            verb: verb.clone(),
            other: Some(other),
            measure: measure.as_deref().cloned(),
            within: verb.text != "near" && measure.is_some(),
        };
        let leaves = self.leaves(&Event::Happens(happening), number)?;
        let made = self.temp();
        self.engine(number, format!("holds {made} {}", leaves.first()?));
        Some(made)
    }

    /// An event watched from here on: its number (` once`: a `when`'s;
    /// ` now`: a line's that waits, a state that holds already happening).
    fn watch(&mut self, event: &Event, how: &str, number: usize) -> Option<u32> {
        let leaves = self.leaves(event, number)?;
        self.watches += 1;
        let id = self.watches;
        self.engine(number, format!("watch {id}{how} {}", leaves.join(" or ")));
        Some(id)
    }

    /// `t ends`: the test that a task named is over, of itself or stopped.
    pub(super) fn task_ends(&mut self, event: &Event) -> Option<Test> {
        let Event::Happens(Happening { who, verb, other: None, .. }) = event else { return None };
        if verb.text != "ends" {
            return None;
        }
        if !self.tasks.contains(&who.text) {
            self.error(who.span, format!("“{} ends”: no task is named “{}” (“& as {}”)", who.text, who.text, who.text));
            return Some(Test { any: Vec::new() });
        }
        let name = crate::words::plain(&who.text);
        let over = |what: &str| vec![Condition { var: engine::task_var(&name, what), compare: Compare::Equal, value: Value::Number(1.0) }];
        Some(Test { any: vec![over("done"), over("stopped")] })
    }

    /// Waits for an event the engine watches (`until`, a branch, `wait until`).
    pub(super) fn wait_event(&mut self, event: &Event, number: usize) {
        if let Some(ends) = self.task_ends(event) {
            self.flow(number, FlowBeat::WaitUntil(ends));
            return;
        }
        if let Some(id) = self.watch(event, " now", number) {
            self.flow(number, FlowBeat::WaitUntil(compared(&pending_var(id), Compare::Greater, "0")));
        }
    }

    /// `when e … end`: beside the film, once the event happens; not waited
    /// for at its block's end (stopped there if it has not happened).
    pub(super) fn when_event(&mut self, block: &Block, event: &Event, number: usize) {
        // (`when t ends`: once the task is over.)
        if let Some(ends) = self.task_ends(event) {
            let name = block.named.as_ref().map_or_else(|| format!("when{}", self.temp()), |name| name.text.clone());
            self.open(number, format!("_endless {name}"));
            self.flow(number, FlowBeat::WaitUntil(ends));
            let body = self.apart(&block.body);
            self.out.extend(body);
            self.close();
            return;
        }
        let Some(id) = self.watch(event, " once", number) else { return };
        // (Never waited for: one whose event did not happen is stopped at its block's end.)
        let name = block.named.as_ref().map_or_else(|| format!("when{id}"), |name| name.text.clone());
        self.open(number, format!("_endless {name}"));
        self.flow(number, FlowBeat::WaitUntil(compared(&pending_var(id), Compare::Greater, "0")));
        self.event_body(block, id);
        self.close();
    }

    /// `whenever e … end`: a task that never ends by itself, its lines each
    /// time the event happens (a test: each time it becomes true).
    pub(super) fn whenever(&mut self, block: &Block, event: &Event, number: usize, end: usize) {
        if let Event::Becomes(test) = event {
            let name = block.named.as_ref().map_or_else(|| format!("whenever{}", self.temp()), |name| name.text.clone());
            self.open(number, format!("_endless {name}"));
            self.flow(number, FlowBeat::While(compared("1", Compare::Equal, "1")));
            let not = Expr { kind: ExprKind::Unary(UnOp::Not, Box::new(test.clone())), span: test.span };
            self.wait_test(test, number);
            let body = self.apart(&block.body);
            self.out.extend(body);
            self.wait_test(&not, end);
            self.flow(end, FlowBeat::EndWhile);
            self.close();
            return;
        }
        let Some(id) = self.watch(event, "", number) else { return };
        let name = block.named.as_ref().map_or_else(|| format!("whenever{id}"), |name| name.text.clone());
        self.open(number, format!("_endless {name}"));
        self.flow(number, FlowBeat::While(compared("1", Compare::Equal, "1")));
        self.flow(number, FlowBeat::WaitUntil(compared(&pending_var(id), Compare::Greater, "0")));
        self.flow(number, crate::emit::set(pending_var(id), Value::Number(0.0)));
        self.event_body(block, id);
        self.flow(end, FlowBeat::EndWhile);
        self.close();
    }

    /// A block's lines, its `as name` the event's within.
    fn event_body(&mut self, block: &Block, id: u32) {
        let kept = block.named.as_ref().map(|name| (name.text.clone(), self.watched.insert(name.text.clone(), id)));
        let body = self.apart(&block.body);
        self.out.extend(body);
        if let Some((name, before)) = kept {
            match before {
                Some(before) => _ = self.watched.insert(name, before),
                None => _ = self.watched.remove(&name),
            }
        }
    }

    /// What is read on an event named (`blast.at`, `seen.happened`).
    pub(super) fn event_property(&mut self, id: u32, field: &Name) -> Option<Val> {
        let var = |what: &str| format!("_ev{id}_{what}");
        Some(match field.text.as_str() {
            "count" => Val::Num(count_var(id)),
            "time" => Val::Num(var("time")),
            "happened" => {
                let number = self.number(field.span);
                let made = self.temp();
                self.flow(number, crate::emit::set(&made, Value::Number(0.0)));
                self.flow(number, FlowBeat::If(compared(&count_var(id), Compare::Greater, "0")));
                self.flow(number, crate::emit::set(&made, Value::Number(1.0)));
                self.flow(number, FlowBeat::EndIf);
                Val::Num(made)
            }
            "who" | "other" => Val::Who(var(&field.text), Some(self.cast.clone())),
            "at" => Val::Pt(var("at_x"), var("at_y")),
            other => {
                self.error(field.span, format!("an event has “.happened”, “.count”, “.who”, “.other”, “.at”, “.time”, not “.{other}”"));
                return None;
            }
        })
    }

    /// Waits until a test holds (see `v3`'s).
    fn wait_test(&mut self, test: &Expr, number: usize) {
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
}
