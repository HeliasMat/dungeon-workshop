//! Recipes: `define name a b` ... `end`, called by its name, its words in place
//! of the names given; `repeat 3` ... `end`. The film's own, and those of the
//! library (`film/recipes/`), which make many of the words of the language
//! out of simpler ones.
//!
//! What a recipe is told, in its first line:
//! - `a`: one word; `a:pokemon`, `a:thing`, `a:duration`, `a:number`, `a:place`
//!   (`x y`, `there`, someone, `front_of b`, a place's word): one of that kind,
//!   told if it is not;
//! - `*a`: those named, one or more (`for each x in *a` plays its lines
//!   for each, `for each x, rank in *a` with his rank; `a.1` the first);
//! - `turns=4`, `turns:number=4`: a word that may be left out, or given by its
//!   name in any place (`turns=6`; `_` for a space); `words...`: all the words
//!   that those after it leave (`words...=Rare_Fossil`);
//! - `off`, `to`, `against`, `via`, `on`, `with`, `in`: that very word; one
//!   that may be left out, or of a choice (`[miss]`, `right|left`), is a name
//!   too, `if miss` telling whether the call said it.
//!
//! Several recipes may have one name: the first that fits is played.
//!
//! A recipe is kept as the language wrote it, and written for each call by
//! `front::called`, with what it was given: a word given stands for itself;
//! `{a}` is the name as the game writes it (`Eevee`); `{where.x}`, `{where.y}` a
//! place's point (found as the film plays, if it is someone); `{y+34}`,
//! `{where.x-20}` a reckoning, each sign as tight as it binds; `let px = …` a
//! number of this call only; `if a` … `end` lines kept only if `a` was given
//! (`if not a`, if not). Called with `&`, a recipe is played beside
//! the film (`beside` ... `end`), and `& as wind` names it, for `wait
//! wind` and `wind.result`.
//!
//! A call is a function's (the language v3, step 6): its own numbers, its
//! own events; waited for and starting tasks of its own (`owns_tasks`: a
//! `when`, an `every`, `& as`, `on stop`…), a task of its own (`beside
//! _call<n>`, then `wait _call<n>`), so that they stop with it; else its
//! lines in its caller's. What it gives back is its own (`_return_<n>`),
//! then the recipe's (`_return_<name>`) as it ends. Recipes call each
//! other and themselves up to `DEEPEST` deep (`E-DEPTH`, the chain told).
//! Called in a calculation, `volley(a, [b, c])`, its values come in turn,
//! apart by “,” (`positional`).
//!
//! Everywhere, `there` is the last point a line was given, and `team` the last
//! team a line named: one line goes on where the one before left off.
//!
//! Each recipe a film writes or uses is checked once, alone, where it is
//! written (`checked`); a line it writes that still fails at a call says
//! which recipe line it comes from.

use std::collections::HashMap;
use std::sync::Arc;

use assets::project::Project;

use super::front::{CallOf, CallValue};
use crate::film::Film;
use crate::grammar::{self, Kind, Piece, Value as Given};
use crate::ir::{Instr, Shape};
use crate::ir::{RecipeText, told_at};
use crate::verbs::Lexicon;
use crate::verbs::{Defined, Recipe};
use crate::words::{frames_of, plain};

/// How deep a recipe may call others (itself among them): past it,
/// `E-DEPTH` with the chain of calls.
pub const DEEPEST: usize = 64;

/// The words that are words said, or that carry them: no `there` nor `team`
/// is read in them.
const SAID: [&str; 23] = [
    "message",
    "engraving",
    "popup",
    "log",
    "battlelog",
    "narrate",
    "title_card",
    "sign",
    "bubble",
    "thought",
    "shout",
    "whisper",
    "chapter",
    "place_title",
    "story",
    "notice",
    "mission_posted",
    "chorus",
    "time_skip",
    "the_end",
    "credits",
    "fail",
    "bottom_reached",
];

/// The words of the language, not recipes, that name a team, for `team`.
const TEAMS: [&str; 5] = ["arrival", "trek", "take_stairs", "fireflies", "darkness"];

type Recipes = HashMap<String, Vec<Recipe>>;

/// The library's recipes, read with that lexicon (kept by it: `Lexicon::library`).
pub(crate) fn read_library(lexicon: &'static Lexicon) -> Vec<Recipe> {
    lexicon.recipe_files().flat_map(|(from, text)| recipes_of(lexicon, text, from)).collect()
}

/// The recipes of a text (its `define` … `end`), each with the comment
/// above it as what it does.
pub fn recipes_of(lexicon: &'static Lexicon, text: &str, from: &str) -> Vec<Recipe> {
    let lines = super::front::internal(lexicon, text, 0, crate::tables::ENGLISH).lines;
    lines
        .iter()
        .filter_map(|item| match &item.shape {
            Shape::Recipe(written) => Some(recipe(lexicon, written, from)),
            _ => None,
        })
        .collect()
}

/// How far apart the numbers of the lines of each file taken in are.
pub const INCLUDED: usize = 1_000_000;

/// A line's number as the film tells it: a line of a file taken in, the
/// line that takes it in (and the file, and its own line).
pub fn told_line(included: &[(usize, String)], number: usize) -> (usize, Option<(String, usize)>) {
    match included.get((number / INCLUDED).wrapping_sub(1)).filter(|_| number >= INCLUDED) {
        Some((line, name)) => (*line, Some((name.clone(), number % INCLUDED))),
        None => (number, None),
    }
}

/// Where a film's `uses` and `include` look for a file, in turn: the
/// library's, then the project's (its `films/recipes`, its `films`), then
/// the shared library's (`library/films/recipes`, `library/films`)
/// if the project is a game's.
fn shared_folders(project: &Project) -> Vec<std::path::PathBuf> {
    let mut folders = vec![project.root().join("film/recipes"), user_recipes(project)];
    for films in project.folders("films") {
        folders.extend([films.join("recipes"), films]);
    }
    folders
}

/// Where the user's own recipes are: `library/recipes/<name>.film`, each
/// its recipes, then its `example:`.
pub fn user_recipes(project: &Project) -> std::path::PathBuf {
    project.own_recipes()
}

/// The files a film may use or take in (`uses`, `include`), by the names
/// it gives them: the library's recipes, then the project's.
pub fn shared_files(lexicon: &'static Lexicon, project: &Project) -> Vec<String> {
    let mut known: Vec<String> = lexicon.recipe_files().map(|(from, _)| from.to_string()).collect();
    for folder in shared_folders(project) {
        let Ok(files) = std::fs::read_dir(folder) else { continue };
        let mut found: Vec<String> = files.flatten().filter_map(|file| file.file_name().to_str()?.strip_suffix(".film").map(str::to_string)).collect();
        found.sort();
        known.extend(found);
    }
    let mut seen = std::collections::HashSet::new();
    known.retain(|name| seen.insert(name.clone()));
    known
}

/// Where a file a film uses is on disk (the library's recipes too).
pub fn shared_path(project: &Project, name: &str) -> Option<std::path::PathBuf> {
    let name = name.trim_end_matches(".film");
    shared_folders(project).into_iter().map(|folder| folder.join(format!("{name}.film"))).find(|path| path.is_file())
}

/// The text of a file a film uses (`uses fishing`, `include intro`): a
/// recipe of the library by its name, or a `.film` of the project's; what
/// to say if there is none.
pub fn shared_text(lexicon: &'static Lexicon, project: &Project, name: &str) -> Result<String, String> {
    let name = name.trim_end_matches(".film");
    if let Some((_, text)) = lexicon.recipe_files().find(|(from, _)| *from == name) {
        return Ok(text.to_string());
    }
    if let Some(text) = shared_path(project, name).and_then(|path| std::fs::read_to_string(path).ok()) {
        return Ok(text);
    }
    // (An optional family's library, `uses fishing`: all its files of film/recipes/fishing/.)
    let parts: Vec<&str> =
        lexicon.recipe_files().filter(|(from, _)| from.strip_prefix(name).is_some_and(|rest| rest.starts_with('/'))).map(|(_, text)| text).collect();
    if !parts.is_empty() {
        return Ok(parts.join("\n"));
    }
    // (An optional family whose words are all the language's, `uses guild`: nothing more to take in.)
    if crate::vocabulary::OPTIONAL.iter().any(|(_, library)| *library == name) {
        return Ok(String::new());
    }
    let known = shared_files(lexicon, project);
    let near = crate::check::closest(name, known.iter().map(String::as_str), 3, 0.4);
    let near = if near.is_empty() { String::new() } else { format!("; near: {}", near.join(", ")) };
    Err(format!("no file “{name}” (neither in film/recipes, library/recipes, nor library/films){near}"))
}

fn recipe(lexicon: &'static Lexicon, written: &Arc<RecipeText>, from: &str) -> Recipe {
    let form = grammar::read_recipe(&language::format::elements_text(&written.form.elements));
    let (name, doc) = (plain(&written.form.word.text), written.doc.clone());
    let file = match from {
        "film" => String::new(),
        library if lexicon.recipe_files().any(|(known, _)| known == library) => format!("film/recipes/{library}.film"),
        shared => format!("{shared}.film"),
    };
    let mut recipe = Recipe { form, text: written.clone(), name, from: from.to_string(), file, doc, told_and_doc: String::new() };
    recipe.told_and_doc = format!("`{}`: {}", recipe.shape().trim_end(), recipe.doc);
    recipe
}

/// A recipe a film can call, as told: its name, how it is called, what it
/// does, where it is (its file, its line in it).
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub name: String,
    pub shape: String,
    pub doc: String,
    pub from: String,
    pub line: usize,
    /// Said of someone first (`who:pokemon`): `pikachu bow_twice`.
    pub of_someone: bool,
    /// A recipe file of the user's library the film does not use yet: it
    /// needs `uses <from>` to be called.
    pub not_used: bool,
    /// The type of what it gives back (`-> point`), as written.
    pub returns: Option<String>,
}

/// The recipes a film has to call: its own (`define`, from its text),
/// those of the files it uses (`uses`), the library's, then those of the
/// user's recipe files it does not use yet (`not_used`).
pub fn recipes_for(lexicon: &'static Lexicon, project: &Project, text: &str) -> Vec<Told> {
    let told = |recipe: &Recipe, from: &str| Told {
        name: recipe.name.clone(),
        shape: recipe.shape().trim_end().to_string(),
        doc: recipe.doc.clone(),
        from: from.to_string(),
        line: recipe.text.number,
        of_someone: recipe.said_of_someone(),
        not_used: false,
        returns: recipe.text.returns.clone(),
    };
    let mut all: Vec<Told> = recipes_of(lexicon, text, "film").iter().map(|recipe| told(recipe, "")).collect();
    let mut used = Vec::new();
    for line in text.lines() {
        if let ["uses" | "include", name] = line.split_whitespace().collect::<Vec<_>>().as_slice()
            && let Ok(shared) = shared_text(lexicon, project, name)
        {
            used.push(name.trim_end_matches(".film").to_string());
            all.extend(recipes_of(lexicon, &shared, name).iter().map(|recipe| told(recipe, name)));
        }
    }
    all.extend(lexicon.library().iter().filter(|recipe| !crate::verbs::internal(&recipe.name)).map(|recipe| told(recipe, &recipe.from)));
    for (name, shared) in own_recipe_files(project) {
        if used.contains(&name)
            || all.iter().any(|known| known.from.is_empty() && recipes_of(lexicon, &shared, &name).iter().any(|recipe| recipe.name == known.name))
        {
            continue;
        }
        all.extend(recipes_of(lexicon, &shared, &name).iter().map(|recipe| Told { not_used: true, ..told(recipe, &name) }));
    }
    all
}

/// The user's recipe file that defines that word, if one does: its name, its text.
pub fn own_recipe_file_of(project: &Project, word: &str) -> Option<(String, String)> {
    let defined = |text: &str| text.lines().any(|line| line.split_whitespace().take(2).eq(["define", word]));
    own_recipe_files(project).into_iter().find(|(_, text)| defined(text))
}

/// The user's recipe files (`library/recipes/`), by name, with their text.
pub fn own_recipe_files(project: &Project) -> Vec<(String, String)> {
    let Ok(files) = std::fs::read_dir(user_recipes(project)) else { return Vec::new() };
    let mut found: Vec<(String, String)> = files
        .flatten()
        .filter_map(|file| {
            let name = file.file_name().to_str()?.strip_suffix(".film")?.to_string();
            Some((name, std::fs::read_to_string(file.path()).ok()?))
        })
        .collect();
    found.sort();
    found
}

/// A recipe of one of the user's files, as listed (the Home's My Recipes,
/// the Script's menu): its name, how a film calls it (`who bow_twice`), what
/// it does, its line in the file (from 1).
#[derive(Clone, Debug, PartialEq)]
pub struct OwnRecipe {
    pub name: String,
    pub call: String,
    pub doc: String,
    pub line: usize,
}

/// The user's recipe files (`library/recipes/`), each with its path and
/// the recipes it defines, by name.
pub fn own_recipe_list(lexicon: &'static Lexicon, project: &Project) -> Vec<(String, std::path::PathBuf, Vec<OwnRecipe>)> {
    let folder = user_recipes(project);
    own_recipe_files(project)
        .into_iter()
        .map(|(name, text)| {
            let recipes = recipes_of(lexicon, &text, &name)
                .iter()
                .map(|recipe| OwnRecipe {
                    name: recipe.name.clone(),
                    call: call_form(&recipe.name, &recipe.form),
                    doc: recipe.doc.clone(),
                    line: recipe.text.number,
                })
                .collect();
            let path = folder.join(format!("{name}.film"));
            (name, path, recipes)
        })
        .collect()
}

/// How a film calls a recipe, its names in place: `who bow_twice`,
/// `who1 combat_enerve who2`, `[turns]` one that may be left out.
pub fn call_form(name: &str, form: &[Piece]) -> String {
    fn said(piece: &Piece) -> String {
        match piece {
            Piece::One { name, default: None, .. } => name.clone(),
            Piece::One { name, .. } | Piece::Words { name, default: Some(_), .. } => format!("[{name}]"),
            Piece::Team(name) => format!("*{name}"),
            Piece::Words { name, .. } => format!("{name}..."),
            Piece::Choice(words) => words.join("|"),
            Piece::Maybe(inner) => format!("[{}]", inner.iter().map(said).collect::<Vec<_>>().join(" ")),
        }
    }
    let mut words: Vec<String> = form.iter().map(said).collect();
    let at = usize::from(grammar::performer_first(form) && !words.is_empty());
    words.insert(at, name.to_string());
    words.join(" ")
}

/// A line with `there` and `team` put for what they stand for, and noted
/// (`check --all` tells it: a line moved may change what they stand for).
fn shortened(film: &mut Film, number: usize, words: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let before = at.checked_sub(1).map(|at| plain(&words[at]));
        match (plain(word).as_str(), film.last_spot) {
            // (`out of there` is not a point.)
            ("there", Some((x, y))) if at > 0 && !matches!(before.as_deref(), Some("of" | "from")) => {
                out.extend([x.to_string(), y.to_string()]);
                film.note(number, format!("“there”: {x} {y}, the last point said"));
            }
            ("team", _) if at > 0 && !film.last_team.is_empty() => {
                out.extend(film.last_team.iter().cloned());
                film.note(number, format!("“team”: {}, the last team named", film.last_team.join(" ")));
            }
            _ => out.push(word.to_string()),
        }
    }
    out
}

/// What a line leaves for the next: its last point.
fn remembered(film: &mut Film, words: &[String]) {
    let numbers: Vec<Option<i32>> = words.iter().map(|word| word.trim_end_matches(',').parse().ok()).collect();
    if let Some(pair) = numbers.windows(2).rev().find_map(|pair| pair[0].zip(pair[1])) {
        film.last_spot = Some(pair);
    }
}

/// The team a line of a word of the language names, if it is one of those
/// that name a team.
fn named_team(film: &mut Film, words: &[String]) {
    if !TEAMS.contains(&plain(&words[0]).as_str()) {
        return;
    }
    let first = words[1..].iter().take_while(|word| word.parse::<i32>().is_ok()).count();
    let team: Vec<String> = words[1 + first..].iter().map(|word| plain(word)).take_while(|word| film.actor(word).is_some()).collect();
    if team.len() > 1 {
        film.last_team = team;
    }
}

/// What a recipe is given, if the words fit it (by the one reader,
/// `grammar`): each name, its words, a time as frames (`90f`); else why not.
fn given(film: &mut Film, recipe: &Recipe, said: &[String]) -> Result<Vec<Given>, String> {
    let mut bound = grammar::bind(film, &recipe.form, said)?.values;
    for value in bound.iter_mut().filter(|value| value.kind == Kind::Time) {
        if let Some(frames) = value.words.first().and_then(|word| frames_of(word)) {
            value.words = vec![format!("{frames}f")];
        }
    }
    Ok(bound)
}

/// A recipe's lines, written for this call with what it was given (by
/// `front`, from what the language wrote); what is wrong in them told on
/// the line that calls it.
fn cooked(film: &mut Film, recipe: &Recipe, given: &[Given], number: usize) -> (usize, Vec<Instr>) {
    film.recipe_calls += 1;
    // (As the game writes them, only those the recipe says so: `{who}`.)
    let written = &recipe.text.text[recipe.text.span.start..recipe.text.span.end];
    let values = given
        .iter()
        .map(|one| {
            let said = written.contains(&format!("{{{}}}", one.name));
            CallValue { name: one.name.clone(), words: one.words.clone(), shown: if said { shown(film, &one.words) } else { one.words.join(" ") } }
        })
        .collect();
    let call = CallOf { id: film.recipe_calls, number, values, file: recipe.file.clone(), apart: false };
    let read = super::front::called(film.lexicon, &recipe.text, call, &film.tables.language);
    let source = language::Source::new(&recipe.text.text);
    for (_, wrong) in read.diagnostics.into_iter().filter(|(_, wrong)| wrong.severity == language::Severity::Error) {
        let at = told_at(&recipe.file, source.position(wrong.bytes().start).line);
        film.wrong(number, format!("in the recipe “{}” ({at}): {}", recipe.name, wrong.message));
    }
    (film.recipe_calls, read.lines)
}

/// Words a recipe is given, as the game writes them in words said: someone
/// by his name (`Eevee`), a team as one says it (`Eevee, Pikachu and
/// Piplup`), other words as they are.
fn shown(film: &mut Film, words: &[String]) -> String {
    let named: Vec<bool> = words.iter().map(|word| film.actor(word).is_some()).collect();
    let names: Vec<String> = words.iter().zip(&named).map(|(word, named)| if *named { film.called(word) } else { word.clone() }).collect();
    match names.as_slice() {
        [before @ .., last] if named.iter().all(|named| *named) && !before.is_empty() => format!("{} and {last}", before.join(", ")),
        _ => names.join(" "),
    }
}

/// `... & as wind` at the end of a line: the name, the line without it.
fn named_beside(words: &mut Vec<String>) -> Option<String> {
    let long = words.len();
    if long >= 3 && words[long - 3] == "&" && plain(&words[long - 2]) == "as" {
        let name = words.pop();
        words.pop();
        words.pop();
        return name;
    }
    None
}

/// A line of the film as the next one reads it: `there` and `team` put for
/// what they stand for in a word's words, an engine's fields and the lines
/// an anchor or a fight's moment holds (never in words said); what it
/// leaves for the next (its last point, the team it names). The line as it
/// was where nothing is put in it.
fn read_on(film: &mut Film, instr: &Instr) -> Instr {
    match &instr.shape {
        Shape::Word { verb, words, wait } if !said_word(verb, &word_line(instr, verb, words, *wait)) => {
            let line = word_line(instr, verb, words, *wait);
            let written = shortened(film, instr.number, &line);
            named_team(film, &written);
            remembered(film, &written);
            if written == line { instr.clone() } else { as_word(instr, written) }
        }
        Shape::Engine(fields) => {
            let written = shortened(film, instr.number, fields);
            remembered(film, &written);
            if written == *fields {
                instr.clone()
            } else {
                Instr { shape: Shape::Engine(written.clone()), text: format!("> {}", written.join(" ")), span: None, ..instr.clone() }
            }
        }
        Shape::Arrives { who, then } => {
            let who = shortened(film, instr.number, &[vec!["when".to_string()], who.clone()].concat())[1..].to_vec();
            let then = then.as_ref().map(|then| Box::new(read_on(film, then)));
            let shape = Shape::Arrives { who, then };
            if shape == instr.shape { instr.clone() } else { Instr { shape, span: None, ..instr.clone() } }
        }
        Shape::AtMark { name, after, then } => {
            let then = then.as_ref().map(|then| Box::new(read_on(film, then)));
            let shape = Shape::AtMark { name: name.clone(), after: *after, then };
            if shape == instr.shape { instr.clone() } else { Instr { shape, span: None, ..instr.clone() } }
        }
        Shape::WhenLife { who, left, lines } => {
            let lines: Vec<Instr> = lines.iter().map(|line| read_on(film, line)).collect();
            let shape = Shape::WhenLife { who: who.clone(), left: *left, lines };
            if shape == instr.shape { instr.clone() } else { Instr { shape, span: None, ..instr.clone() } }
        }
        _ => instr.clone(),
    }
}

/// Whether a word's line is words said (`???: La la la...`), or a word
/// that carries them: no `there` nor `team` is read in it.
fn said_word(verb: &str, line: &[String]) -> bool {
    SAID.contains(&verb) || line.iter().take(3).any(|word| word.ends_with(':'))
}

/// A word's line as its words: the word as written, its words, `&` if the
/// film goes on meanwhile.
fn word_line(instr: &Instr, verb: &str, words: &[String], wait: bool) -> Vec<String> {
    let first = instr.text.split_whitespace().next().filter(|first| plain(first) == verb).unwrap_or(verb).to_string();
    let mut line: Vec<String> = std::iter::once(first).chain(words.iter().cloned()).collect();
    if !wait {
        line.push("&".to_string());
    }
    line
}

/// A word's line made again from its words (`&` at the end: beside the film).
fn as_word(instr: &Instr, mut written: Vec<String>) -> Instr {
    let wait = written.last().is_none_or(|last| last != "&");
    if !wait {
        written.pop();
    }
    let mut made = Instr::word(instr.number, &written[0], &written[1..], wait);
    // (Still the line as written, if it reads the same.)
    made.span = instr.span.filter(|_| made.text == instr.text);
    made
}

/// The most times `repeat` plays its lines, and the most lines a film
/// becomes once its recipes and repeats are played out: past them, a
/// mistake (`repeat 2147483647`) is told, not attempted.
const MOST_REPEATS: usize = 1000;
const MOST_LINES: usize = 200_000;

fn play(lines: &[Instr], depth: usize, recipes: &mut Recipes, film: &mut Film, out: &mut Vec<Instr>) {
    for instr in lines.iter().filter(|instr| instr.shape != Shape::Blank) {
        play_line(instr, depth, recipes, film, out);
    }
}

/// One line played: a recipe defined, a block, a word of the film's, or a
/// recipe called.
fn play_line(instr: &Instr, depth: usize, recipes: &mut Recipes, film: &mut Film, out: &mut Vec<Instr>) {
    let number = instr.number;
    if let Shape::Recipe(written) = &instr.shape {
        define(written, recipes, film);
        return;
    }
    if let Some(inner) = &instr.inner {
        play_block(instr, inner, depth, recipes, film, out);
        return;
    }
    // (`floe = prinplup`: known as someone from here on, for the recipes
    // that ask for someone, `floe shoulder bazooka`; the scenes give it again.)
    if let Shape::Naming { name, species } = &instr.shape
        && let Some(code) = film.actor(species)
    {
        film.give_name(plain(name), code);
    }
    let Shape::Word { verb, words, wait } = &instr.shape else {
        out.push(read_on(film, instr));
        return;
    };
    // (Who first, a recipe of a file taken in, `krabby reunion piplup`:
    // read as its word first, as the language's own are.)
    let swapped: (String, Vec<String>);
    let (verb, words) = match words.first() {
        Some(second)
            if !recipes.contains_key(verb.as_str())
                && film.actor(verb).is_some()
                && recipes.get(&plain(second)).is_some_and(|known| known.iter().any(Recipe::said_of_someone)) =>
        {
            swapped = (plain(second), std::iter::once(verb.clone()).chain(words[1..].iter().cloned()).collect());
            (&swapped.0, &swapped.1)
        }
        _ => (verb, words),
    };
    // (`for ds`: what the film is written for, told once it is read.)
    if verb == "for" && words.first().is_some_and(|word| word == "ds") {
        film.for_ds = Some(crate::ds::Mode { boot: words.len() == 1, line: number });
        return;
    }
    if let ("uses" | "include", [name]) = (verb.as_str(), words.as_slice()) {
        take_in(instr, verb, name, depth, recipes, film, out);
        return;
    }
    play_word(instr, verb, words, *wait, depth, recipes, film, out);
}

/// `define …`: the film's own recipe, from here on, checked once with the
/// others; one of a file taken in, told of that file.
fn define(written: &Arc<RecipeText>, recipes: &mut Recipes, film: &mut Film) {
    let mut recipe = recipe(film.lexicon, written, "film");
    if let (_, Some((name, _))) = told_line(&film.included, written.number) {
        recipe.file = format!("{name}.film");
    }
    if !film.defined.iter().any(|known| Arc::ptr_eq(&known.recipe.text, written)) {
        film.defined.push(Defined { recipe: recipe.clone(), uses: None });
    }
    recipes.entry(recipe.name.clone()).or_default().insert(0, recipe);
}

/// A block's line: `repeat`'s lines played so many times, a track's keys
/// kept as they are, another block's lines played in it.
fn play_block(instr: &Instr, inner: &[Instr], depth: usize, recipes: &mut Recipes, film: &mut Film, out: &mut Vec<Instr>) {
    let number = instr.number;
    match instr.verb() {
        Some("repeat") => {
            let count: usize = instr.words().first().and_then(|count| count.parse().ok()).unwrap_or(1);
            if count > MOST_REPEATS {
                film.wrong(number, format!("“{}”: {count} times, at most {MOST_REPEATS}", instr.text));
                return;
            }
            for _ in 0..count {
                play(inner, depth + 1, recipes, film, out);
                if out.len() > MOST_LINES {
                    film.wrong(number, format!("“{}”: the film would be more than {MOST_LINES} lines", instr.text));
                    break;
                }
            }
        }
        // (A track's keys: lines of their own, no recipe's.)
        Some("keys") => {
            let mut block = read_on(film, instr);
            block.inner = Some(inner.to_vec());
            out.push(block);
        }
        // (Another block: its opening read on (`there`, `team`), its
        // lines played in it.)
        _ => {
            let mut block = read_on(film, instr);
            let mut held = Vec::new();
            let directed = instr.verb() == Some("fight") && instr.words().first().is_some_and(|word| word == "directed");
            for line in inner.iter().filter(|line| line.shape != Shape::Blank) {
                match directed.then(|| own_move(line, depth, recipes, film)).flatten() {
                    Some(made) => held.push(made),
                    None => play_line(line, depth, recipes, film, &mut held),
                }
            }
            block.inner = Some(held);
            out.push(block);
        }
    }
}

/// The longest name of a move a directed fight's turn can give in words
/// (`Egg Grenade Toss`).
const OWN_MOVE_WORDS: usize = 3;

/// A turn of a directed fight whose move is a recipe, not one of the game's
/// (`piplup Grenade zubat -40`, the recipe `grenade_move who target`): its line
/// kept for the fight, the move written `own:Grenade`, the recipe played
/// for who and its first target (or who alone) held in it, to be shown in
/// place of the move.
fn own_move(line: &Instr, depth: usize, recipes: &mut Recipes, film: &mut Film) -> Option<Instr> {
    let Shape::Word { verb: who, words, .. } = &line.shape else {
        return None;
    };
    film.actor(who)?;
    let recipe_of = |size: usize| plain(&format!("{}_move", words[..size].join("_")));
    let size = (1..=OWN_MOVE_WORDS.min(words.len())).rev().find(|size| {
        recipes.get(&recipe_of(*size)).is_some_and(|known| known.iter().any(Recipe::said_of_someone))
            && !film.tables.moves.contains_key(&plain(&words[..*size].concat()))
    })?;
    let name = recipe_of(size);
    let target = words.get(size).filter(|word| film.actor(word).is_some());
    let mut called = vec![who.clone()];
    called.extend(target.cloned());
    let known = recipes.get(&name).cloned().unwrap_or_default();
    let fits = |film: &mut Film, said: &[String]| known.iter().any(|recipe| given(film, recipe, said).is_ok());
    if !fits(film, &called) {
        called.truncate(1);
    }
    let call = Instr { span: None, ..Instr::word(line.number, &name, &called, true) };
    let mut shown = Vec::new();
    play_word(&call, &name, &called, true, depth + 1, recipes, film, &mut shown);
    let mut turn = vec![format!("own:{}", words[..size].join("_"))];
    turn.extend(words[size..].iter().cloned());
    let shape = Shape::Word { verb: who.clone(), words: turn, wait: true };
    Some(Instr { shape, inner: Some(shown), ..line.clone() })
}

/// `uses fishing`: the recipes of a file; `include intro`: all its lines,
/// here, as if written on this one.
fn take_in(instr: &Instr, verb: &str, name: &str, depth: usize, recipes: &mut Recipes, film: &mut Film, out: &mut Vec<Instr>) {
    let number = instr.number;
    match shared_text(film.lexicon, &film.tables.project.clone(), name) {
        Err(told) => film.wrong(number, told),
        Ok(_) if depth > 8 => film.wrong(number, format!("“{}”: files that include each other without end", instr.text)),
        Ok(text) if verb == "uses" => {
            film.uses.push(plain(name));
            for recipe in recipes_of(film.lexicon, &text, name) {
                if !film.defined.iter().any(|known| known.recipe.file == recipe.file && known.recipe.text.number == recipe.text.number) {
                    film.defined.push(Defined { recipe: recipe.clone(), uses: Some(number) });
                }
                recipes.entry(recipe.name.clone()).or_default().insert(0, recipe);
            }
        }
        Ok(text) => {
            // (Its lines by their own numbers, in a range of their own: what
            // is wrong in them is told of the file and its line.)
            film.included.push((number, name.to_string()));
            let base = INCLUDED * film.included.len();
            let lines = read(film, crate::lines::without_example(&text), base);
            play(&lines, depth + 1, recipes, film, out);
        }
    }
}

/// A word's line: kept as it is, or the recipe of that word that fits
/// played in its place.
fn play_word(instr: &Instr, verb: &String, words: &[String], wait: bool, depth: usize, recipes: &mut Recipes, film: &mut Film, out: &mut Vec<Instr>) {
    let number = instr.number;
    // (Words said, kept as they are; a recipe of that word still plays them.)
    let line = word_line(instr, verb, words, wait);
    let said = said_word(verb, &line);
    // (A call too deep: told once, with its chain; nothing more is unfolded
    // past it, so that calls that branch do not go on and on.)
    if recipes.contains_key(verb) && film.call_chain.len() >= DEEPEST {
        if !film.too_deep {
            let chain = chain_told(&film.call_chain, verb);
            let message = format!(
                "“{}”: recipes called more than {DEEPEST} deep ({chain}); a recipe that calls itself stops on a value known before the film plays (a number it is given: “if n > 0”)",
                instr.text
            );
            film.wrong_coded(number, crate::codes::DEPTH, message);
            film.too_deep = true;
        }
        return;
    }
    let known = recipes.get(verb).cloned();
    if said && !recipes.contains_key(verb) {
        out.push(instr.clone());
        return;
    }
    let mut written = if said { line.clone() } else { shortened(film, number, &line) };
    let name = named_beside(&mut written);
    let meanwhile = name.is_some() || written.last().is_some_and(|last| last == "&");
    let Some(known) = known else {
        named_team(film, &written);
        remembered(film, &written);
        let made = if written == line { instr.clone() } else { as_word(instr, written) };
        if name.is_some() {
            out.push(beside_block(number, &name, vec![made]));
        } else {
            out.push(made);
        }
        return;
    };
    if written.last().is_some_and(|last| last == "&") {
        written.pop();
    }
    let mut why = Vec::new();
    let mut fits = None;
    for recipe in &known {
        let said = match positional(&recipe.form, &written[1..]) {
            Ok(said) => said,
            Err(reason) => {
                why.push(format!("“{}”: {reason}", recipe.shape()));
                continue;
            }
        };
        match given(film, recipe, &said) {
            Ok(given) => {
                written.truncate(1);
                written.extend(said);
                fits = Some((recipe.clone(), given));
                break;
            }
            Err(reason) => why.push(format!("“{}”: {reason}", recipe.shape())),
        }
    }
    match fits {
        Some((recipe, given)) => {
            let call = Called { instr, verb, line: &line, written: &written, name: &name, meanwhile };
            play_recipe(&call, &recipe, &given, depth, recipes, film, out);
        }
        // (No recipe of that name fits, but a word of the language does: the word's.)
        None if film.lexicon.is_word(verb, "") && crate::text::checked::wrong_form(film, verb, verb, &written[1..], &instr.text).is_none() => {
            out.push(if written == line { instr.clone() } else { as_word(instr, written) });
        }
        None => {
            let from = instr.from.0.as_ref().map_or(String::new(), |from| format!(" ({})", from.told()));
            film.wrong(number, format!("“{}”: {}{from}", instr.text, why.join("; ")));
        }
    }
}

/// A line that calls a recipe: as written, and as its words are once read.
struct Called<'a> {
    instr: &'a Instr,
    verb: &'a String,
    /// Its words, as written (`&` at the end if beside the film).
    line: &'a [String],
    /// Its words once shortened, its name beside the film and `&` taken off.
    written: &'a [String],
    name: &'a Option<String>,
    meanwhile: bool,
}

/// A recipe that fits its call: what the call tells the film, then its
/// lines played, beside the film with `&`.
fn play_recipe(call: &Called, recipe: &Recipe, given: &[Given], depth: usize, recipes: &mut Recipes, film: &mut Film, out: &mut Vec<Instr>) {
    let Called { instr, verb, line, written, name, meanwhile } = *call;
    let number = instr.number;
    // (A recipe called by a line of the text, as written:
    // its fields are what the recipe is given.)
    let as_in_the_text = instr.span.is_some() && written.iter().eq(line.iter().filter(|word| *word != "&"));
    // (Written the word first, said of someone: who first now, `pikachu hug piplup`.)
    let one_first = match recipe.form.first() {
        Some(Piece::Team(name)) => given.iter().find(|one| one.name == *name).is_some_and(|one| one.words.len() == 1),
        _ => recipe.said_of_someone(),
    };
    if as_in_the_text && instr.from.0.is_none() {
        crate::text::written::asks_its_library(film, number, verb);
    }
    if as_in_the_text && instr.from.0.is_none() && one_first {
        let words = film.written_words(instr);
        crate::text::written::told_who_first(film, number, &words, verb);
    }
    if let Some(bound) = as_in_the_text.then(|| grammar::bind(film, &recipe.form, &written[1..]).ok()).flatten() {
        let read = crate::film::ReadAs { word: verb.clone(), group: "recipe", values: bound.values };
        film.read_as.entry(number).or_insert(read);
    }
    // (Its places given in two numbers, to be told if they have a name.)
    for one in given.iter().filter(|one| one.kind == Kind::Place) {
        if let [x, y] = one.words.as_slice()
            && let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>())
        {
            film.points_said.entry(number).or_default().push((x as i32, y as i32));
        }
    }
    // (A recipe of a team: those it is called with, all.)
    if recipe.of_a_team() {
        let named: Vec<String> = written[1..].iter().map(|word| plain(word)).take_while(|word| film.actor(word).is_some()).collect();
        if named.len() > 1 {
            film.last_team = named;
        }
    }
    let (id, mut lines) = cooked(film, recipe, given, number);
    // (What it gives back, its call's own: the recipe's, read by the line
    // that called it, and its task's, `& as t` read by `t.result`.)
    if gives_back(&recipe.text.body) {
        // (As its type keeps it: a point its two numbers, words as words.)
        let sides: &[&str] = match recipe.text.returns.as_deref().map(|ty| ty.trim_end_matches('?')) {
            Some("point" | "vector") => &["_x", "_y"],
            Some("text" | "face" | "word") => &[],
            _ => &[""],
        };
        let task = name.as_ref().filter(|_| meanwhile).map(|name| engine::task_var(&plain(name), "result"));
        for into in std::iter::once(format!("_return_{}", recipe.name)).chain(task) {
            if sides.is_empty() {
                lines.push(Instr::beat(number, engine::Beat::Data(engine::DataBeat::SetText { var: into, text: format!("{{_return_{id}}}") })));
                continue;
            }
            for side in sides {
                lines.push(Instr::beat(number, crate::emit::set(format!("{into}{side}"), engine::Value::Var(format!("_return_{id}{side}")))));
            }
        }
    }
    again_in_place(&mut lines, &recipe.name, &written[1..], id, number);
    film.call_chain.push(recipe.name.clone());
    // (With `&`: all of it beside the film, a block of its own. Waited for
    // and starting tasks of its own (a `when`, an `every`, a line `& as`,
    // `on stop`): a task too, waited for, so that what it started stops
    // with it. Else its lines in the caller's, no one able to tell.)
    let owned = owns_tasks(&recipe.text.body, recipes);
    if meanwhile {
        let mut held = Vec::new();
        play(&lines, depth + 1, recipes, film, &mut held);
        out.push(beside_block(number, name, held));
    } else if owned {
        let mut held = Vec::new();
        play(&lines, depth + 1, recipes, film, &mut held);
        let task = crate::text::front::call_task(id, &recipe.name);
        out.push(beside_block(number, &Some(task.clone()), held));
        out.push(Instr::word(number, "wait", &[task], true));
    } else {
        play(&lines, depth + 1, recipes, film, out);
    }
    film.call_chain.pop();
}

/// A recipe calling itself last with the very words it was given
/// (`patrol who` at the end of `patrol`): played again from its start, as
/// the film plays, not written once more, so that it goes on for as long
/// as what is tested as it plays says (`if who.x < 300`).
fn again_in_place(lines: &mut Vec<Instr>, name: &str, given: &[String], id: usize, number: usize) {
    let itself = |line: &Instr| match &line.shape {
        Shape::Word { verb, words, wait: true } if verb == name => words.as_slice() == given,
        Shape::Word { verb, words, wait: true } if words.first().is_some_and(|word| plain(word) == name) => {
            words.len() == given.len() && given.first() == Some(verb) && words[1..] == given[1..]
        }
        _ => false,
    };
    let again = format!("_again_{id}");
    let mut found = false;
    for at in 0..lines.len() {
        if itself(&lines[at]) && last_of(&lines[at + 1..]) {
            lines[at] = Instr { from: lines[at].from.clone(), ..Instr::beat(lines[at].number, crate::emit::goto(again.clone())) };
            found = true;
        }
    }
    if found {
        lines.insert(0, Instr::beat(number, crate::emit::label(again)));
    }
}

/// Whether nothing plays after a line but the ends of its `if`s (a way
/// not taken is gone past), its call's end and what it gives back.
fn last_of(after: &[Instr]) -> bool {
    let mut skipping = 0;
    for line in after {
        let Shape::Beat(engine::Beat::Flow(flow)) = &line.shape else {
            match &line.shape {
                Shape::Blank => continue,
                Shape::Beat(engine::Beat::Data(engine::DataBeat::Set { var, .. })) if var.starts_with("_return_") => continue,
                _ if skipping > 0 => continue,
                _ => return false,
            }
        };
        match flow {
            engine::FlowBeat::If(_) if skipping > 0 => skipping += 1,
            engine::FlowBeat::ElseIf(_) | engine::FlowBeat::Else if skipping == 0 => skipping = 1,
            engine::FlowBeat::EndIf if skipping > 0 => skipping -= 1,
            engine::FlowBeat::EndIf => {}
            engine::FlowBeat::Label(label) if label.starts_with("_returned_") => {}
            _ if skipping > 0 => {}
            _ => return false,
        }
    }
    true
}

/// A recipe's words as a line gives them: as they are, or, called in a
/// calculation with its values in turn (`volley(floe, [a, b])`, its values
/// apart by “,”), each given its name in the order of the recipe's form,
/// its very words put in (`floe at a b`).
pub(crate) fn positional(form: &[Piece], said: &[String]) -> Result<Vec<String>, String> {
    if !said.iter().any(|word| word == ",") {
        return Ok(said.to_vec());
    }
    let values: Vec<&[String]> = said.split(|word| word == ",").collect();
    let names = grammar::names_of(form);
    if values.len() > names.len() {
        return Err(format!("{} values given, it takes {} ({})", values.len(), names.len(), names.join(", ")));
    }
    let given: Vec<(&str, &[String])> = names.iter().map(String::as_str).zip(values).collect();
    grammar::write(form, &given).ok_or_else(|| format!("its values in turn are {}", names.join(", ")))
}

/// The chain of calls told: each recipe once in a row, with how many
/// times (`countdown ×64 → shout`).
fn chain_told(chain: &[String], next: &str) -> String {
    let mut runs: Vec<(&str, usize)> = Vec::new();
    for name in chain.iter().map(String::as_str).chain(std::iter::once(next)) {
        match runs.last_mut() {
            Some((last, times)) if *last == name => *times += 1,
            _ => runs.push((name, 1)),
        }
    }
    runs.iter().map(|(name, times)| if *times > 1 { format!("{name} ×{times}") } else { name.to_string() }).collect::<Vec<_>>().join(" → ")
}

/// Whether a recipe's lines give a value back (`return x`), wherever.
fn gives_back(stmts: &[language::ast::Stmt]) -> bool {
    use language::ast::{Kind as Line, Opening};
    stmts.iter().any(|stmt| match &stmt.kind {
        Line::Return(Some(_)) => true,
        Line::Block(block) if !matches!(block.opening, Opening::Recipe(_)) => gives_back(&block.body) || block.parts.iter().any(|part| gives_back(&part.body)),
        _ => false,
    })
}

/// Whether a recipe's lines start tasks of their own, which must stop
/// with the call: a block beside (`when`, `whenever`, `every`, `after`,
/// `at`, `race`, `track`, `on stop`, `beside`, `do … end &`), a line `&
/// as name`, a recipe called `&`, a line `until` or `within`.
fn owns_tasks(stmts: &[language::ast::Stmt], recipes: &Recipes) -> bool {
    use language::ast::{Kind as Line, Opening};
    stmts.iter().any(|stmt| {
        let beside = match (&stmt.beside, &stmt.kind) {
            (Some(beside), _) if beside.named.is_some() => true,
            (Some(_), Line::Call(call)) => {
                recipes.contains_key(&plain(&call.word.text)) || call.args.first().is_some_and(|arg| recipes.contains_key(&plain(&arg.text)))
            }
            (Some(_), Line::Said(_)) => false,
            (Some(_), _) => true,
            (None, _) => false,
        };
        beside
            || match &stmt.kind {
                Line::Until { .. } | Line::Within { .. } => true,
                Line::Block(block) => match &block.opening {
                    Opening::Recipe(_) => false,
                    Opening::Beside
                    | Opening::Race
                    | Opening::Track(_)
                    | Opening::Whenever(_)
                    | Opening::OnStop
                    | Opening::When(_)
                    | Opening::At { .. }
                    | Opening::Every(_)
                    | Opening::After(_) => true,
                    _ => owns_tasks(&block.body, recipes) || block.parts.iter().any(|part| owns_tasks(&part.body, recipes)),
                },
                _ => false,
            }
    })
}

/// A text read by the language (`front`), its numbers from `base`: its
/// tree of lines, what is wrong told.
fn read(film: &mut Film, text: &str, base: usize) -> Vec<Instr> {
    let read = super::front::internal(film.lexicon, text, base, &film.tables.language);
    for (number, wrong) in read.diagnostics {
        if wrong.severity == language::Severity::Error {
            let fix = wrong.fixes.first().map_or(String::new(), |fix| format!(" ({})", fix.title));
            film.wrong(number, format!("{}{fix}", wrong.message));
        }
    }
    let mut lines = read.lines;
    // (The film's own text, not a file taken in: each line as written there
    // is told where it stands.)
    if base == 0 {
        own_spans(&mut lines, text);
    }
    lines
}

/// Each line of the tree written in the text as it stands, its range there
/// (a `&` at its end, said beside, the same line; written who first,
/// `pikachu walk to b`, the same line as the word first reads it).
fn own_spans(lines: &mut [Instr], text: &str) {
    let mut starts = vec![0];
    starts.extend(text.match_indices('\n').map(|(at, _)| at + 1));
    let bare = |line: &str| line.trim().trim_end_matches([' ', '&']).split_whitespace().collect::<Vec<&str>>().join(" ");
    let swapped = |line: &str| {
        let mut words: Vec<&str> = line.split_whitespace().collect();
        if words.len() > 1 {
            words.swap(0, 1);
        }
        words.join(" ")
    };
    for line in lines {
        if let Some(&start) = line.number.checked_sub(1).and_then(|at| starts.get(at)) {
            let end = text[start..].find('\n').map_or(text.len(), |length| start + length);
            let (written, read) = (bare(&text[start..end]), bare(&line.text));
            if written == read || swapped(&written) == read {
                line.span = Some(language::Span::new(start, end));
            }
        }
        if let Some(inner) = &mut line.inner {
            own_spans(inner, text);
        }
    }
}

/// One line a word makes for the language to play, the library's recipes
/// played out in it (`evolution a m133`, of `evolve`): its lines.
pub fn unfold_word(film: &mut Film, line: Instr) -> Vec<Instr> {
    let mut recipes = Recipes::new();
    for recipe in film.lexicon.library() {
        recipes.entry(recipe.name.clone()).or_default().push(recipe.clone());
    }
    let mut out = Vec::new();
    play(&[line], 0, &mut recipes, film, &mut out);
    out
}

/// The film's lines with its recipes played out, and the library's: its
/// tree of lines, each with its number; the empty and the comments left out.
pub fn unfold(text: &str, film: &mut Film) -> Vec<Instr> {
    let numbered = read(film, text, 0);
    let mut recipes = Recipes::new();
    for recipe in film.lexicon.library() {
        recipes.entry(recipe.name.clone()).or_default().push(recipe.clone());
    }
    let mut out = Vec::new();
    play(&numbered, 0, &mut recipes, film, &mut out);
    out
}

/// Lines played beside the film (`beside [name]` … `end`), named if they are.
fn beside_block(number: usize, name: &Option<String>, lines: Vec<Instr>) -> Instr {
    let named: Vec<String> = name.iter().cloned().collect();
    Instr { inner: Some(lines), ..Instr::word(number, "beside", &named, true) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recipe_is_listed_as_a_film_calls_it() {
        let call = |name: &str, form: &str| call_form(name, &grammar::read_recipe(form));
        assert_eq!(call("bow_twice", "who:pokemon"), "who bow_twice");
        assert_eq!(call("combat_enerve", "who1:pokemon who2:pokemon"), "who1 combat_enerve who2");
        assert_eq!(call("storm", "turns=4"), "storm [turns]");
        assert_eq!(call("cheer", "*all"), "*all cheer");
        assert_eq!(call("intro", ""), "intro");
    }
}
