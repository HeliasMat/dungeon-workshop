//! What the language's typing tells the tools (`types::check`): a value's
//! type, its source and whether it is live, on hover; after a `.`, the
//! properties of what is before it; a recipe's signature as it is called;
//! the time each line takes, at its end; what a play of the film found of
//! its tasks and its `when`s.

use film_core::text::front::types::{self, Timing, Ty, Typed};
use language::{Diagnostic, Source};

use super::{Spot, line_range, parsed};

/// The film's text typed.
pub(super) fn typed(text: &str) -> Typed {
    types::check(&parsed(text), &crate::LEXICON)
}

/// What a property is: its type, what it is, where its value comes from,
/// whether it changes as the film plays, whether a line reads it yet.
fn property_told(read: &str, prop: &engine::props::Readable) -> String {
    let doc = match prop.alias {
        Some(of) => format!("{} (also `{of}`)", prop.doc),
        None => prop.doc.to_string(),
    };
    format!("{read}: {}\n{doc}\nsource: {} · live: {} · in a line: {}", Ty::parse(prop.ty).written(), prop.source.said(), prop.live.said(), prop.ready.said())
}

/// What the typing says of the value at that place: a property read (its
/// type, source, life), a name given (its type), a record's field.
pub(super) fn hover(text: &str, at: Spot) -> Option<String> {
    let source = Source::new(text);
    let byte = source.byte(language::Position { line: at.line, column: at.column });
    let typed = typed(text);
    let slice = |span: language::Span| text.get(span.start..span.end).unwrap_or("").to_string();
    if let Some(prop) = typed.property_at(byte) {
        let read = typed.value_at(byte).map_or_else(|| prop.written(), |(span, _)| slice(*span));
        return Some(property_told(&read, prop));
    }
    if let Some((name, _, ty)) = typed.names.iter().find(|(_, span, ty)| span.start < span.end && span.start <= byte && byte <= span.end && *ty != Ty::Unknown)
    {
        return Some(format!("{name}: {}", ty.written()));
    }
    let (span, ty) = typed.value_at(byte)?;
    let read = slice(*span);
    // (A name or a path read: `n`, `plan.shots`; not a calculation, whose
    // words have their own help.)
    let path = !read.is_empty() && read.chars().all(|letter| letter.is_alphanumeric() || matches!(letter, '_' | '.'));
    (*ty != Ty::Unknown && path).then(|| format!("{read}: {}", ty.written()))
}

/// A recipe's form as typing read it: `way(from: pokemon, to: pokemon) ->
/// vector`, and whether it lasts.
pub(super) fn signature_of(typed: &Typed, name: &str) -> Option<(String, Vec<String>)> {
    let signature = typed.signatures.get(name)?;
    let params: Vec<String> = signature.params.iter().map(|(name, ty)| format!("{name}: {}", ty.written())).collect();
    let returns = signature.returns.as_ref().map_or(String::new(), |ty| format!(" -> {}", ty.written()));
    let timing = match signature.timing {
        Timing::Instant => "instant",
        Timing::Lasts => "lasts",
    };
    Some((format!("{name}({}){returns} ({timing})", params.join(", ")), params))
}

/// The type of a path written before a `.` (`pikachu`, `plan`, `caught`,
/// `pikachu.head`), as typing reads it there.
fn path_type(typed: &Typed, path: &str, byte: usize, scene_names: &[String]) -> Ty {
    let mut parts = path.split('.');
    let first = parts.next().unwrap_or("");
    let mut ty = match typed.name_before(first, byte) {
        Some(ty) => ty.clone(),
        None => match first {
            "camera" => Ty::Of(engine::props::Owner::Camera),
            "place" => Ty::Of(engine::props::Owner::Place),
            "music" => Ty::Of(engine::props::Owner::Music),
            _ if scene_names.iter().any(|name| name == first) || !first.is_empty() => Ty::Someone,
            _ => Ty::Unknown,
        },
    };
    for field in parts {
        let field = field.split('(').next().unwrap_or(field);
        ty = match &ty {
            Ty::Record(fields) => fields.iter().find(|(name, _)| name == field).map_or(Ty::Unknown, |(_, ty)| ty.clone()),
            _ => match ty.owner().and_then(|owner| property(owner, field, ty == Ty::Someone)) {
                Some(prop) => Ty::parse(prop.ty),
                None => Ty::Unknown,
            },
        };
    }
    ty
}

/// A property of an owner (someone's: a thing's too, when his has none).
fn property(owner: engine::props::Owner, name: &str, someone: bool) -> Option<&'static engine::props::Readable> {
    engine::props::readable(owner, name).or_else(|| someone.then(|| engine::props::readable(engine::props::Owner::Thing, name)).flatten())
}

/// After a `.`: the properties of the type of what is before it (a
/// Pokémon's, a point's, a task's `.done`…), a record's fields. None when
/// the place is not after a path and a `.`.
pub(super) fn after_dot(text: &str, at: Spot, before: &str, scene_names: &[String]) -> Option<Vec<(String, String)>> {
    let path: String =
        before.chars().rev().take_while(|letter| letter.is_alphanumeric() || matches!(letter, '_' | '.')).collect::<String>().chars().rev().collect();
    let (base, _) = path.rsplit_once('.')?;
    // (Not in a line said, `pikachu: Hello.`, but in its braces.)
    if before.contains(':') && before.matches('{').count() <= before.matches('}').count() {
        return None;
    }
    if base.is_empty() || base.starts_with(|letter: char| letter.is_ascii_digit()) {
        return None;
    }
    let byte = Source::new(text).byte(language::Position { line: at.line, column: at.column });
    let typed = typed(text);
    let ty = path_type(&typed, base, byte, scene_names);
    let offered = match &ty {
        Ty::Record(fields) => fields.iter().map(|(name, ty)| (name.clone(), format!("field: {}", ty.written()))).collect(),
        _ => match ty.owner() {
            Some(owner) => engine::props::readables(owner)
                .map(|prop| (prop.written(), format!("{}: {} — {}", owner.name(), Ty::parse(prop.ty).written(), prop.doc)))
                .collect(),
            None => Vec::new(),
        },
    };
    Some(offered)
}

/// The help on a recipe being called there: its label, its names, the one
/// being written. Written as a calculation `f(a, b)` (its `(` not closed
/// before the place), or as a word's line (`pikachu volley at x`).
pub fn signature(text: &str, at: Spot, project: &assets::project::Project) -> Option<(String, Vec<String>, usize)> {
    let source = Source::new(text);
    let line = source.line_text(at.line);
    let before: String = line.chars().take(at.column.saturating_sub(1)).collect();
    let typed = typed(text);
    let recipes = crate::recipes_for(project, text);
    let of_shape = |name: &str| -> Option<(String, Vec<String>)> {
        let recipe = recipes.iter().find(|recipe| recipe.name == name)?;
        let params: Vec<String> = recipe.shape.split_whitespace().filter(|piece| piece.contains(':') || piece.starts_with('*')).map(str::to_string).collect();
        let returns = recipe.returns.as_ref().map_or(String::new(), |ty| format!(" -> {ty}"));
        Some((format!("{}{returns}", recipe.shape), params))
    };
    // (A calculation: the `(` not yet closed, its commas at its depth.)
    let mut depth = 0_i32;
    let mut commas = 0;
    for (at_byte, letter) in before.char_indices().rev() {
        match letter {
            ')' | ']' => depth += 1,
            '[' if depth > 0 => depth -= 1,
            '(' if depth > 0 => depth -= 1,
            ',' if depth == 0 => commas += 1,
            '(' => {
                let name: String =
                    before[..at_byte].chars().rev().take_while(|letter| letter.is_alphanumeric() || *letter == '_').collect::<String>().chars().rev().collect();
                if name.is_empty() {
                    return None;
                }
                let (label, params) = signature_of(&typed, &name).or_else(|| of_shape(&name))?;
                let active = commas.min(params.len().saturating_sub(1));
                return Some((label, params, active));
            }
            _ => {}
        }
    }
    // (A word's line: its recipe, who first or not; the names given so far.)
    let words: Vec<&str> = before.split_whitespace().collect();
    let typing = !before.ends_with(char::is_whitespace);
    let (word_at, recipe) =
        words.iter().enumerate().take(2).find_map(|(rank, word)| recipes.iter().find(|recipe| recipe.name == *word).map(|recipe| (rank, recipe)))?;
    let (label, params) = signature_of(&typed, &recipe.name).map_or_else(|| of_shape(&recipe.name), Some)?;
    let shape: Vec<&str> = recipe.shape.split_whitespace().skip(1).collect();
    let mut given: Vec<&str> = words.iter().enumerate().filter(|(rank, _)| *rank != word_at).map(|(_, word)| *word).collect();
    if typing {
        given.pop();
    }
    // (The form's pieces gone through by the words given: its own words
    // matched, each name counted.)
    let (mut piece, mut named) = (0, 0);
    let plain = |piece: &str| piece.trim_matches(|letter| matches!(letter, '[' | ']')).to_string();
    for word in given {
        while piece < shape.len() && !shape[piece].contains(':') && !shape[piece].starts_with('*') && plain(shape[piece]) != word {
            piece += 1;
        }
        if piece >= shape.len() {
            break;
        }
        if shape[piece].contains(':') || shape[piece].starts_with('*') {
            named += 1;
        }
        piece += 1;
    }
    Some((label, params.clone(), named.min(params.len().saturating_sub(1))))
}

/// The time each line takes, as the plan places it without playing (`≥`:
/// at least, an event after), at its end: each film line played once.
pub fn inlay_hints(text: &str, tables: std::sync::Arc<film_core::tables::Tables>) -> Vec<(Spot, String)> {
    let written = crate::compile_with(text, tables);
    let plan = &written.plan;
    let places = plan.resolve();
    let mut by_line: std::collections::BTreeMap<usize, Vec<(i32, bool)>> = std::collections::BTreeMap::new();
    for (at, line) in plan.shown() {
        if let Some(place) = places.get(at) {
            by_line.entry(line.number).or_default().push((place.end - place.start, place.at_least));
        }
    }
    let source = Source::new(text);
    let mut hints = Vec::new();
    for (number, lengths) in by_line {
        let [(frames, at_least)] = lengths.as_slice() else { continue };
        if number == 0 || number > source.lines() || *frames <= 0 {
            continue;
        }
        let end = source.line_text(number).trim_end().chars().count() + 1;
        let seconds = (*frames as f32 / 6.0).round() / 10.0;
        hints.push((Spot { line: number, column: end }, format!(" {}{seconds}s", if *at_least { "≥" } else { "" })));
    }
    hints
}

/// What a play of the film found of its tasks and its `when`s: a task cut
/// at its scene's end while it moved someone (`R-CUT-TASK`), a `when` whose
/// event never happened (`R-NEVER`). None when the film does not play.
pub fn played(text: &str, tables: std::sync::Arc<film_core::tables::Tables>) -> Vec<Diagnostic> {
    let written = crate::compile_with(text, tables);
    if written.problems.iter().any(Diagnostic::is_error) {
        return Vec::new();
    }
    let source = Source::new(text);
    let words = &scenes::vocabulary::POKEMON;
    let events = engine::read_events(written.script().lines.into_iter().map(|(_, fields)| fields), words);
    let rehearsal = engine::rehearse(events, words);
    let never = rehearsal.never.iter().map(|line| {
        (*line, engine::SeenKind::Never, "its event never happened in its scene, as it played: its lines never played (who, how near, which way he looks?)")
    });
    let cut = rehearsal.cut.iter().map(|line| {
        (
            *line,
            engine::SeenKind::CutTask,
            "its task was cut at its scene's end while it moved someone on the screen: wait for it (wait name), or end it before the scene does",
        )
    });
    let mut told = Vec::new();
    for (line, kind, message) in never.chain(cut) {
        let Some(line) = usize::try_from(line).ok().filter(|line| (1..=source.lines()).contains(line)) else { continue };
        let at = line_range(&source, line);
        let one = Diagnostic { span: at.into(), ..Diagnostic::said(message).coded(kind.code()).as_remark() };
        told.push(one);
    }
    told
}

#[cfg(test)]
mod tests {
    use super::super::{completions, definition, hover};
    use super::*;

    const FILM: &str = "define ahead_of who:pokemon -> point\n  return who.front(20px)\nend\n\nscene: beach pikachu piplup\nlet plan = [target: piplup, shots: 3]\nlet p = ahead_of(pikachu)\nlet h = pikachu.head_x\nrace\n  wait until pikachu near piplup 30px as caught\n  wait 2s\nend\nif caught.done\n  pikachu jump\nend\nlet n = plan.shots\n";

    fn spot(text: &str, word: &str, into: usize) -> Spot {
        let byte = text.find(word).expect("written") + into;
        Source::new(text).position(byte)
    }

    #[test]
    fn hover_tells_a_value_s_type_source_and_life() {
        let project = crate::tests::project();
        let head = hover(FILM, spot(FILM, "head_x", 2), &project).expect("head_x");
        assert!(head.starts_with("pikachu.head_x: distance (px)") && head.contains("source: ROM") && head.contains("live: yes"), "{head}");
        let shots = hover(FILM, spot(FILM, "plan.shots", 7), &project).expect("the field");
        assert!(shots.starts_with("plan.shots: number"), "{shots}");
        let plan = hover(FILM, spot(FILM, "plan =", 1), &project).expect("plan");
        assert!(plan.starts_with("plan: [target: pokemon, shots: number]"), "{plan}");
        let recipe = hover(FILM, spot(FILM, "ahead_of(pikachu)", 2), &project).expect("the recipe");
        assert!(recipe.contains("-> point") && recipe.contains("ahead_of(who: pokemon) -> point (instant)"), "{recipe}");
    }

    #[test]
    fn after_a_dot_the_properties_of_its_type() {
        let project = crate::tests::project();
        let at_end = |text: &str| Spot { line: text.lines().count(), column: text.lines().last().unwrap_or("").chars().count() + 1 };
        let someone = format!("{FILM}let q = pikachu.he");
        let offered = completions(&someone, at_end(&someone), &project);
        assert!(offered.iter().any(|(word, _)| word == "head_x") && offered.iter().all(|(word, _)| word.starts_with("he")), "{offered:?}");
        let all = format!("{FILM}let q = pikachu.");
        assert!(completions(&all, at_end(&all), &project).len() >= 70);
        let task = format!("{FILM}let q = caught.");
        assert!(completions(&task, at_end(&task), &project).iter().any(|(word, _)| word == "done"));
        let record = format!("{FILM}let q = plan.");
        let fields: Vec<String> = completions(&record, at_end(&record), &project).into_iter().map(|(word, _)| word).collect();
        assert_eq!(fields, ["target", "shots"]);
        let point = format!("{FILM}let q = p.");
        assert!(completions(&point, at_end(&point), &project).iter().any(|(word, _)| word == "x"));
        let run = "scene: beach pikachu eevee\neevee run to pikachu ";
        assert!(completions(run, Spot { line: 2, column: 22 }, &project).iter().any(|(word, _)| word == "close"));
    }

    #[test]
    fn a_recipe_s_signature_as_it_is_called() {
        let project = crate::tests::project();
        let text = "define meet a:pokemon b:pokemon -> number\n  return 1\nend\nscene: beach pikachu piplup\nlet n = meet(pikachu, pi";
        let (label, params, active) = signature(text, Spot { line: 5, column: 25 }, &project).expect("the help");
        assert_eq!((label.as_str(), params.len(), active), ("meet(a: pokemon, b: pokemon) -> number (instant)", 2, 1));
        let text = "define greet who:pokemon to:pokemon\n  who face to\nend\nscene: beach pikachu piplup\npikachu greet ";
        let (_, _, active) = signature(text, Spot { line: 5, column: 15 }, &project).expect("the help");
        assert_eq!(active, 1);
    }

    #[test]
    fn a_task_read_goes_to_its_name() {
        let project = crate::tests::project();
        assert_eq!(definition(FILM, spot(FILM, "caught.done", 2), &project), Some((None, 10)));
        assert_eq!(definition(FILM, spot(FILM, "ahead_of(pikachu)", 1), &project), Some((None, 1)));
    }

    #[test]
    fn the_time_a_line_takes_is_told_at_its_end() {
        let text = "scene: beach pikachu\nwait 1s\npikachu jump\n";
        let hints = inlay_hints(text, crate::tests::tables());
        assert!(hints.iter().any(|(at, label)| at.line == 2 && label.trim() == "1s"), "{hints:?}");
    }

    #[test]
    fn a_play_tells_the_whens_that_never_happened() {
        let text = "scene: beach pikachu piplup\nwhen pikachu near piplup 2px\n  pikachu jump\nend\nwait 1s\n";
        let told = played(text, crate::tests::tables());
        assert!(told.iter().any(|one| one.code == Some("R-NEVER") && one.span.start.line == 2), "{told:?}");
    }

    /// A task cut by its scene's end as it moves someone: told on its line.
    #[test]
    fn a_play_tells_the_tasks_its_scenes_cut() {
        let text = "scene: beach pikachu piplup\nwhenever clock > 5\n  pikachu walk to 300 100 slow\nend\nwait 1s\nscene: beach pikachu\nwait 0.5s\n";
        let told = played(text, crate::tests::tables());
        assert!(told.iter().any(|one| one.code == Some("R-CUT-TASK") && one.span.start.line == 3), "{told:?}");
    }
}
