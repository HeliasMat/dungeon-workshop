//! The v3's typing and what of it plays today, on the bare language (the
//! text's words and the engine's: `jump` lasts, `log` is instant).

use super::*;

fn read(text: &str) -> Internal {
    internal(&crate::verbs::BARE, text, 0, "en")
}

fn codes_of(text: &str) -> Vec<&'static str> {
    read(text).diagnostics.iter().filter_map(|(_, told)| told.code).collect()
}

fn lines_of(lines: &[Instr], into: &mut Vec<String>) {
    for line in lines {
        into.push(line.text.clone());
        if let Some(inner) = &line.inner {
            lines_of(inner, into);
        }
    }
}

fn texts(text: &str) -> Vec<String> {
    let mut made = Vec::new();
    lines_of(&read(text).lines, &mut made);
    made
}

const SCENE: &str = "scene: beach meowth pikachu\n";

#[test]
fn a_property_not_known_is_told_with_the_nearest() {
    let read = read(&format!("{SCENE}let h = meowth.hed.x\n"));
    let (_, told) = read.diagnostics.iter().find(|(_, told)| told.code == Some(engine::codes::PROP_UNKNOWN)).expect("told");
    assert!(told.message.contains("a Pokémon has no “hed”") && told.message.contains("head"), "{}", told.message);
    assert_eq!(told.fixes[0].edits[0].text, "head");
    assert!(codes_of(&format!("{SCENE}let h = meowth.head.x\nlet z = camera.zoom\n")).is_empty());
}

#[test]
fn types_that_do_not_go_together_are_told() {
    assert!(codes_of(&format!("{SCENE}let p = meowth.head + pikachu.head\n")).contains(&crate::codes::TYPE));
    // (A vector kept: typed well, played.)
    let codes = codes_of(&format!("{SCENE}let v = meowth.head - pikachu.head\nlet q = meowth.feet + v * 2\n"));
    assert!(
        codes.is_empty(),
        "{:?}",
        read(&format!(
            "{SCENE}let v = meowth.head - pikachu.head
let q = meowth.feet + v * 2
"
        ))
        .diagnostics
    );
    let wrong = read(&format!("{SCENE}pikachu walk to 3s\n"));
    let (_, told) = wrong.diagnostics.iter().find(|(_, told)| told.code == Some(crate::codes::TYPE)).expect("told");
    assert!(told.message.contains("in 3s") && told.fixes[0].edits[0].text == "in");
    assert!(codes_of(&format!("{SCENE}if meowth.head\n  log yes\nend\n")).contains(&crate::codes::TYPE));
    assert_eq!(codes_of(&format!("{SCENE}let x = it.x\n")), [crate::codes::IT]);
    assert!(codes_of(&format!("{SCENE}let near = [meowth, pikachu] where it.x < 300\n")).is_empty());
}

#[test]
fn live_values_are_read_as_the_line_plays() {
    // (A point kept, worked out, in a line's place as its two numbers.)
    let made =
        texts(&format!("{SCENE}let way = meowth.direction_to(pikachu)\nlet goal = pikachu.centre + way * 70\nmeowth walk to goal\nlet l = way.length\n"));
    assert!(made.iter().any(|line| line.starts_with(">get _t") && line.ends_with("meowth direction_to pikachu")), "{made:?}");
    assert!(made.iter().any(|line| line.starts_with("walk meowth to {_goal_x} {_goal_y}")), "{made:?}");
    assert!(made.iter().any(|line| line.contains("vector length")), "{made:?}");
    // (Words compared with `same`; someone held, compared, there or not.)
    let made = texts(&format!("{SCENE}if meowth.movement = hovers\n  log floats\nend\nlet h = pikachu.holds\nif h\n  log holds\nend\n"));
    assert!(made.iter().any(|line| line.ends_with("meowth movement")), "{made:?}");
    assert!(made.iter().any(|line| line.starts_with(">same ") && line.ends_with(" hovers")), "{made:?}");
    assert!(made.iter().any(|line| line.ends_with("pikachu holds")), "{made:?}");
    // (A team: its nearest, who is played for whichever he is; `for each` through those picked.)
    let made = texts(&format!(
        "{SCENE}let squad = [meowth, pikachu]\nlet n = squad.nearest((100, 100))\nn jump 10 1s\nfor each v in squad where it.x < 300\n  log {{v.x}}\nend\n"
    ));
    assert!(made.iter().any(|line| line.contains("meowth itself")), "{made:?}");
    assert!(made.iter().filter(|line| line.starts_with("jump ") || line.starts_with("n jump") || line.contains(" jump ")).count() >= 2, "{made:?}");
    assert!(made.iter().filter(|line| line.starts_with("log ")).count() == 2, "{made:?}");
    // (A list the stage gives, gone through.)
    let made = texts(&format!("{SCENE}for each p in place.exits\n  meowth walk to p\nend\n"));
    assert!(made.iter().any(|line| line.contains("place exits")) && made.iter().any(|line| line.contains(" item ")), "{made:?}");
    let read =
        read(&format!("{SCENE}let way = meowth.direction_to(pikachu)\nlet squad = [meowth, pikachu]\nlet c = squad.count\nlet f = meowth.front(20px)\n"));
    assert!(read.diagnostics.is_empty(), "{:?}", read.diagnostics);
}

#[test]
fn recipes_are_instant_or_last_and_those_that_last_stay_out_of_calculations() {
    let text = format!(
        "define way who:pokemon -> number\n  return who.x\nend\ndefine hop who:pokemon -> number\n  jump who 10 1s\n  return 1\nend\n{SCENE}let a = way(meowth) + 1\nlet b = hop(meowth)\nlet c = hop(meowth) + 1\n"
    );
    let typed = types::check(&language::parse(&text).file, &crate::verbs::BARE);
    assert_eq!(typed.recipes.get("way"), Some(&types::Timing::Instant));
    assert_eq!(typed.recipes.get("hop"), Some(&types::Timing::Lasts));
    let codes: Vec<&str> = typed.diagnostics.iter().filter_map(|told| told.code).collect();
    assert_eq!(codes, [crate::codes::TIME_IN_EXPR], "{:?}", typed.diagnostics);
}

#[test]
fn on_stop_is_instant_events_are_known_bare_numbers_in_recipes_are_pixels() {
    assert!(codes_of(&format!("{SCENE}on stop\n  jump meowth 10 1s\nend\n")).contains(&crate::codes::STOP_TIME));
    assert!(codes_of(&format!("{SCENE}when meowth smells pikachu : log hm\n")).contains(&crate::codes::EVENT));
    let text = format!("define close a:pokemon b:pokemon\n  if distance(a, b) < 30\n    log close\n  end\nend\n{SCENE}");
    let read = read(&text);
    let (_, told) = read.diagnostics.iter().find(|(_, told)| told.code == Some(crate::codes::UNIT)).expect("told");
    assert!(told.is_remark() && told.fixes[0].edits[0].text == "px");
    assert!(!codes_of(&format!("{SCENE}if distance(meowth, pikachu) < 30\n  log close\nend\n")).contains(&crate::codes::UNIT));
}

#[test]
fn what_needs_the_steps_after_is_told_not_played_yet() {
    for (text, step) in [("meowth wander until music reaches 12s\n", "step 5"), ("let n = meowth.gender\n", "step 4")] {
        let read = read(&format!("{SCENE}{text}"));
        assert!(
            read.diagnostics.iter().any(|(_, told)| told.code == Some(crate::codes::NOT_YET) && told.message.contains(step)),
            "{text}: {:?}",
            read.diagnostics
        );
    }
}

#[test]
fn what_plays_today_is_written_for_the_engine() {
    // (`do … end &`: beside the film; `stop` of an `every`; `wait until`.)
    let made = texts(&format!("{SCENE}do\n  log a\nend & as off\nevery 2s as noise : log tick\nstop noise\nwait until meowth.x > 100\n"));
    assert!(made.iter().any(|line| line == "beside off"), "{made:?}");
    assert!(made.iter().any(|line| line == "_endless noise") && made.iter().any(|line| line == ">cancel noise"), "{made:?}");
    assert!(made.iter().any(|line| line == ">position meowth _t1 _t2") && made.iter().any(|line| line == ">break"), "{made:?}");
    // (Values read: the registry's, the flat names as they were.)
    let made = texts(&format!("{SCENE}let v = meowth.velocity.x\nlet w = meowth.weight\nlet x = meowth.x\nlet h = meowth.head.y\nlet z = camera.zoom\n"));
    for line in [">read meowth velocity", ">read meowth weight", ">position meowth", ">bodypoint meowth head", ">readview camera.zoom"] {
        assert!(made.iter().any(|made| made.starts_with(line)), "{line}: {made:?}");
    }
    // (A path with no braces in a line: the point's two numbers.)
    let made = texts(&format!("{SCENE}jump meowth.head 10 1s\n"));
    assert!(made.iter().any(|line| line.starts_with("jump {_t") && line.contains("} {_t")), "{made:?}");
    assert!(read(&format!("{SCENE}do\n  log a\nend\n")).diagnostics.is_empty());
    // (The task machine's: a race of branches named, `within`, `until`, `on stop`, a task's `.done`.)
    let race = "race\n  meowth walk to 300 200 as away\n  wait 2s\nend\nif away.done\n  log won\nend\n";
    let made = texts(&format!("{SCENE}{race}jump meowth 10 1s within 3s\nmeowth wander until meowth.x > 200\non stop\n  log tidy\nend\n"));
    for line in ["beside away", "_onstop", "log tidy"] {
        assert!(made.iter().any(|made| made == line), "{line}: {made:?}");
    }
    assert!(made.iter().any(|line| line.starts_with("_race away race")), "{made:?}");
    assert!(made.iter().any(|line| line.starts_with(">if _task_away_done")), "{made:?}");
    assert_eq!(made.iter().filter(|line| line.starts_with("_race")).count(), 3, "{made:?}");
    let read = read(&format!("{SCENE}{race}jump meowth 10 1s & as hop\nstop hop\n"));
    assert!(read.diagnostics.is_empty(), "{:?}", read.diagnostics);
}

#[test]
fn events_are_watched_from_where_they_are_written() {
    // (`when`: once, armed where it is written, its lines beside the film.)
    let made = texts(&format!("{SCENE}when meowth sees pikachu within 80px\n  log seen\nend\n"));
    assert!(made.iter().any(|line| line == ">watch 1 once sees meowth pikachu 80"), "{made:?}");
    assert!(made.iter().any(|line| line == "_endless when1") && made.iter().any(|line| line == ">waituntil _ev1 > 0"), "{made:?}");
    // (`whenever … as name`: endless, each time taken; the event read within.)
    let made = texts(&format!("{SCENE}whenever meowth near pikachu 40px as close\n  log {{close.count}}\nend\n"));
    assert!(made.iter().any(|line| line == ">watch 1 near meowth pikachu 40") && made.iter().any(|line| line == "_endless close"), "{made:?}");
    assert!(made.iter().any(|line| line == ">set _ev1 0") && made.iter().any(|line| line == "log {_ev1_count}"), "{made:?}");
    // (`until`, `or`, `any`, `wait until`: one watch each, its conditions all;
    // a state that holds already lets the line go on, `now`.)
    let made = texts(&format!("{SCENE}let squad = [meowth, pikachu]\nmeowth wander until meowth hits pikachu or after 2s\nwait until any squad strikes\n"));
    assert!(made.iter().any(|line| line == ">watch 1 now hits meowth pikachu or after 120"), "{made:?}");
    assert!(made.iter().any(|line| line == ">watch 2 now strikes meowth or strikes pikachu"), "{made:?}");
    let read = read(&format!("{SCENE}when meowth sees pikachu : log seen\nwhenever meowth near pikachu 40px\n  log near\nend\n"));
    assert!(read.diagnostics.is_empty(), "{:?}", read.diagnostics);
}

/// What the tools are told: each value's type where it is, each property
/// read as the registry has it, each name given, each recipe's form.
#[test]
fn the_typing_tells_the_tools_what_is_where() {
    let text = format!(
        "define way who:pokemon -> point\n  return who.feet\nend\n{SCENE}let h = meowth.head_x\nlet plan = [target: pikachu, shots: 3]\nlet n = plan.shots\n"
    );
    let typed = types::check(&language::parse(&text).file, &crate::verbs::BARE);
    let at = |word: &str| text.find(word).expect("written");
    let prop = typed.property_at(at("head_x")).expect("head_x");
    assert_eq!((prop.ty, prop.ready), ("distance", engine::props::Ready::Played));
    assert_eq!(typed.value_at(at("head_x")).map(|(_, ty)| ty.written()), Some("distance (px)".to_string()));
    assert_eq!(typed.name_before("plan", text.len()).map(types::Ty::written), Some("[target: pokemon, shots: number]".to_string()));
    assert_eq!(typed.value_at(at("plan.shots") + 6).map(|(_, ty)| ty.clone()), Some(types::Ty::Number));
    let way = typed.signatures.get("way").expect("way");
    assert_eq!((way.returns.clone(), way.timing), (Some(types::Ty::Point), types::Timing::Instant));
    assert_eq!(way.params[0].0, "who");
}

/// The marks a call adds to names are taken off when they are shown.
#[test]
fn a_call_s_own_names_are_shown_as_written() {
    assert_eq!(shown_name("stroll__3"), "stroll");
    assert_eq!(shown_name(&call_task(4, "pace_about")), "pace_about(…)");
    assert_eq!(shown_name("wave_1"), "wave_1");
    assert_eq!(shown_name("race_t3_2"), "a race's branch");
    assert_eq!(shown_names("wait stroll__12: no task, _call2_lookout."), "wait stroll: no task, lookout(…).");
}

#[test]
fn a_recipe_s_value_named_as_a_way_is_told() {
    // (`who face left`, its `left` the number given: told.)
    let text = format!("define patrol who:pokemon left:number\n  log left\nend\n{SCENE}");
    let read = read(&text);
    assert!(read.diagnostics.iter().any(|(_, told)| told.code == Some(crate::codes::HIDES) && told.is_remark()), "{:?}", read.diagnostics);
    assert!(!codes_of(&format!("define patrol who:pokemon x1:number\n  log x1\nend\n{SCENE}")).contains(&crate::codes::HIDES));
}
