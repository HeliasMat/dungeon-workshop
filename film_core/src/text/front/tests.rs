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
    // (A vector kept: typed well, played with the values of step 4.)
    let codes = codes_of(&format!("{SCENE}let v = meowth.head - pikachu.head\nlet q = meowth.feet + v * 2\n"));
    assert!(!codes.contains(&crate::codes::TYPE) && codes.contains(&crate::codes::NOT_YET), "{codes:?}");
    let wrong = read(&format!("{SCENE}pikachu walk to 3s\n"));
    let (_, told) = wrong.diagnostics.iter().find(|(_, told)| told.code == Some(crate::codes::TYPE)).expect("told");
    assert!(told.message.contains("in 3s") && told.fixes[0].edits[0].text == "in");
    assert!(codes_of(&format!("{SCENE}if meowth.head\n  log yes\nend\n")).contains(&crate::codes::TYPE));
    assert_eq!(codes_of(&format!("{SCENE}let x = it.x\n")), [crate::codes::IT]);
    assert_eq!(codes_of(&format!("{SCENE}let near = [meowth, pikachu] where it.x < 300\n")), [crate::codes::NOT_YET]);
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
    for (text, step) in [
        ("meowth wander until meowth sees pikachu\n", "step 5"),
        ("whenever meowth near pikachu 40px\n  log near\nend\n", "step 5"),
        ("when meowth sees pikachu : log seen\n", "step 5"),
        ("let n = meowth.hp\n", "step 4"),
    ] {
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
