//! The names a recipe gives its own tasks (`& as name`, `do as name`, a
//! race's branch `… as name`, `whenever … as name`), each call's own: two
//! calls of one recipe played at once never share them. Each is written
//! `name_<call>` wherever the recipe names it (`stop name`, `wait name`,
//! `name.done`, `name ends`, `{name.result}`).

use std::collections::HashMap;

use language::ast::{ArgKind, Block, Event, Expr, ExprKind, Kind, Name, Opening, PartKind, Piece, Stmt};

/// The recipe's lines, its own tasks' names those of the call `id`.
pub(super) fn own_names(body: &[Stmt], id: usize) -> Vec<Stmt> {
    let mut names = std::collections::HashSet::new();
    super::v3::task_names(body, &mut names);
    let mut body = body.to_vec();
    if names.is_empty() {
        return body;
    }
    let renamed: HashMap<String, String> = names.into_iter().map(|name| (name.clone(), own_name(&name, id))).collect();
    stmts(&mut body, &renamed);
    body
}

/// A recipe's own task name, of the call `id` (`stroll__3`): its mark
/// `__`, then the call's number, taken off again when shown (`shown_name`).
pub(super) fn own_name(name: &str, id: usize) -> String {
    format!("{name}{OWN}{id}")
}

/// What marks a name a call's own.
const OWN: &str = "__";

/// The task a recipe's call is (`_call3_patrol`), when it starts tasks of
/// its own: shown as that call (`shown_name`).
pub fn call_task(id: usize, recipe: &str) -> String {
    format!("_call{id}_{recipe}")
}

/// A name as the film writes it, the marks a call adds taken off: a
/// recipe's own task (`stroll__3`: `stroll`), a call's task
/// (`_call3_patrol`: `patrol(…)`, the call of that recipe).
pub fn shown_name(name: &str) -> String {
    if let Some(rest) = name.strip_prefix("_call")
        && let Some((id, recipe)) = rest.split_once('_')
        && !id.is_empty()
        && id.bytes().all(|byte| byte.is_ascii_digit())
    {
        return format!("{recipe}(…)");
    }
    // (A race's branch the film does not name, `race_t3`: as such.)
    if name.strip_prefix("race_t").is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit() || byte == b'_')) {
        return "a race's branch".to_string();
    }
    match name.rsplit_once(OWN) {
        Some((own, id)) if !own.is_empty() && !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()) => own.to_string(),
        _ => name.to_string(),
    }
}

/// A text, each name in it shown as the film writes it (`shown_name`).
pub fn shown_names(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut word = String::new();
    for letter in text.chars().chain(std::iter::once(' ')) {
        if letter.is_alphanumeric() || letter == '_' {
            word.push(letter);
            continue;
        }
        if !word.is_empty() {
            out.push_str(&shown_name(&word));
            word.clear();
        }
        out.push(letter);
    }
    out.pop();
    out
}

type Names = HashMap<String, String>;

fn name(name: &mut Name, names: &Names) {
    if let Some(own) = names.get(&name.text) {
        name.text = own.clone();
    }
}

fn stmts(stmts: &mut [Stmt], names: &Names) {
    stmts.iter_mut().for_each(|one| stmt(one, names));
}

fn stmt(one: &mut Stmt, names: &Names) {
    if let Some(named) = one.beside.as_mut().and_then(|beside| beside.named.as_mut()) {
        name(named, names);
    }
    match &mut one.kind {
        Kind::Said(said) => said.pieces.iter_mut().for_each(|one| piece(one, names)),
        Kind::Call(call) => {
            // (`wait name`, `stop name`, `… as name`: the task; `{name.done}`.)
            let waits = matches!(call.word.text.as_str(), "wait" | "stop" | "cancel");
            let mut after_as = false;
            for (at, arg) in call.args.iter_mut().enumerate() {
                match &mut arg.kind {
                    ArgKind::Value(value) => expr(value, names),
                    ArgKind::Word if (waits && at == 0) || after_as => {
                        if let Some(own) = names.get(&arg.text) {
                            arg.text = own.clone();
                        }
                    }
                    _ => {}
                }
                after_as = matches!(arg.kind, ArgKind::Word) && arg.text == "as";
            }
        }
        Kind::Let { value, .. } | Kind::Set { value, .. } => expr(value, names),
        Kind::Return(Some(value)) => expr(value, names),
        Kind::Stop(stopped) => name(stopped, names),
        Kind::Until { line, event: until, named } => {
            stmt(line, names);
            event(until, names);
            if let Some(named) = named {
                name(named, names);
            }
        }
        Kind::Within { line, limit } => {
            stmt(line, names);
            expr(limit, names);
        }
        Kind::Block(inner) => block(inner, names),
        _ => {}
    }
}

fn block(block: &mut Block, names: &Names) {
    if let Some(named) = block.named.as_mut() {
        name(named, names);
    }
    match &mut block.opening {
        Opening::If(value) | Opening::While(value) | Opening::Repeat(value) | Opening::Every(value) | Opening::After(value) => expr(value, names),
        Opening::ForEach { list, .. } => expr(list, names),
        Opening::When(when) | Opening::Whenever(when) => event(when, names),
        _ => {}
    }
    stmts(&mut block.body, names);
    for part in &mut block.parts {
        match &mut part.kind {
            PartKind::ElseIf(value) => expr(value, names),
            PartKind::Option { test: Some(value), .. } => expr(value, names),
            _ => {}
        }
        stmts(&mut part.body, names);
    }
}

fn event(event: &mut Event, names: &Names) {
    match event {
        Event::Becomes(test) => expr(test, names),
        Event::Either(first, second) => {
            self::event(first, names);
            self::event(second, names);
        }
        // (`t ends`: the task.)
        Event::Happens(happening) if happening.verb.text == "ends" => name(&mut happening.who, names),
        _ => {}
    }
}

fn piece(piece: &mut Piece, names: &Names) {
    match piece {
        Piece::Value(value) => expr(value, names),
        Piece::Choose { test, then, otherwise } => {
            expr(test, names);
            then.iter_mut().chain(otherwise.iter_mut()).for_each(|one| self::piece(one, names));
        }
        _ => {}
    }
}

/// A task's name read in a calculation (`name.done`, `name.result`).
fn expr(value: &mut Expr, names: &Names) {
    match &mut value.kind {
        ExprKind::Name(named) => {
            if let Some(own) = names.get(named.as_str()) {
                *named = own.clone();
            }
        }
        ExprKind::Field(base, _) => expr(base, names),
        ExprKind::Unary(_, inner) => expr(inner, names),
        ExprKind::Binary(_, left, right) | ExprKind::Index(left, right) | ExprKind::Point(left, right) => {
            expr(left, names);
            expr(right, names);
        }
        ExprKind::Where(left, right) | ExprKind::SortedBy(left, right) | ExprKind::Nearest(left, right) => {
            expr(left, names);
            expr(right, names);
        }
        ExprKind::List(items) => items.iter_mut().for_each(|item| expr(item, names)),
        ExprKind::Call(_, args) => args.iter_mut().for_each(|arg| expr(arg, names)),
        ExprKind::Method(base, _, args) => {
            expr(base, names);
            args.iter_mut().for_each(|arg| expr(arg, names));
        }
        ExprKind::Record(fields) => fields.iter_mut().for_each(|(_, value)| expr(value, names)),
        _ => {}
    }
}
