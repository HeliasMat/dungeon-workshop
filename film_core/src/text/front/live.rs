//! The live values of the language's v3 (step 4): what a line reads as it
//! plays, of any type the registry has (`engine::props::READABLE`), kept
//! by a name (`let p = meowth.head`) or read where it is written. Each is
//! read by the engine's `get` (`engine::script::query`) as the stage is at
//! the frame the line plays, and kept one way for each type: a number as
//! it is, a point or a vector as two (`_t_x`, `_t_y`), words, someone as
//! his number, a list as its count and each of its values.
//!
//! - Points and vectors: `p - q`, `p + v`, `v * 2`, `-v`, `v.x`,
//!   `v.length`, `v.direction`, `v.turned(90deg)`, `distance(p, q)`,
//!   `a.direction_to(b)`, `a.front(20px)`, written in a line's place as
//!   their two numbers.
//! - Words (`movement`, `ground_at(p)`, `body_size`), compared with
//!   `==` (`same`).
//! - Someone (`holds`, `mount`, `nearest`, `random`): his number; compared
//!   with someone (`h == apple`), true if there is one, read on
//!   (`h.x`), and in a word's line played for whichever of those he may
//!   be he is (`if same … elif …`).
//! - Teams, written (`[a, b, c]`) and kept (`let squad = …`): `count`,
//!   `first`, `random`, `nearest(p)`, `farthest(p)`, `centre`; `where`,
//!   `sorted by`, `nearest` with `it`; `for each` through them, as they
//!   are as it plays.
//! - Lists the stage gives (`riders`, `place.exits`, `path(a, b)`,
//!   `types`): `count`, `first`, `nearest(p)`, `for each` through them.

use engine::props::{Owner, Ready};
use language::ast::Name;
use language::expr::path_parts;

use super::v3::{owner_of, property_of};
use super::*;

/// What a value kept by a name is, past a number.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Live {
    Point,
    Text,
    /// Someone, among those he may be (for a word's line).
    Who(Vec<String>),
    /// A team written: its members.
    Team(Vec<String>, Picked),
    /// A list the stage gave: what each of it is.
    List(Box<Live>),
    Area,
    /// An event (step 5), by its number.
    Event(u32),
    Number,
}

/// A value lowered: where the engine keeps it.
#[derive(Clone, Debug)]
pub(super) enum Val {
    /// A number: written, or the name of one.
    Num(String),
    Pt(String, String),
    /// Words kept by a name, or a word as written.
    Text(String),
    /// Someone by his name (`put` in), or a number holding him and those he may be.
    Who(String, Option<Vec<String>>),
    /// The members of a team, each with what keeps it (none: all of
    /// them, in their order) — a test that holds or not (`where`), its
    /// rank (`sorted by`).
    Team(Vec<String>, Picked),
    /// A list kept by a name, what each of it is.
    List(String, Live),
    Area(String),
    Event(u32),
}

/// Which of a team are taken, and in which order.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum Picked {
    #[default]
    All,
    /// Each member's number: 1 if it is taken.
    Where(Vec<String>),
    /// Each member's rank, from 1.
    Ranked(Vec<String>),
}

impl Val {
    pub(super) fn said(&self) -> &'static str {
        match self {
            Val::Num(_) => "a number",
            Val::Pt(..) => "a point",
            Val::Text(_) => "words",
            Val::Who(..) => "someone",
            Val::Team(..) => "a team",
            Val::List(..) => "a list",
            Val::Area(_) => "an area",
            Val::Event(_) => "an event",
        }
    }
}

/// What a type the registry writes is kept as.
fn kind_of(ty: &str) -> Live {
    let ty = ty.trim_end_matches('?');
    if let Some(inner) = ty.strip_prefix("list<").and_then(|inner| inner.strip_suffix('>')) {
        return Live::List(Box::new(kind_of(inner)));
    }
    match ty {
        "point" | "vector" => Live::Point,
        "text" | "face" => Live::Text,
        "pokemon" | "thing" => Live::Who(Vec::new()),
        "area" => Live::Area,
        "list" => Live::List(Box::new(Live::Who(Vec::new()))),
        _ => Live::Number,
    }
}

impl Lower<'_> {
    /// What a name kept is, past a number.
    pub(super) fn kept_kind(&self, name: &str) -> Option<(String, Live)> {
        let var = self.variable(name)?;
        let kind = self.kinds.get(&var)?.clone();
        Some((var, kind))
    }

    /// Whether a value is read by the live values (else as a number, as before).
    pub(super) fn is_live(&self, value: &Expr) -> bool {
        if let Some(field) = self.record_field(value) {
            return self.is_live(&field);
        }
        match &value.kind {
            ExprKind::Method(..) | ExprKind::Where(..) | ExprKind::SortedBy(..) | ExprKind::Nearest(..) | ExprKind::List(_) | ExprKind::Point(..) => true,
            ExprKind::Name(name) => self.kept_kind(name).is_some_and(|(_, kind)| kind != Live::Number) || self.watched.contains_key(name),
            ExprKind::Field(..) => match path_parts(value) {
                Some((name, _, fields)) => {
                    if name == "it" || self.kept_kind(name).is_some() || self.watched.contains_key(name) {
                        return true;
                    }
                    // (A property the engine reads as no number: someone, words, a list.)
                    let owner = owner_of(name);
                    let first = fields.first().map(|field| field.text.as_str()).unwrap_or_default();
                    let known = property_of(owner, first).is_some_and(|prop| !matches!(kind_of(prop.ty), Live::Number | Live::Point));
                    known || self.put.get(name).is_some_and(|put| put.starts_with('_'))
                }
                // (On a calculation: `(a.head - b.head).length`.)
                None => true,
            },
            ExprKind::Binary(BinOp::Plus | BinOp::Minus | BinOp::Times | BinOp::Divide, left, right) => self.is_live(left) || self.is_live(right),
            ExprKind::Unary(UnOp::Minus, inner) => self.is_live(inner),
            ExprKind::Call(called, args) if called.text == "distance" => args.iter().any(|arg| !matches!(arg.kind, ExprKind::Name(_)) || self.is_live(arg)),
            ExprKind::Call(called, _) => self.returns.contains_key(&called.text),
            _ => false,
        }
    }

    /// A `get` of the engine's: the name its value is kept by.
    fn get(&mut self, number: usize, of: &str, prop: &str, args: &[String]) -> String {
        let made = self.temp();
        let mut line = format!("get {made} {of} {prop}");
        for arg in args {
            line.push(' ');
            line.push_str(arg);
        }
        self.engine(number, line);
        made
    }

    /// A value kept by `get`, as its type has it.
    fn kept_as(made: String, kind: &Live) -> Val {
        match kind {
            Live::Point => Val::Pt(format!("{made}_x"), format!("{made}_y")),
            Live::Text => Val::Text(made),
            Live::Who(among) => Val::Who(made, Some(among.clone())),
            Live::List(of) => Val::List(made, (**of).clone()),
            Live::Area => Val::Area(made),
            Live::Team(members, picked) => Val::Team(members.clone(), picked.clone()),
            Live::Event(id) => Val::Event(*id),
            Live::Number => Val::Num(made),
        }
    }

    /// A value kept by a name: the name, as its type keeps it.
    fn named_val(var: &str, kind: &Live) -> Val {
        match kind {
            Live::Point => Val::Pt(format!("{var}_x"), format!("{var}_y")),
            Live::Text => Val::Text(var.to_string()),
            Live::Who(among) => Val::Who(var.to_string(), Some(among.clone())),
            Live::Team(members, picked) => Val::Team(members.clone(), picked.clone()),
            Live::List(of) => Val::List(var.to_string(), (**of).clone()),
            Live::Area => Val::Area(var.to_string()),
            Live::Event(id) => Val::Event(*id),
            Live::Number => Val::Num(var.to_string()),
        }
    }

    /// Two numbers put together: worked out now, or by a `calc`.
    fn calc(&mut self, number: usize, a: &str, op: &str, b: &str) -> String {
        if let (Ok(a), Ok(b)) = (a.parse::<f64>(), b.parse::<f64>()) {
            return number_text(match op {
                "+" => a + b,
                "-" => a - b,
                "*" => a * b,
                _ if b != 0.0 => a / b,
                _ => 0.0,
            });
        }
        let made = self.temp();
        self.flow(number, crate::emit::calc(&made, operand(a), op, operand(b)));
        made
    }

    /// Someone as a `get` names him: by his name, or the number holding him.
    fn who_word(who: &str) -> String {
        who.to_string()
    }

    /// A value of any type, lowered: none if it cannot be (told).
    pub(super) fn live(&mut self, value: &Expr, number: usize) -> Option<Val> {
        if let Some(field) = self.record_field(value) {
            return self.live(&field, number);
        }
        if let Some(known) = folded(value) {
            return Some(Val::Num(number_text(known)));
        }
        match &value.kind {
            ExprKind::Point(x, y) => {
                let (x, y) = (self.value(x, number)?, self.value(y, number)?);
                Some(Val::Pt(x, y))
            }
            ExprKind::Text(text) => Some(Val::Text(text.replace(char::is_whitespace, "_"))),
            ExprKind::List(items) => {
                let mut members = Vec::new();
                for item in items {
                    match self.live(item, number)? {
                        Val::Who(name, None) => members.push(name),
                        other => {
                            self.error(item.span, format!("a team is written of names, not of {}: “{}”", other.said(), expression(item)));
                            return None;
                        }
                    }
                }
                Some(Val::Team(members, Picked::All))
            }
            ExprKind::Name(name) => Some(self.name_val(name)),
            ExprKind::Unary(UnOp::Minus, inner) => match self.live(inner, number)? {
                Val::Pt(x, y) => Some(Val::Pt(self.calc(number, "0", "-", &x), self.calc(number, "0", "-", &y))),
                Val::Num(n) => Some(Val::Num(self.calc(number, "0", "-", &n))),
                other => self.not_a(value, &other, "a number or a point"),
            },
            ExprKind::Binary(op @ (BinOp::Plus | BinOp::Minus | BinOp::Times | BinOp::Divide), left, right) => {
                let (a, b) = (self.live(left, number)?, self.live(right, number)?);
                let sign = op.sign();
                match (a, b) {
                    (Val::Num(a), Val::Num(b)) => Some(Val::Num(self.calc(number, &a, sign, &b))),
                    (Val::Pt(ax, ay), Val::Pt(bx, by)) if matches!(op, BinOp::Plus | BinOp::Minus) => {
                        Some(Val::Pt(self.calc(number, &ax, sign, &bx), self.calc(number, &ay, sign, &by)))
                    }
                    (Val::Pt(x, y), Val::Num(n)) if matches!(op, BinOp::Times | BinOp::Divide) => {
                        Some(Val::Pt(self.calc(number, &x, sign, &n), self.calc(number, &y, sign, &n)))
                    }
                    (Val::Num(n), Val::Pt(x, y)) if *op == BinOp::Times => Some(Val::Pt(self.calc(number, &n, "*", &x), self.calc(number, &n, "*", &y))),
                    (a, b) => {
                        self.error(value.span, format!("“{}”: {} {sign} {} gives nothing", expression(value), a.said(), b.said()));
                        None
                    }
                }
            }
            ExprKind::Call(called, args) if called.text == "distance" => {
                let [a, b] = args.as_slice() else {
                    self.error(value.span, "“distance” takes two: someone or a point each");
                    return None;
                };
                let (a, b) = (self.point_of(a, number)?, self.point_of(b, number)?);
                let (x, y) = (self.calc(number, &a.0, "-", &b.0), self.calc(number, &a.1, "-", &b.1));
                Some(Val::Num(self.get(number, "vector", "length", &[x, y])))
            }
            // (A recipe giving back a point, words, someone: kept as its type.)
            ExprKind::Call(called, args) if self.returns.contains_key(&called.text) => {
                let kind = kind_of(&self.returns[&called.text]);
                let made = self.called(value.span, &called.text, args, number)?;
                Some(match kind {
                    Live::Who(_) => Val::Who(made, Some(self.cast.clone())),
                    Live::Text => {
                        self.kinds.insert(made.clone(), Live::Text);
                        Val::Text(made)
                    }
                    kind => Self::named_val(&made, &kind),
                })
            }
            ExprKind::Call(..) => self.value(value, number).map(Val::Num),
            ExprKind::Field(base, field) => self.property_val(value, base, field, &[], number),
            ExprKind::Method(base, field, args) => self.property_val(value, base, field, args, number),
            ExprKind::Where(list, test) | ExprKind::SortedBy(list, test) => {
                let where_ = matches!(value.kind, ExprKind::Where(..));
                let Val::Team(members, picked) = self.live(list, number)? else {
                    self.error(list.span, format!("“{}” goes through a team written (“[a, b]”, or one kept)", if where_ { "where" } else { "sorted by" }));
                    return None;
                };
                if !matches!(picked, Picked::All) {
                    self.error(list.span, "one “where” or “sorted by” at a time");
                    return None;
                }
                let picked = match where_ {
                    true => Picked::Where(self.each_test(&members, test, number)?),
                    false => Picked::Ranked(self.ranks(&members, test, number)?),
                };
                Some(Val::Team(members, picked))
            }
            ExprKind::Nearest(list, to) => {
                let to = self.point_of(to, number)?;
                match self.live(list, number)? {
                    Val::Team(members, picked) => self.team_nearest(&members, &picked, to, false, number),
                    Val::List(var, of) => Some(Self::kept_as(self.get(number, &var, "nearest", &[to.0, to.1]), &of)),
                    other => self.not_a(list, &other, "a team or a list"),
                }
            }
            _ => self.value(value, number).map(Val::Num),
        }
    }

    fn not_a<T>(&mut self, value: &Expr, val: &Val, wanted: &str) -> Option<T> {
        self.error(value.span, format!("“{}” is {}, where {wanted} is wanted", expression(value), val.said()));
        None
    }

    /// A name: kept (a point, a team…), `it` of a team gone through,
    /// someone put for it, someone of the scene.
    fn name_val(&mut self, name: &str) -> Val {
        if let Some(id) = self.watched.get(name) {
            return Val::Event(*id);
        }
        if let Some((var, kind)) = self.kept_kind(name) {
            return Self::named_val(&var, &kind);
        }
        if let Some(put) = self.put.get(name).cloned() {
            // (Each of a list gone through as it plays: kept by its own name.)
            if let Some(kind) = self.kinds.get(&put).cloned() {
                return Self::named_val(&put, &kind);
            }
            return Val::Who(put, None);
        }
        match self.variable(name) {
            Some(var) => Val::Num(var),
            None if matches!(name, "camera" | "place" | "music") => Val::Who(name.to_string(), None),
            None => Val::Who(name.to_string(), None),
        }
    }

    /// Someone's feet, or a point: its two numbers.
    pub(super) fn point_of(&mut self, value: &Expr, number: usize) -> Option<(String, String)> {
        match self.live(value, number)? {
            Val::Pt(x, y) => Some((x, y)),
            Val::Who(who, _) => {
                let made = self.get(number, &Self::who_word(&who), "feet", &[]);
                Some((format!("{made}_x"), format!("{made}_y")))
            }
            other => self.not_a(value, &other, "a point or someone"),
        }
    }

    /// What a property gives, read on what it is read on.
    fn property_val(&mut self, value: &Expr, base: &Expr, field: &Name, args: &[Expr], number: usize) -> Option<Val> {
        // (A task's `.done`: the engine's own number.)
        if args.is_empty()
            && let Some(read) = self.task_read(value)
        {
            return read.into_iter().next().map(Val::Num);
        }
        let on = self.live(base, number)?;
        let name = field.text.as_str();
        match on {
            Val::Pt(x, y) => match (name, args) {
                ("x", []) => Some(Val::Num(x)),
                ("y", []) => Some(Val::Num(y)),
                ("length", []) => Some(Val::Num(self.get(number, "vector", "length", &[x, y]))),
                ("direction", []) => Some(Self::kept_as(self.get(number, "vector", "direction", &[x, y]), &Live::Point)),
                ("turned", [angle]) => {
                    let angle = self.value(angle, number)?;
                    Some(Self::kept_as(self.get(number, "vector", "turned", &[x, y, angle]), &Live::Point))
                }
                _ => {
                    self.error(field.span, format!("a point has “.x”, “.y”, “.length”, “.direction”, “.turned(a)”, not “.{name}”"));
                    None
                }
            },
            Val::Team(members, picked) => self.team_property(value, &members, &picked, field, args, number),
            Val::List(var, of) => {
                let given = match args {
                    [] => Vec::new(),
                    [to] => {
                        let (x, y) = self.point_of(to, number)?;
                        vec![x, y]
                    }
                    _ => return self.not_a(value, &Val::List(var, of), "one point"),
                };
                match name {
                    "count" => Some(Val::Num(self.get(number, &var, "count", &[]))),
                    "first" | "last" | "nearest" | "farthest" => Some(Self::kept_as(self.get(number, &var, name, &given), &of)),
                    _ => {
                        self.error(field.span, format!("a list has “.count”, “.first”, “.last”, “.nearest(p)”, “.farthest(p)”, not “.{name}”"));
                        None
                    }
                }
            }
            Val::Area(var) => match name {
                "x" | "y" | "w" | "h" => Some(Val::Num(format!("{var}_{name}"))),
                "width" => Some(Val::Num(format!("{var}_w"))),
                "height" => Some(Val::Num(format!("{var}_h"))),
                "centre" => {
                    let half = |this: &mut Self, at: &str, side: &str| {
                        let half = this.calc(number, &format!("{var}_{side}"), "/", "2");
                        this.calc(number, &format!("{var}_{at}"), "+", &half)
                    };
                    let (x, y) = (half(self, "x", "w"), half(self, "y", "h"));
                    Some(Val::Pt(x, y))
                }
                _ => {
                    self.error(field.span, format!("an area has “.x”, “.y”, “.width”, “.height”, “.centre”, not “.{name}”"));
                    None
                }
            },
            Val::Event(id) => self.event_property(id, field),
            Val::Who(who, _) => {
                let owner = match who.as_str() {
                    "camera" | "place" | "music" => owner_of(&who),
                    _ => Owner::Pokemon,
                };
                let Some(prop) = property_of(owner, name) else {
                    // (The typing told it.)
                    return None;
                };
                if prop.ready != Ready::Played {
                    let what = format!("“{}”", expression(value));
                    self.not_played(value.span, &what, prop.ready.step().unwrap_or(4));
                    return None;
                }
                let mut given = Vec::new();
                for arg in args {
                    match self.live(arg, number)? {
                        Val::Num(n) => given.push(n),
                        Val::Pt(x, y) => given.extend([x, y]),
                        // (Someone given: `direction_to b`.)
                        Val::Who(other, _) => given.push(other),
                        other => return self.not_a(arg, &other, "a number, a point or someone"),
                    }
                }
                let base = prop.alias.unwrap_or(prop.name);
                // (`head_x` is `head.x`.)
                if let Some((base, axis)) = base.split_once('.') {
                    let made = self.get(number, &Self::who_word(&who), base, &given);
                    return Some(Val::Num(format!("{made}_{axis}")));
                }
                let of = match owner {
                    Owner::Camera | Owner::Place | Owner::Music => owner.name().to_string(),
                    _ => Self::who_word(&who),
                };
                // (The music's clock: the engine's own number.)
                if owner == Owner::Music && base == "clock" {
                    return Some(Val::Num("music_clock".to_string()));
                }
                let mut kind = kind_of(prop.ty);
                let cast = self.cast.clone();
                match &mut kind {
                    Live::Who(among) => *among = cast,
                    Live::List(of) => {
                        if let Live::Who(among) = &mut **of {
                            *among = cast;
                        }
                    }
                    _ => {}
                }
                let made = self.get(number, &of, base, &given);
                // (Words read: kept by that name, so a `let` copies them.)
                if kind == Live::Text {
                    self.kinds.insert(made.clone(), Live::Text);
                }
                Some(Self::kept_as(made, &kind))
            }
            Val::Num(_) | Val::Text(_) => {
                self.error(field.span, format!("“.{name}” is read on a name, a point or a team, not on {}", on.said()));
                None
            }
        }
    }

    /// Each member's number, 1 if the test holds of it (`it` each of them).
    fn each_test(&mut self, members: &[String], test: &Expr, number: usize) -> Option<Vec<String>> {
        let mut made = Vec::new();
        for member in members {
            let kept = self.put.insert("it".to_string(), member.clone());
            let held = self.temp();
            let test = self.test(test, number);
            match kept {
                Some(kept) => _ = self.put.insert("it".to_string(), kept),
                None => _ = self.put.remove("it"),
            }
            self.flow(number, crate::emit::set(&held, Value::Number(0.0)));
            self.flow(number, FlowBeat::If(test?));
            self.flow(number, crate::emit::set(&held, Value::Number(1.0)));
            self.flow(number, FlowBeat::EndIf);
            made.push(held);
        }
        Some(made)
    }

    /// Each member's value (`it` each of them).
    fn each_value(&mut self, members: &[String], of: &Expr, number: usize) -> Option<Vec<String>> {
        let mut made = Vec::new();
        for member in members {
            let kept = self.put.insert("it".to_string(), member.clone());
            let value = self.value(of, number);
            match kept {
                Some(kept) => _ = self.put.insert("it".to_string(), kept),
                None => _ = self.put.remove("it"),
            }
            made.push(value?);
        }
        Some(made)
    }

    /// Each member's rank by its value, from 1 (the smallest first; the
    /// one written first first, if two are the same).
    fn ranks(&mut self, members: &[String], by: &Expr, number: usize) -> Option<Vec<String>> {
        let keys = self.each_value(members, by, number)?;
        let mut ranks = Vec::new();
        for (at, key) in keys.iter().enumerate() {
            let rank = self.temp();
            self.flow(number, crate::emit::set(&rank, Value::Number(1.0)));
            for (other, before) in keys.iter().enumerate().filter(|(other, _)| *other != at) {
                let compare = if other < at { Compare::LessOrEqual } else { Compare::Less };
                self.flow(number, FlowBeat::If(compared(before, compare, key)));
                self.flow(number, crate::emit::calc(&rank, Value::Var(rank.clone()), "+", Value::Number(1.0)));
                self.flow(number, FlowBeat::EndIf);
            }
            ranks.push(rank);
        }
        Some(ranks)
    }

    /// The one of a team (of those taken) nearest a point, or farthest:
    /// his number.
    fn team_nearest(&mut self, members: &[String], picked: &Picked, to: (String, String), farthest: bool, number: usize) -> Option<Val> {
        let (best, far) = (self.nobody(number), self.temp());
        self.flow(number, crate::emit::set(&far, Value::Number(if farthest { -1.0 } else { 1e9 })));
        for (at, member) in members.iter().enumerate() {
            let feet = self.get(number, member, "feet", &[]);
            let (x, y) = (self.calc(number, &format!("{feet}_x"), "-", &to.0), self.calc(number, &format!("{feet}_y"), "-", &to.1));
            let length = self.get(number, "vector", "length", &[x, y]);
            let mut test = compared(&length, if farthest { Compare::Greater } else { Compare::Less }, &far);
            if let Picked::Where(held) = picked {
                test.any[0].push(Condition { var: held[at].clone(), compare: Compare::Equal, value: Value::Number(1.0) });
            }
            self.flow(number, FlowBeat::If(test));
            self.flow(number, crate::emit::set(&far, Value::Var(length)));
            self.engine(number, format!("get {best} {member} itself"));
            self.flow(number, FlowBeat::EndIf);
        }
        Some(Val::Who(best, Some(members.to_vec())))
    }

    /// A team's property.
    fn team_property(&mut self, value: &Expr, members: &[String], picked: &Picked, field: &Name, args: &[Expr], number: usize) -> Option<Val> {
        let name = field.text.as_str();
        let taken = |at: usize| match picked {
            Picked::Where(held) => Some(held[at].clone()),
            _ => None,
        };
        match (name, args) {
            ("count", []) => match picked {
                Picked::Where(held) => {
                    let count = self.temp();
                    self.flow(number, crate::emit::set(&count, Value::Number(0.0)));
                    for held in held {
                        self.flow(number, crate::emit::calc(&count, Value::Var(count.clone()), "+", Value::Var(held.clone())));
                    }
                    Some(Val::Num(count))
                }
                _ => Some(Val::Num(members.len().to_string())),
            },
            ("first" | "leader", []) => match picked {
                Picked::All => members.first().cloned().map(|first| Val::Who(first, None)),
                _ => self.pick(members, picked, number),
            },
            ("random", []) => {
                // (One of those taken, drawn by the scene's chance.)
                let count = match self.team_property(value, members, picked, &Name { text: "count".to_string(), span: field.span }, &[], number)? {
                    Val::Num(count) => count,
                    _ => return None,
                };
                // (`random` takes numbers written: a hundredth drawn, times the count.)
                let drawn = self.temp();
                self.flow(number, DataBeat::Random { var: drawn.clone(), from: 0, to: 99 });
                let share = self.calc(number, &drawn, "*", &count);
                let picked_at = self.calc(number, &share, "div", "100");
                let best = self.nobody(number);
                let seen = self.temp();
                self.flow(number, crate::emit::set(&seen, Value::Number(0.0)));
                for (at, member) in members.iter().enumerate() {
                    let mut test = compared(&seen, Compare::Equal, &picked_at);
                    if let Some(held) = taken(at) {
                        test.any[0].push(Condition { var: held.clone(), compare: Compare::Equal, value: Value::Number(1.0) });
                    }
                    self.flow(number, FlowBeat::If(test));
                    self.engine(number, format!("get {best} {member} itself"));
                    self.flow(number, FlowBeat::EndIf);
                    match taken(at) {
                        Some(held) => self.flow(number, crate::emit::calc(&seen, Value::Var(seen.clone()), "+", Value::Var(held))),
                        None => self.flow(number, crate::emit::calc(&seen, Value::Var(seen.clone()), "+", Value::Number(1.0))),
                    }
                }
                Some(Val::Who(best, Some(members.to_vec())))
            }
            ("nearest" | "farthest", [to]) => {
                let to = self.point_of(to, number)?;
                self.team_nearest(members, picked, to, name == "farthest", number)
            }
            ("centre", []) => {
                let (sx, sy) = (self.temp(), self.temp());
                self.flow(number, crate::emit::set(&sx, Value::Number(0.0)));
                self.flow(number, crate::emit::set(&sy, Value::Number(0.0)));
                for member in members {
                    let feet = self.get(number, member, "feet", &[]);
                    self.flow(number, crate::emit::calc(&sx, Value::Var(sx.clone()), "+", Value::Var(format!("{feet}_x"))));
                    self.flow(number, crate::emit::calc(&sy, Value::Var(sy.clone()), "+", Value::Var(format!("{feet}_y"))));
                }
                let count = members.len().max(1).to_string();
                Some(Val::Pt(self.calc(number, &sx, "/", &count), self.calc(number, &sy, "/", &count)))
            }
            _ => {
                self.error(
                    field.span,
                    format!("a team has “.count”, “.first”, “.random”, “.nearest(p)”, “.farthest(p)”, “.centre”, not “{}”", expression(value)),
                );
                None
            }
        }
    }

    /// A number made for someone, no one yet.
    fn nobody(&mut self, number: usize) -> String {
        let made = self.temp();
        self.flow(number, crate::emit::set(&made, Value::Number(engine::NOBODY)));
        made
    }

    /// The first of those taken: by rank, or the first that holds.
    fn pick(&mut self, members: &[String], picked: &Picked, number: usize) -> Option<Val> {
        let best = self.nobody(number);
        // (Gone through from the last: the first that is taken is kept last.)
        for (at, member) in members.iter().enumerate().rev() {
            let test = match picked {
                Picked::Where(held) => compared(&held[at], Compare::Equal, "1"),
                Picked::Ranked(ranks) => compared(&ranks[at], Compare::Equal, "1"),
                Picked::All => compared("1", Compare::Equal, "1"),
            };
            self.flow(number, FlowBeat::If(test));
            self.engine(number, format!("get {best} {member} itself"));
            self.flow(number, FlowBeat::EndIf);
        }
        Some(Val::Who(best, Some(members.to_vec())))
    }

    /// A value kept by a name (`let p = a.head`): what keeps it, as its type
    /// has it; false if it is a number (kept as before).
    pub(super) fn assign_live(&mut self, var: &str, value: &Expr, number: usize) -> bool {
        if !self.wants_live(value) {
            return false;
        }
        let Some(val) = self.live(value, number) else { return true };
        let kind = match val {
            Val::Num(field) => {
                self.flow(number, crate::emit::set(var, operand(&field)));
                Live::Number
            }
            Val::Pt(x, y) => {
                self.flow(number, crate::emit::set(format!("{var}_x"), operand(&x)));
                self.flow(number, crate::emit::set(format!("{var}_y"), operand(&y)));
                Live::Point
            }
            // (Words kept by a name: the name now its; a word as written, kept.)
            // (What a recipe gives back, or into it: copied, not shared.)
            Val::Text(words) if self.kinds.get(&words) == Some(&Live::Text) && (var.starts_with("_return_") || words.starts_with("_return_")) => {
                self.flow(number, DataBeat::SetText { var: var.to_string(), text: format!("{{{words}}}") });
                Live::Text
            }
            Val::Text(words) if self.kinds.get(&words) == Some(&Live::Text) => {
                self.rebind(var, &words);
                return true;
            }
            Val::Text(words) => {
                self.flow(number, DataBeat::SetText { var: var.to_string(), text: words });
                Live::Text
            }
            Val::Who(who, among) => {
                self.engine(number, format!("get {var} {who} itself"));
                Live::Who(among.unwrap_or_else(|| vec![who]))
            }
            Val::Team(members, picked) => Live::Team(members, picked),
            // (The list kept by the `get` that read it: the name now its.)
            Val::List(list, _) => {
                self.rebind(var, &list);
                return true;
            }
            Val::Area(area) => {
                for side in ["x", "y", "w", "h"] {
                    self.flow(number, crate::emit::set(format!("{var}_{side}"), Value::Var(format!("{area}_{side}"))));
                }
                Live::Area
            }
            Val::Event(id) => Live::Event(id),
        };
        self.kinds.insert(var.to_string(), kind);
        true
    }

    /// The name that was to keep a value now names where it is kept already.
    fn rebind(&mut self, var: &str, kept: &str) {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(name) = scope.iter().find(|(_, held)| *held == var).map(|(name, _)| name.clone()) {
                scope.insert(name, kept.to_string());
                return;
            }
        }
    }
}

impl Lower<'_> {
    /// Whether a value is a point read on someone (`a.head`): kept by a
    /// name, or in a line's place, as a live value too.
    pub(super) fn point_path(&self, value: &Expr) -> bool {
        let Some((name, _, fields)) = path_parts(value) else { return false };
        let [field] = fields.as_slice() else { return false };
        property_of(owner_of(name), &field.text).is_some_and(|prop| kind_of(prop.ty) == Live::Point)
    }

    /// Whether a value is lowered by `live` where a line's word or a `let`'s
    /// value is.
    pub(super) fn wants_live(&self, value: &Expr) -> bool {
        match &value.kind {
            ExprKind::Binary(BinOp::Plus | BinOp::Minus | BinOp::Times | BinOp::Divide, left, right) => self.wants_live(left) || self.wants_live(right),
            ExprKind::Unary(UnOp::Minus, inner) => self.wants_live(inner),
            _ => self.is_live(value) || self.point_path(value),
        }
    }

    /// A live value in a line's place: a number, a point's two, words kept,
    /// someone (one known as it plays: the line played for whichever he is).
    pub(super) fn live_word(&mut self, value: &Expr, number: usize) -> Option<String> {
        let braced = |field: String| if field.parse::<f64>().is_ok() { field } else { format!("{{{field}}}") };
        Some(match self.live(value, number)? {
            Val::Num(field) => braced(field),
            Val::Pt(x, y) => format!("{} {}", braced(x), braced(y)),
            Val::Text(words) if self.kinds.get(&words) == Some(&Live::Text) => format!("{{{words}}}"),
            Val::Text(words) => words,
            Val::Who(who, None) => who,
            Val::Who(var, Some(among)) => {
                if among.is_empty() {
                    self.error(value.span, format!("“{}”: who it is is known as the film plays, and the scene names no one it may be", expression(value)));
                    return None;
                }
                self.switching = Some((var, among));
                SOMEONE.to_string()
            }
            other => return self.not_a(value, &other, "a number, a point, words or someone"),
        })
    }

    /// A word's line naming someone known as it plays: played for
    /// whichever of those he may be he is. None once it is written so.
    pub(super) fn switched(&mut self, number: usize, line: String) -> Option<String> {
        let Some((var, among)) = self.switching.take() else { return Some(line) };
        let tests: Vec<String> = among
            .iter()
            .map(|one| {
                let same = self.temp();
                self.engine(number, format!("same {same} {var} {one}"));
                same
            })
            .collect();
        for (at, one) in among.iter().enumerate() {
            let test = compared(&tests[at], Compare::Equal, "1");
            self.flow(number, if at == 0 { FlowBeat::If(test) } else { FlowBeat::ElseIf(test) });
            self.line_word(number, line.replace(SOMEONE, one));
        }
        self.flow(number, FlowBeat::EndIf);
        None
    }

    /// A test of live values: two compared as the same or not (words,
    /// someone), someone there or no one, a list with someone in it. None
    /// within: not one of them.
    pub(super) fn live_test(&mut self, value: &Expr, number: usize) -> Option<Option<Test>> {
        match &value.kind {
            ExprKind::Binary(op @ (BinOp::Equal | BinOp::NotEqual), left, right) if self.is_live(left) || self.is_live(right) => {
                let (a, b) = (self.live(left, number)?, self.live(right, number)?);
                let compare = if *op == BinOp::Equal { Compare::Equal } else { Compare::Unequal };
                if let (Val::Num(a), Val::Num(b)) = (&a, &b) {
                    return Some(Some(compared(a, compare, b)));
                }
                let (a, b) = (self.compared_word(a, left)?, self.compared_word(b, right)?);
                let same = self.temp();
                self.engine(number, format!("same {same} {a} {b}"));
                Some(Some(compared(&same, compare, "1")))
            }
            _ if self.is_live(value) => Some(Some(match self.live(value, number)? {
                Val::Num(field) => compared(&field, Compare::Unequal, "0"),
                Val::Who(var, Some(_)) => compared(&var, Compare::Unequal, &number_text(engine::NOBODY)),
                Val::List(var, _) => compared(&format!("{var}_count"), Compare::Greater, "0"),
                Val::Event(id) => compared(&super::events::count_var(id), Compare::Greater, "0"),
                other => return self.not_a(value, &other, "a test"),
            })),
            _ => Some(None),
        }
    }

    /// A value compared by `same`: as its word.
    fn compared_word(&mut self, val: Val, at: &Expr) -> Option<String> {
        match val {
            Val::Num(field) | Val::Text(field) | Val::Who(field, _) => Some(field),
            other => self.not_a(at, &other, "words, someone or a number"),
        }
    }

    /// `for each x in` a team (as `where` and `sorted by` pick it) or a list
    /// the stage gave: false if it is none of them (a list written).
    pub(super) fn for_each_live(&mut self, block: &Block, name: &Name, rank: Option<&Name>, list: &Expr, number: usize, end: usize) -> bool {
        if matches!(list.kind, ExprKind::List(_)) || !self.is_live(list) {
            return false;
        }
        let Some(val) = self.live(list, number) else { return true };
        match val {
            Val::Team(members, picked) => {
                let ranked = matches!(picked, Picked::Ranked(_));
                let round = self.temp();
                if ranked {
                    self.flow(number, crate::emit::set(&round, Value::Number(1.0)));
                    self.flow(number, FlowBeat::While(compared(&round, Compare::LessOrEqual, &members.len().to_string())));
                }
                for (at, member) in members.iter().enumerate() {
                    let test = match &picked {
                        Picked::All => None,
                        Picked::Where(held) => Some(compared(&held[at], Compare::Equal, "1")),
                        Picked::Ranked(ranks) => Some(compared(&ranks[at], Compare::Equal, &round)),
                    };
                    if let Some(test) = test.clone() {
                        self.flow(number, FlowBeat::If(test));
                    }
                    let kept = self.put.clone();
                    self.put.insert(name.text.clone(), member.clone());
                    if let Some(rank) = rank {
                        self.put.insert(rank.text.clone(), if ranked { round.clone() } else { (at + 1).to_string() });
                    }
                    let body = self.apart(&block.body);
                    self.out.extend(body);
                    self.put = kept;
                    if test.is_some() {
                        self.flow(end, FlowBeat::EndIf);
                    }
                }
                if ranked {
                    self.flow(end, crate::emit::calc(&round, Value::Var(round.clone()), "+", Value::Number(1.0)));
                    self.flow(end, FlowBeat::EndWhile);
                }
            }
            Val::List(var, of) => {
                let (round, each) = (self.temp(), self.temp());
                self.flow(number, crate::emit::set(&round, Value::Number(1.0)));
                self.flow(number, FlowBeat::While(compared(&round, Compare::LessOrEqual, &format!("{var}_count"))));
                self.engine(number, format!("get {each} {var} item {round}"));
                self.kinds.insert(each.clone(), of);
                let kept = self.put.clone();
                self.put.insert(name.text.clone(), each);
                if let Some(rank) = rank {
                    self.put.insert(rank.text.clone(), round.clone());
                }
                let body = self.apart(&block.body);
                self.out.extend(body);
                self.put = kept;
                self.flow(end, crate::emit::calc(&round, Value::Var(round.clone()), "+", Value::Number(1.0)));
                self.flow(end, FlowBeat::EndWhile);
            }
            other => {
                self.not_a::<()>(list, &other, "a team or a list");
            }
        }
        true
    }
}

/// Where a line names someone known as it plays (see `switched`).
const SOMEONE: &str = "\u{1}someone\u{1}";

impl Lower<'_> {
    /// Who a line is said of, first: someone kept by a name (known as it
    /// plays) as `live_word` puts him, else as written.
    pub(super) fn subject(&mut self, arg: &Arg, number: usize) -> String {
        if self.kept_who(&arg.text) {
            let value = Expr { kind: ExprKind::Name(arg.text.clone()), span: arg.span };
            return self.live_word(&value, number).unwrap_or_else(|| arg.text.clone());
        }
        self.given_word(&arg.text)
    }

    /// Whether a name holds someone known as the line plays.
    pub(super) fn kept_who(&self, name: &str) -> bool {
        let kept = self.variable(name).is_some_and(|var| matches!(self.kinds.get(&var), Some(Live::Who(_))));
        kept || self.put.get(name).is_some_and(|put| matches!(self.kinds.get(put), Some(Live::Who(_))))
    }
}

impl Lower<'_> {
    /// A field of a record kept by a name (`plan.target`, `let plan =
    /// [target: meowth]`): the name it is kept by.
    pub(super) fn record_field(&self, value: &Expr) -> Option<Expr> {
        let ExprKind::Field(base, field) = &value.kind else { return None };
        let ExprKind::Name(name) = &base.kind else { return None };
        let key = format!("{name}.{}", field.text);
        (self.variable(&key).is_some() || self.put.contains_key(&key)).then_some(Expr { kind: ExprKind::Name(key), span: value.span })
    }
}
