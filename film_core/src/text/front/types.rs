//! The typing of a film's text, before anything plays (`check`): each
//! value's type inferred (a number, a distance, a duration, a point, a
//! Pokémon, a list…, the registry's types for what is read on a name,
//! `engine::props::READABLE`), each recipe told instant or lasting
//! (`Timing`), and what is wrong said where it is, its fix as edits:
//!
//! - `E-PROP-UNKNOWN`: a property no value of that type has (`meowth.hed`,
//!   the nearest given and put in);
//! - `E-TYPE`: a value of another type than the one wanted (`walk to 3s`,
//!   a point added to a point, a test that is a point);
//! - `E-TIME-IN-EXPR`: a recipe that lasts called in a calculation;
//! - `E-STOP-TIME`: a line that lasts in an `on stop`;
//! - `E-EVENT`: an event the language does not know;
//! - `E-IT`: `it` outside what goes through a list;
//! - `E-NOT-YET`: a value read and checked that a line cannot read yet;
//! - `R-UNIT`: in a recipe, a bare number where a distance is wanted.
//!
//! Only what is known for sure is told: a name the film does not bind is
//! of no type known, and nothing is said of it.

use std::collections::HashMap;

use engine::props::{Owner, Ready, nearest_readable};
use language::ast::{Arg, ArgKind, BinOp, Block, Event, Expr, ExprKind, File, Kind, Opening, PartKind, Piece, Stmt, UnOp};
use language::format::expression;
use language::{Diagnostic, Span};

use super::v3::{not_yet, owner_of, property_of};
use crate::codes;
use crate::time::WordTime;
use crate::verbs::Lexicon;

/// A value's type.
#[derive(Clone, Debug, PartialEq)]
pub enum Ty {
    Number,
    /// In pixels.
    Distance,
    Duration,
    Angle,
    Bool,
    Text,
    Point,
    Vector,
    Direction,
    Area,
    Colour,
    Face,
    /// A Pokémon, a thing, the place, a task, an event… (the registry's owners).
    Of(Owner),
    List(Box<Ty>),
    Record(Vec<(String, Ty)>),
    /// May be none.
    Maybe(Box<Ty>),
    /// Someone or something of the scene, by its name: a Pokémon or a thing.
    Someone,
    /// Not known: nothing is told of it.
    Unknown,
}

impl Ty {
    /// A type as the registry and the recipes write it (`point?`,
    /// `list<pokemon>`, `distance`); a recipe's `place` is a point.
    pub fn parse(written: &str) -> Ty {
        if let Some(inner) = written.strip_suffix('?') {
            return Ty::Maybe(Box::new(Ty::parse(inner)));
        }
        if let Some(inner) = written.strip_prefix("list<").and_then(|inner| inner.strip_suffix('>')) {
            return Ty::List(Box::new(Ty::parse(inner)));
        }
        match written {
            "number" => Ty::Number,
            "distance" | "px" => Ty::Distance,
            "duration" => Ty::Duration,
            "angle" => Ty::Angle,
            "bool" => Ty::Bool,
            "text" => Ty::Text,
            "point" | "place" => Ty::Point,
            "vector" => Ty::Vector,
            "direction" => Ty::Direction,
            "area" => Ty::Area,
            "colour" => Ty::Colour,
            "face" => Ty::Face,
            "list" => Ty::List(Box::new(Ty::Unknown)),
            "team" => Ty::Of(Owner::Team),
            other => Owner::named(other).map_or(Ty::Unknown, Ty::Of),
        }
    }

    /// As a problem says it.
    pub fn said(&self) -> String {
        match self {
            Ty::Number => "a number".to_string(),
            Ty::Distance => "a distance".to_string(),
            Ty::Duration => "a duration".to_string(),
            Ty::Angle => "an angle".to_string(),
            Ty::Bool => "a yes or no".to_string(),
            Ty::Text => "a text".to_string(),
            Ty::Point => "a point".to_string(),
            Ty::Vector => "a vector".to_string(),
            Ty::Direction => "a direction".to_string(),
            Ty::Area => "an area".to_string(),
            Ty::Colour => "a colour".to_string(),
            Ty::Face => "a face".to_string(),
            Ty::Of(owner) => owner.said().to_string(),
            Ty::List(of) => format!("a list of {}", of.said().trim_start_matches("a ").trim_start_matches("an ")),
            Ty::Record(_) => "a record".to_string(),
            Ty::Maybe(of) => format!("{} or none", of.said()),
            Ty::Someone => "someone".to_string(),
            Ty::Unknown => "a value".to_string(),
        }
    }

    /// As the language writes types (`point`, `list<pokemon>`, a record's
    /// fields), its unit after a distance (`distance (px)`).
    pub fn written(&self) -> String {
        match self {
            Ty::Number => "number".to_string(),
            Ty::Distance => "distance (px)".to_string(),
            Ty::Duration => "duration".to_string(),
            Ty::Angle => "angle".to_string(),
            Ty::Bool => "bool".to_string(),
            Ty::Text => "text".to_string(),
            Ty::Point => "point".to_string(),
            Ty::Vector => "vector".to_string(),
            Ty::Direction => "direction".to_string(),
            Ty::Area => "area".to_string(),
            Ty::Colour => "colour".to_string(),
            Ty::Face => "face".to_string(),
            Ty::Of(owner) => owner.name().to_string(),
            Ty::List(of) => format!("list<{}>", of.written()),
            Ty::Record(fields) => {
                let fields: Vec<String> = fields.iter().map(|(name, ty)| format!("{name}: {}", ty.written())).collect();
                format!("[{}]", fields.join(", "))
            }
            Ty::Maybe(of) => format!("{}?", of.written()),
            Ty::Someone => "pokemon".to_string(),
            Ty::Unknown => "?".to_string(),
        }
    }

    /// What its properties are read on.
    pub fn owner(&self) -> Option<Owner> {
        match self {
            Ty::Of(owner) => Some(*owner),
            Ty::Someone => Some(Owner::Pokemon),
            Ty::Point => Some(Owner::Point),
            Ty::Vector => Some(Owner::Vector),
            Ty::Maybe(of) => of.owner(),
            Ty::List(_) => Some(Owner::Team),
            _ => None,
        }
    }

    /// What a list of it holds, if it is one.
    fn element(&self) -> Option<Ty> {
        match self {
            Ty::List(of) => Some((**of).clone()),
            Ty::Of(Owner::Team | Owner::Crowd) => Some(Ty::Of(Owner::Pokemon)),
            Ty::Unknown => Some(Ty::Unknown),
            _ => None,
        }
    }

    fn known(&self) -> bool {
        *self != Ty::Unknown
    }

    fn numeric(&self) -> bool {
        matches!(self, Ty::Number | Ty::Distance | Ty::Duration | Ty::Angle | Ty::Bool | Ty::Unknown)
    }
}

/// Whether a recipe's lines take time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timing {
    Instant,
    Lasts,
}

/// A film's text typed: what is wrong, and each recipe's timing; for the
/// tools, what was seen where (each value's type, each property read, each
/// name given) and each recipe's form.
pub struct Typed {
    pub diagnostics: Vec<Diagnostic>,
    pub recipes: HashMap<String, Timing>,
    /// Each value of the text and its type, by its span.
    pub values: Vec<(Span, Ty)>,
    /// Each property read, by the span of its name (`head_x` in
    /// `pikachu.head_x`), as the registry has it.
    pub properties: Vec<(Span, &'static engine::props::Readable)>,
    /// Each name given (`let`, `for each`, a recipe's names), where, its type.
    pub names: Vec<(String, Span, Ty)>,
    /// Each recipe's names and their types, what it gives back.
    pub signatures: HashMap<String, Signature>,
}

/// A recipe's form as typing reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Signature {
    pub params: Vec<(String, Ty)>,
    pub returns: Option<Ty>,
    pub timing: Timing,
}

impl Typed {
    /// The smallest value of the text over that byte, and its type.
    pub fn value_at(&self, byte: usize) -> Option<&(Span, Ty)> {
        self.values.iter().filter(|(span, _)| span.start <= byte && byte <= span.end).min_by_key(|(span, _)| span.end - span.start)
    }

    /// The property read whose name is over that byte.
    pub fn property_at(&self, byte: usize) -> Option<&'static engine::props::Readable> {
        self.properties.iter().find(|(span, _)| span.start <= byte && byte <= span.end).map(|(_, prop)| *prop)
    }

    /// The type of the last name of that name given before that byte.
    pub fn name_before(&self, name: &str, byte: usize) -> Option<&Ty> {
        self.names.iter().filter(|(given, span, _)| given == name && span.start <= byte).max_by_key(|(_, span, _)| span.start).map(|(_, _, ty)| ty)
    }
}

/// A recipe of the text, as typing sees it.
struct RecipeOf {
    params: Vec<(String, Ty)>,
    returns: Option<Ty>,
    /// Its first line that lasts, if any (its span, its text).
    lasting: Option<(Span, String)>,
}

/// The events the language knows, by their verb.
const EVENTS: [&str; 17] = [
    "arrives",
    "leaves",
    "near",
    "touches",
    "hits",
    "sees",
    "could_see",
    "strikes",
    "goes_off",
    "lands",
    "says",
    "said",
    "reaches",
    "after",
    "ends",
    "becomes",
    "ko",
];

/// The calculations of the language's own, and what each gives.
fn builtin(name: &str, args: &[Ty]) -> Option<Ty> {
    Some(match name {
        "distance" => Ty::Distance,
        "random" | "min" | "max" => args.first().cloned().unwrap_or(Ty::Number),
        "abs" | "round" | "div" | "health" | "timer" | "count" => Ty::Number,
        "seen" | "chance" => Ty::Bool,
        _ => return None,
    })
}

/// Types a film's text read by the language.
pub fn check(file: &File, lexicon: &'static Lexicon) -> Typed {
    let mut checker = Checker {
        lexicon,
        recipes: HashMap::new(),
        scopes: vec![HashMap::new()],
        its: Vec::new(),
        in_recipe: false,
        wrong: Vec::new(),
        values: Vec::new(),
        properties: Vec::new(),
        names: Vec::new(),
    };
    let mut defined = Vec::new();
    gather(&file.head, &mut defined);
    file.scenes.iter().for_each(|scene| gather(&scene.body, &mut defined));
    checker.timings(&defined);
    // (The tasks named by `as name`, wherever: their `.done` is read.)
    for name in super::gathered_tasks(file) {
        // (Kept for the tools as given before any line: an empty span.)
        checker.give(&name, Span::new(0, 0), Ty::Of(Owner::Task));
    }
    for stmt in &file.head {
        checker.stmt(stmt);
    }
    for scene in &file.scenes {
        checker.scopes.push(HashMap::new());
        for arg in scene.args.iter().skip(1) {
            checker.give(&arg.text, arg.span, Ty::Someone);
        }
        checker.stmts(&scene.body);
        checker.scopes.pop();
    }
    let timing = |recipe: &RecipeOf| if recipe.lasting.is_some() { Timing::Lasts } else { Timing::Instant };
    let recipes = checker.recipes.iter().map(|(name, recipe)| (name.clone(), timing(recipe))).collect();
    let signatures = checker
        .recipes
        .iter()
        .map(|(name, recipe)| (name.clone(), Signature { params: recipe.params.clone(), returns: recipe.returns.clone(), timing: timing(recipe) }))
        .collect();
    Typed { diagnostics: checker.wrong, recipes, values: checker.values, properties: checker.properties, names: checker.names, signatures }
}

/// The recipes a text defines, wherever.
fn gather<'a>(stmts: &'a [Stmt], into: &mut Vec<&'a Block>) {
    for stmt in stmts {
        if let Kind::Block(block) = &stmt.kind {
            if matches!(block.opening, Opening::Recipe(_)) {
                into.push(block);
            }
            gather(&block.body, into);
        }
    }
}

struct Checker {
    lexicon: &'static Lexicon,
    recipes: HashMap<String, RecipeOf>,
    scopes: Vec<HashMap<String, Ty>>,
    /// What `it` is, in what goes through a list.
    its: Vec<Ty>,
    in_recipe: bool,
    wrong: Vec<Diagnostic>,
    /// What the tools are told (see `Typed`).
    values: Vec<(Span, Ty)>,
    properties: Vec<(Span, &'static engine::props::Readable)>,
    names: Vec<(String, Span, Ty)>,
}

impl Checker {
    /// A name given there: bound, and kept for the tools.
    fn give(&mut self, name: &str, span: Span, ty: Ty) {
        self.names.push((name.to_string(), span, ty.clone()));
        self.bind(name, ty);
    }

    fn bind(&mut self, name: &str, ty: Ty) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), ty);
        }
    }

    fn bound(&self, name: &str) -> Option<&Ty> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    fn told(&mut self, code: &'static str, span: Span, message: impl Into<String>) -> &mut Diagnostic {
        self.wrong.push(Diagnostic::error(code, span, message));
        self.wrong.last_mut().expect("pushed")
    }

    /// Each recipe's form and whether it lasts, worked out until none
    /// changes (a recipe calling one that lasts lasts).
    fn timings(&mut self, defined: &[&Block]) {
        for block in defined {
            let Opening::Recipe(recipe) = &block.opening else { continue };
            let mut params = Vec::new();
            params_of(&recipe.form.elements, &mut params);
            // (`define patrol who left:number right:number`: its `who face
            // left` would turn to the number given.)
            let mut named = Vec::new();
            param_names(&recipe.form.elements, &mut named);
            for name in named.into_iter().filter(|name| crate::words::WAYS.contains(&name.text.as_str())) {
                let said = format!(
                    "“{}” is a way (face {}, exit {}): a value of the recipe named so takes its place in each of its lines → name it otherwise (x1, x2)",
                    name.text, name.text, name.text
                );
                let told = Diagnostic::error(codes::HIDES, name.span, said).as_remark();
                self.wrong.push(told);
            }
            let returns = recipe.returns.as_ref().map(|ty| Ty::parse(&language::format::type_text(ty)));
            self.recipes.insert(recipe.form.word.text.clone(), RecipeOf { params, returns, lasting: None });
        }
        loop {
            let mut changed = false;
            for block in defined {
                let Opening::Recipe(recipe) = &block.opening else { continue };
                let lasting = self.lasting(&block.body);
                if let Some(known) = self.recipes.get_mut(&recipe.form.word.text)
                    && known.lasting.is_none()
                    && lasting.is_some()
                {
                    known.lasting = lasting;
                    changed = true;
                }
            }
            if !changed {
                return;
            }
        }
    }

    /// The first line of these that takes time, the film waiting for it.
    fn lasting(&self, stmts: &[Stmt]) -> Option<(Span, String)> {
        stmts.iter().find_map(|stmt| self.lasts(stmt).then(|| (stmt.span, language::format::stmt_text(stmt))).or_else(|| self.inner_lasting(stmt)))
    }

    fn inner_lasting(&self, stmt: &Stmt) -> Option<(Span, String)> {
        match &stmt.kind {
            Kind::Block(block) if stmt.beside.is_none() && !beside_block(&block.opening) => {
                self.lasting(&block.body).or_else(|| block.parts.iter().find_map(|part| self.lasting(&part.body)))
            }
            _ => None,
        }
    }

    /// Whether a line itself takes time (not its block's lines).
    fn lasts(&self, stmt: &Stmt) -> bool {
        if stmt.beside.is_some() {
            return false;
        }
        match &stmt.kind {
            Kind::Said(_) => true,
            Kind::Call(call) => self.call_lasts(call),
            Kind::Until { line, .. } | Kind::Within { line, .. } => self.lasts(line),
            Kind::Let { value, .. } | Kind::Set { value, .. } => self.called_lasting(value).is_some(),
            Kind::Block(block) => matches!(block.opening, Opening::Choice | Opening::Fight(_)),
            _ => false,
        }
    }

    /// Whether a word's line takes time: its own, a recipe's by its lines.
    ///
    /// (Only the groups' words and the text's own recipes are asked: the
    /// typing also reads the library's files, as the lexicon reads them, so
    /// it never asks the lexicon of its library. A word it does not know,
    /// a library's recipe, is taken as instant: nothing is told of it.)
    fn call_lasts(&self, call: &language::ast::Call) -> bool {
        let known = |word: &str| self.recipes.contains_key(word) || self.lexicon.time_of(word).is_some();
        let word = match call.args.first() {
            // (Who first, `pikachu walk to b`: the word is the second.)
            Some(second) if !known(&call.word.text) && known(&second.text) => second.text.as_str(),
            _ => call.word.text.as_str(),
        };
        if let Some(recipe) = self.recipes.get(word) {
            return recipe.lasting.is_some();
        }
        let said: Vec<&str> = call.args.iter().map(|arg| arg.text.as_str()).collect();
        if self.lexicon.at_once(word, &said) {
            return false;
        }
        match self.lexicon.time_of(word) {
            Some(WordTime::Instant) | None => false,
            Some(_) => true,
        }
    }

    /// A recipe that lasts, called as the whole of a value (`let n = volley(a)`).
    fn called_lasting<'e>(&self, value: &'e Expr) -> Option<&'e str> {
        match &value.kind {
            ExprKind::Call(name, _) if self.recipes.get(&name.text).is_some_and(|recipe| recipe.lasting.is_some()) => Some(name.text.as_str()),
            _ => None,
        }
    }

    fn stmts(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            self.stmt(stmt);
        }
    }

    fn stmt(&mut self, stmt: &Stmt) {
        match &stmt.kind {
            Kind::Naming { name, .. } => self.give(&name.text, name.span, Ty::Someone),
            Kind::Let { name, value, .. } => {
                let ty = self.infer(value, true);
                self.give(&name.text, name.span, ty);
            }
            Kind::Set { value, .. } => {
                self.infer(value, true);
            }
            Kind::Return(Some(value)) => {
                self.infer(value, true);
            }
            Kind::Said(said) => {
                for piece in &said.pieces {
                    self.piece(piece);
                }
            }
            Kind::Call(call) => self.call(call),
            Kind::Until { line, event, .. } => {
                self.stmt(line);
                self.event(event);
            }
            Kind::Within { line, limit } => {
                self.stmt(line);
                let ty = self.infer(limit, false);
                if ty.known() && ty != Ty::Duration {
                    self.told(codes::TYPE, limit.span, format!("“within” takes a duration (“3s”), not {}", ty.said()));
                }
            }
            Kind::Block(block) => self.block(block),
            _ => {}
        }
    }

    fn piece(&mut self, piece: &Piece) {
        match piece {
            Piece::Value(value) => {
                self.infer(value, false);
            }
            Piece::Choose { test, then, otherwise } => {
                self.infer(test, false);
                then.iter().chain(otherwise).for_each(|piece| self.piece(piece));
            }
            _ => {}
        }
    }

    fn call(&mut self, call: &language::ast::Call) {
        for (at, arg) in call.args.iter().enumerate() {
            self.arg(arg);
            // (`walk to 3s`: a time where a place is wanted.)
            if matches!(arg.kind, ArgKind::Word)
                && matches!(arg.text.as_str(), "to" | "towards")
                && let Some(Arg { kind: ArgKind::Duration(_), text, .. }) = call.args.get(at + 1)
            {
                let line = format!("{} {}", call.word.text, call.args.iter().map(|arg| arg.text.as_str()).collect::<Vec<_>>().join(" "));
                let told = Diagnostic::error(
                    codes::TYPE,
                    arg.span.to(call.args[at + 1].span),
                    format!("“{line}”: a duration where a place is wanted. Did you mean “in {text}”?"),
                )
                .fix(format!("write “in {text}”"), arg.span, "in");
                self.wrong.push(told);
            }
        }
    }

    fn arg(&mut self, arg: &Arg) {
        match &arg.kind {
            ArgKind::Value(value) => {
                self.infer(value, false);
            }
            ArgKind::Word if arg.text.contains('.') => {
                if let Some(path) = language::expr::bare_path(&arg.text, arg.span.start)
                    && let Some((name, _, fields)) = language::expr::path_parts(&path)
                    && property_of(owner_of(name), &fields[0].text).is_some()
                {
                    self.infer(&path, false);
                }
            }
            _ => {}
        }
    }

    fn block(&mut self, block: &Block) {
        self.scopes.push(HashMap::new());
        match &block.opening {
            Opening::If(test) | Opening::While(test) => self.test(test),
            Opening::Repeat(times) => {
                self.infer(times, false);
            }
            Opening::ForEach { name, rank, list } => {
                let ty = self.infer(list, false);
                let element = match ty.element() {
                    Some(element) => element,
                    None => {
                        self.told(codes::TYPE, list.span, format!("“for each” goes through a list, not {}", ty.said()));
                        Ty::Unknown
                    }
                };
                self.give(&name.text, name.span, element);
                if let Some(rank) = rank {
                    self.give(&rank.text, rank.span, Ty::Number);
                }
            }
            Opening::When(event) | Opening::Whenever(event) => {
                self.event(event);
                // (Within its lines, `as blast` is the event that set it off:
                // `blast.at`, `blast.who`, `blast.count`.)
                if let Some(name) = &block.named {
                    self.give(&name.text, name.span, Ty::Of(Owner::Event));
                }
            }
            Opening::Every(every) | Opening::After(every) => {
                self.infer(every, false);
            }
            Opening::Track(who) => self.bind(&who.text, Ty::Someone),
            Opening::Recipe(recipe) => {
                let kept = std::mem::replace(&mut self.in_recipe, true);
                if let Some(known) = self.recipes.get(&recipe.form.word.text) {
                    for (name, ty) in known.params.clone() {
                        self.bind(&name, ty);
                    }
                }
                self.stmts(&block.body);
                self.in_recipe = kept;
                self.scopes.pop();
                return;
            }
            Opening::OnStop => {
                for stmt in &block.body {
                    if self.lasts(stmt) {
                        let line = language::format::stmt_text(stmt);
                        self.told(
                            codes::STOP_TIME,
                            stmt.span,
                            format!("“on stop” is played at once: “{line}” takes time (its lines tidy up: “gone”, “stop”…)"),
                        );
                    }
                }
            }
            _ => {}
        }
        self.stmts(&block.body);
        for part in &block.parts {
            match &part.kind {
                PartKind::ElseIf(test) | PartKind::Option { test: Some(test), .. } => self.test(test),
                _ => {}
            }
            self.stmts(&part.body);
        }
        self.scopes.pop();
    }

    /// A test: a yes or no, or a number (0 is no).
    fn test(&mut self, test: &Expr) {
        let ty = self.infer(test, false);
        if matches!(ty, Ty::Point | Ty::Vector | Ty::List(_) | Ty::Record(_) | Ty::Area) {
            self.told(codes::TYPE, test.span, format!("“{}” is {}: a test is wanted (“a.x > 100”)", expression(test), ty.said()));
        }
    }

    fn event(&mut self, event: &Event) {
        match event {
            Event::Becomes(test) => self.test(test),
            Event::Either(first, second) => {
                self.event(first);
                self.event(second);
            }
            Event::Happens(happening) => {
                let verb = happening.verb.text.as_str();
                if !EVENTS.contains(&verb) {
                    let mut told = Diagnostic::error(
                        codes::EVENT,
                        happening.verb.span,
                        format!("“{verb}” is no event the language knows (“{} sees …”, “… near … 40px”…)", happening.who.text),
                    );
                    if let Some(near) = nearest_event(verb) {
                        told = told.fix(format!("write “{near}”"), happening.verb.span, near);
                    }
                    self.wrong.push(told);
                    return;
                }
                if let Some(measure) = &happening.measure {
                    let ty = self.infer(measure, false);
                    let wanted = match verb {
                        "near" | "sees" | "could_see" | "touches" | "hits" => Ty::Distance,
                        "reaches" | "after" => Ty::Duration,
                        _ => Ty::Unknown,
                    };
                    match (&wanted, &ty) {
                        (Ty::Distance, Ty::Number) => self.bare_number(measure),
                        (Ty::Unknown, _) | (_, Ty::Unknown) => {}
                        (wanted, ty) if wanted != ty => {
                            self.told(codes::TYPE, measure.span, format!("“{verb}” takes {}, not {}", wanted.said(), ty.said()));
                        }
                        _ => {}
                    }
                }
            }
            Event::Arrives(_) | Event::Leaves(_) | Event::Knocked(_) => {}
        }
    }

    /// In a recipe, a bare number where a distance is wanted: pixels, said.
    fn bare_number(&mut self, value: &Expr) {
        if self.in_recipe && matches!(value.kind, ExprKind::Number(_)) {
            let at = Span::new(value.span.end, value.span.end);
            let told =
                Diagnostic::error(codes::UNIT, value.span, format!("“{}” is taken as pixels: write its unit (“{}px”)", expression(value), expression(value)))
                    .as_remark()
                    .fix("write it in pixels", at, "px");
            self.wrong.push(told);
        }
    }

    /// A value's type (`top`: the whole of a `let`'s value, where a recipe
    /// that lasts may be called).
    fn infer(&mut self, value: &Expr, top: bool) -> Ty {
        let ty = self.inferred(value, top);
        self.values.push((value.span, ty.clone()));
        ty
    }

    fn inferred(&mut self, value: &Expr, top: bool) -> Ty {
        match &value.kind {
            ExprKind::Number(_) => Ty::Number,
            ExprKind::Duration(_) => Ty::Duration,
            ExprKind::Distance(..) => Ty::Distance,
            ExprKind::Angle(_) => Ty::Angle,
            ExprKind::Text(_) => Ty::Text,
            ExprKind::Bool(_) => Ty::Bool,
            ExprKind::Nothing => Ty::Maybe(Box::new(Ty::Unknown)),
            ExprKind::Unreadable(_) => Ty::Unknown,
            ExprKind::Name(name) if name == "it" => match self.its.last() {
                Some(it) => it.clone(),
                None => {
                    self.told(codes::IT, value.span, "“it” is each one of a list, in “where”, “sorted by” or “nearest”");
                    Ty::Unknown
                }
            },
            ExprKind::Name(name) => match self.bound(name) {
                Some(ty) => ty.clone(),
                None => match name.as_str() {
                    "camera" => Ty::Of(Owner::Camera),
                    "place" => Ty::Of(Owner::Place),
                    "music" => Ty::Of(Owner::Music),
                    _ => Ty::Unknown,
                },
            },
            ExprKind::List(items) => {
                let mut of = Ty::Unknown;
                for item in items {
                    let ty = self.infer(item, false);
                    if !of.known() {
                        of = ty;
                    }
                }
                Ty::List(Box::new(of))
            }
            ExprKind::Point(x, y) => {
                for side in [x, y] {
                    let ty = self.infer(side, false);
                    if !ty.numeric() {
                        self.told(codes::TYPE, side.span, format!("a point is two numbers, not {}", ty.said()));
                    }
                }
                Ty::Point
            }
            ExprKind::Record(fields) => Ty::Record(fields.iter().map(|(name, value)| (name.text.clone(), self.infer(value, false))).collect()),
            ExprKind::Unary(UnOp::Not, inner) => {
                self.infer(inner, false);
                Ty::Bool
            }
            ExprKind::Unary(UnOp::Minus, inner) => self.infer(inner, false),
            ExprKind::Binary(op, left, right) => {
                let (a, b) = (self.infer(left, false), self.infer(right, false));
                self.binary(*op, (left, a), (right, b), value.span)
            }
            ExprKind::Field(base, field) => {
                let ty = match &base.kind {
                    // (A name of the scene: someone, or something.)
                    ExprKind::Name(name) if name != "it" && self.bound(name).is_none() => match owner_of(name) {
                        Owner::Pokemon => Ty::Someone,
                        owner => Ty::Of(owner),
                    },
                    _ => self.infer(base, false),
                };
                self.property(value, &ty, field, None)
            }
            ExprKind::Method(base, name, args) => {
                let ty = match &base.kind {
                    ExprKind::Name(named) if named != "it" && self.bound(named).is_none() => match owner_of(named) {
                        Owner::Pokemon => Ty::Someone,
                        owner => Ty::Of(owner),
                    },
                    _ => self.infer(base, false),
                };
                for arg in args {
                    self.infer(arg, false);
                }
                self.property(value, &ty, name, Some(args.len()))
            }
            ExprKind::Index(list, index) => {
                let ty = self.infer(list, false);
                self.infer(index, false);
                ty.element().unwrap_or(Ty::Unknown)
            }
            ExprKind::Call(name, args) => {
                let given: Vec<Ty> = args.iter().map(|arg| self.infer(arg, false)).collect();
                if let Some(ty) = builtin(&name.text, &given) {
                    return ty;
                }
                let Some(recipe) = self.recipes.get(&name.text) else { return Ty::Unknown };
                let (params, returns, lasting) = (recipe.params.clone(), recipe.returns.clone(), recipe.lasting.clone());
                if let Some((_, line)) = lasting.filter(|_| !top) {
                    self.told(
                        codes::TIME_IN_EXPR,
                        value.span,
                        format!(
                            "“{}” lasts (its line “{line}” takes time): call it as a word, or alone as a value (“let x = {}”)",
                            expression(value),
                            expression(value)
                        ),
                    );
                }
                for ((param, wanted), (arg, ty)) in params.iter().zip(args.iter().zip(&given)) {
                    if wanted.known() && ty.known() && !fits(wanted, ty) {
                        self.told(codes::TYPE, arg.span, format!("“{}” gives “{param}” {}, where it takes {}", name.text, ty.said(), wanted.said()));
                    }
                }
                returns.unwrap_or(Ty::Unknown)
            }
            ExprKind::Where(list, test) | ExprKind::SortedBy(list, test) | ExprKind::Nearest(list, test) => {
                let ty = self.infer(list, false);
                let Some(element) = ty.element() else {
                    let word = match value.kind {
                        ExprKind::Where(..) => "where",
                        ExprKind::SortedBy(..) => "sorted by",
                        _ => "nearest",
                    };
                    self.told(codes::TYPE, list.span, format!("“{word}” goes through a list, not {}", ty.said()));
                    return Ty::Unknown;
                };
                let nearest = matches!(value.kind, ExprKind::Nearest(..));
                if !nearest {
                    self.its.push(element.clone());
                }
                self.infer(test, false);
                if !nearest {
                    self.its.pop();
                }
                if nearest { element } else { ty }
            }
            ExprKind::New(_) => Ty::Of(Owner::Thing),
            ExprKind::Relation(_, a, b, measure) => {
                self.infer(a, false);
                self.infer(b, false);
                if let Some(measure) = measure {
                    self.infer(measure, false);
                }
                Ty::Bool
            }
        }
    }

    /// A property read on a value of that type: its own type; what is
    /// wrong, told.
    fn property(&mut self, value: &Expr, ty: &Ty, field: &language::ast::Name, given: Option<usize>) -> Ty {
        if let Ty::Record(fields) = ty {
            return match fields.iter().find(|(name, _)| *name == field.text) {
                Some((_, ty)) => ty.clone(),
                None => {
                    let names: Vec<&str> = fields.iter().map(|(name, _)| name.as_str()).collect();
                    self.told(codes::TYPE, field.span, format!("this record has no “{}” (it has {})", field.text, names.join(", ")));
                    Ty::Unknown
                }
            };
        }
        let Some(owner) = ty.owner() else {
            if ty.known() {
                self.told(codes::TYPE, field.span, format!("“.{}” is read on a name, not on {}", field.text, ty.said()));
            }
            return Ty::Unknown;
        };
        let prop = if *ty == Ty::Someone { property_of(owner, &field.text) } else { engine::props::readable(owner, &field.text) };
        let Some(prop) = prop else {
            let near = nearest_readable(owner, &field.text);
            let mut told = Diagnostic::error(
                engine::codes::PROP_UNKNOWN,
                field.span,
                format!(
                    "“{}”: {} has no “{}”.{}",
                    expression(value),
                    owner.said(),
                    field.text,
                    near.map_or(String::new(), |near| format!(" The nearest: {near}."))
                ),
            );
            if let Some(near) = near {
                told = told.fix(format!("write “{near}”"), field.span, near);
            }
            self.wrong.push(told);
            return Ty::Unknown;
        };
        self.properties.push((field.span, prop));
        let takes = if prop.takes.is_empty() { 0 } else { prop.takes.split_whitespace().count() };
        match given {
            Some(count) if count != takes => {
                self.told(codes::TYPE, value.span, format!("“{}” takes {takes} value(s), {count} given", prop.written()));
            }
            None if takes > 0 => {
                self.told(codes::TYPE, value.span, format!("“{}” is written “{}”", field.text, prop.written()));
            }
            _ => {}
        }
        if prop.ready != Ready::Played {
            self.wrong.push(not_yet(value.span, &format!("“{}”", expression(value)), prop.ready.step().unwrap_or(4)));
        }
        Ty::parse(prop.ty)
    }

    /// What two values make together, by their types.
    fn binary(&mut self, op: BinOp, (left, a): (&Expr, Ty), (right, b): (&Expr, Ty), span: Span) -> Ty {
        use Ty::*;
        match op {
            BinOp::Or | BinOp::And => return Bool,
            BinOp::Less | BinOp::LessEq | BinOp::More | BinOp::MoreEq | BinOp::Equal | BinOp::NotEqual => {
                let ordered = !matches!(op, BinOp::Equal | BinOp::NotEqual);
                match (&a, &b) {
                    // (`distance(a, b) < 30`: a distance asked, a bare number given.)
                    (Distance, Number) if asks_distance(left) => self.bare_number(right),
                    (Number, Distance) if asks_distance(right) => self.bare_number(left),
                    (Duration, Distance) | (Distance, Duration) => {
                        self.told(codes::TYPE, span, format!("“{}” compares a duration with a distance", expression(left)));
                    }
                    (Point | Vector | List(_) | Record(_), _) | (_, Point | Vector | List(_) | Record(_)) if ordered => {
                        let (wrong, ty) = if matches!(a, Point | Vector | List(_) | Record(_)) { (left, &a) } else { (right, &b) };
                        self.told(codes::TYPE, wrong.span, format!("“{}” is {}: compare its “.x”, its “.y” or its length", expression(wrong), ty.said()));
                    }
                    _ => {}
                }
                return Bool;
            }
            _ => {}
        }
        let sum = matches!(op, BinOp::Plus | BinOp::Minus);
        let wrong = |this: &mut Self, why: String| {
            this.told(codes::TYPE, span, why);
            Unknown
        };
        match (&a, &b) {
            (Unknown, _) | (_, Unknown) => Unknown,
            (Text, _) | (_, Text) if op == BinOp::Plus => Text,
            (Number, Number) => Number,
            (Distance, Distance) if sum => Distance,
            (Distance, Distance) if op == BinOp::Divide => Number,
            // (A number with a property in pixels: pixels, as films have always written.)
            (Distance, Number) | (Number, Distance) => Distance,
            (Duration, Duration) if sum => Duration,
            (Duration, Duration) if op == BinOp::Divide => Number,
            (Duration, Number) | (Number, Duration) => Duration,
            (Angle, Angle) if sum => Angle,
            (Angle, Number) | (Number, Angle) => Angle,
            (Point, Point) if op == BinOp::Minus => Vector,
            (Point, Vector) if sum => Point,
            (Vector, Point) if op == BinOp::Plus => Point,
            (Vector, Vector) if sum => Vector,
            (Vector, Number | Distance) | (Number | Distance, Vector) if matches!(op, BinOp::Times) => Vector,
            (Vector, Number | Distance) if op == BinOp::Divide => Vector,
            (Point, Point) => wrong(self, format!("“{}”: two points are not added (a point minus a point is a vector)", expression_of(left, op, right))),
            (Point, _) | (_, Point) => wrong(
                self,
                format!("“{}”: a point moves by a vector (“p + v”), not by {}", expression_of(left, op, right), if a == Point { b.said() } else { a.said() }),
            ),
            (Duration, Distance) | (Distance, Duration) => {
                wrong(self, format!("“{}”: a duration and a distance do not add up", expression_of(left, op, right)))
            }
            _ if a.numeric() && b.numeric() => Number,
            _ => Unknown,
        }
    }
}

/// The event nearest a verb not known.
fn nearest_event(verb: &str) -> Option<&'static str> {
    let near = |own: &str| Some(language::text::distance(verb, own)).filter(|far| *far <= (own.len().max(verb.len()) / 2).max(1)).map(|far| -(far as f64));
    language::text::nearest(EVENTS, 1, near).first().copied()
}

/// Whether a value is a distance asked for itself: `distance(a, b)`, `40px`.
fn asks_distance(value: &Expr) -> bool {
    matches!(&value.kind, ExprKind::Distance(..)) || matches!(&value.kind, ExprKind::Call(name, _) if name.text == "distance")
}

fn expression_of(left: &Expr, op: BinOp, right: &Expr) -> String {
    format!("{} {} {}", expression(left), op.sign(), expression(right))
}

/// Whether a value of type `ty` goes where `wanted` is.
fn fits(wanted: &Ty, ty: &Ty) -> bool {
    match (wanted, ty) {
        (Ty::Unknown, _) | (_, Ty::Unknown) => true,
        (Ty::Maybe(inner), ty) => matches!(ty, Ty::Maybe(_)) || fits(inner, ty),
        (wanted, Ty::Maybe(inner)) => fits(wanted, inner),
        (Ty::Of(Owner::Pokemon | Owner::Thing), Ty::Someone) | (Ty::Someone, Ty::Of(Owner::Pokemon | Owner::Thing)) => true,
        (Ty::Point, Ty::Someone | Ty::Of(Owner::Pokemon | Owner::Thing)) => true,
        (Ty::Distance, Ty::Number) | (Ty::Number, Ty::Distance | Ty::Duration | Ty::Bool) => true,
        (Ty::Of(Owner::Team), Ty::List(_)) | (Ty::List(_), Ty::Of(Owner::Team | Owner::Crowd)) => true,
        (Ty::List(a), Ty::List(b)) => fits(a, b),
        (a, b) => a == b,
    }
}

/// Whether a block plays beside the film (its lines are not waited for).
fn beside_block(opening: &Opening) -> bool {
    matches!(
        opening,
        Opening::When(_)
            | Opening::Whenever(_)
            | Opening::Every(_)
            | Opening::After(_)
            | Opening::At { .. }
            | Opening::Beside
            | Opening::Track(_)
            | Opening::OnStop
            | Opening::Recipe(_)
    )
}

/// A form's names and their types, in order.
/// The names of a recipe's values, where its first line writes them.
fn param_names(elements: &[language::ast::Element], into: &mut Vec<language::ast::Name>) {
    for element in elements {
        match element {
            language::ast::Element::Param { name, .. } => into.push(name.clone()),
            language::ast::Element::Optional(inner) => param_names(inner, into),
            language::ast::Element::OneOf(runs) => runs.iter().for_each(|run| param_names(run, into)),
            language::ast::Element::Word(_) => {}
        }
    }
}

fn params_of(elements: &[language::ast::Element], into: &mut Vec<(String, Ty)>) {
    for element in elements {
        match element {
            language::ast::Element::Param { name, ty, many, .. } => {
                let ty = ty.as_ref().map_or(Ty::Unknown, |ty| Ty::parse(&language::format::type_text(ty)));
                into.push((name.text.clone(), if *many { Ty::List(Box::new(ty)) } else { ty }));
            }
            language::ast::Element::Optional(inner) => params_of(inner, into),
            language::ast::Element::OneOf(runs) => runs.iter().for_each(|run| params_of(run, into)),
            language::ast::Element::Word(_) => {}
        }
    }
}
