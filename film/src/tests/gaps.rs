//! What the language v3 lacked once its steps landed: an event as a race's
//! branch, `could_see` as a value, names of a call its own, the values and
//! events still missing.

use super::engine_lines;

#[test]
fn an_event_waited_for_is_a_race_branch_named_or_not() {
    let film = "scene: beach pikachu piplup meowth\nrace\n  pikachu walk to 300 200 as away\n  wait until piplup near meowth 30px as caught\n  wait until piplup near pikachu 20px\nend\nif caught.done\n  pikachu jump\nend\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    assert!(lines.iter().any(|fields| fields[0] == "task" && fields.iter().any(|field| field == "caught")), "{lines:?}");
}

#[test]
fn a_race_of_events_plays_in_a_recipe_too() {
    let film = "define escape who:pokemon from:pokemon\n  race\n    who run to 300 200 as away\n    wait until from near who 30px as caught\n  end\n  if caught.done\n    who jump\n  end\nend\nscene: beach pikachu meowth\npikachu escape meowth\npikachu escape meowth\n";
    let (_, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn could_see_is_a_value_read_as_the_film_plays() {
    let film =
        "scene: beach murkrow pikachu\nwait until not murkrow could_see pikachu\npikachu run to 300 200\nif murkrow near pikachu 30px\n  murkrow jump\nend\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    let holds: Vec<&Vec<String>> = lines.iter().filter(|fields| fields[0] == "holds").collect();
    assert_eq!(holds.len(), 2, "{lines:?}");
    assert!(holds[0].iter().any(|field| field == "could") && holds[1][2] == "near", "{holds:?}");
    // (An event alone stays one watched.)
    let (lines, _) = engine_lines("scene: beach murkrow pikachu\nwait until murkrow sees pikachu\n");
    assert!(lines.iter().any(|fields| fields[0] == "watch"), "{lines:?}");
}

#[test]
fn each_call_names_its_own_tasks() {
    let film = "define pace_about who:pokemon\n  who walk to 300 200 & as stroll\n  wait 0.5s\n  stop stroll\n  if stroll.stopped\n    who jump\n  end\nend\nscene: beach pikachu piplup\npikachu pace_about &\npiplup pace_about &\nwait 1s\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    let named: Vec<&String> =
        lines.iter().filter(|fields| fields[0] == "task").filter_map(|fields| fields.iter().find(|field| field.starts_with("stroll"))).collect();
    assert!(named.len() == 2 && named[0] != named[1], "{lines:?}");
    let stops: Vec<&String> = lines.iter().filter(|fields| fields[0] == "cancel").map(|fields| &fields[1]).collect();
    assert!(stops.len() == 2 && stops[0] != stops[1] && named.contains(&stops[0]), "{stops:?} {named:?}");
}

#[test]
fn a_recipe_gives_back_a_point_someone_or_words() {
    let film = "define ahead_of who:pokemon -> point\n  return who.front(20px)\nend\ndefine closer a:pokemon b:pokemon -> pokemon\n  if a.x < b.x\n    return a\n  end\n  return b\nend\ndefine greeting who:pokemon -> text\n  return \"hello\"\nend\nscene: beach pikachu piplup\nlet p = ahead_of(pikachu)\npiplup walk to p\nlet c = closer(pikachu, piplup)\nc jump\nlet w = greeting(pikachu)\npikachu: {w}!\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    assert!(lines.iter().any(|fields| fields[0] == "set" && fields[1] == "_return_ahead_of_x"), "{lines:?}");
    assert!(lines.iter().any(|fields| fields[0] == "settext" && fields[1] == "_return_greeting"), "{lines:?}");
    assert!(lines.iter().any(|fields| fields[0] == "jump"), "{lines:?}");
}

#[test]
fn a_move_goes_to_a_point_known_as_the_film_plays() {
    let film = "define dash_to who:pokemon target:pokemon\n  who run to (target.x) (target.y)\n  who walk to target.front(20px)\n  let p = target.feet\n  who walk to p\n  who walk to (p.x + 10) (p.y)\nend\nscene: beach pikachu piplup\npikachu dash_to piplup\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    // (Four moves, each to two numbers found as the film plays.)
    let moves = lines.iter().filter(|fields| fields[0] == "goes" && fields.iter().any(|field| field.starts_with("{_place"))).count();
    assert_eq!(moves, 4, "{lines:?}");
}

#[test]
fn a_look_goes_to_a_point_as_a_move_does() {
    // (`face who (x) (y)`, a point kept, two numbers: as `run to` takes them.)
    let film = "scene: beach pikachu piplup\nlet p = pikachu.front(20px)\npiplup face (pikachu.x) (pikachu.y)\npiplup face p\npiplup face 300 200 slow\npiplup face pikachu\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    let looks = lines.iter().filter(|fields| fields[0] == "lookat").count();
    assert_eq!(looks, 3, "{lines:?}");
}

#[test]
fn a_race_s_branch_is_named_at_its_end() {
    let film = "scene: beach pikachu\nrace\n  do\n    pikachu walk to 300 200\n  end as away\n  wait 2s\nend\nif away.done\n  pikachu jump\nend\n";
    let (_, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn a_run_close_goes_right_up_to_someone() {
    let (lines, problems) = engine_lines("scene: beach pikachu piplup\npikachu run to piplup close\npikachu walk to piplup\n");
    assert!(problems.is_empty(), "{problems:?}");
    assert!(lines.iter().any(|fields| fields[0] == "position" && fields[2].starts_with("_close")), "{lines:?}");
    assert!(lines.iter().any(|fields| fields[0] == "approach"), "{lines:?}");
}

#[test]
fn a_recipe_named_as_a_word_is_a_remark_of_its_own() {
    let written = super::compile("define chase who:pokemon\n  who jump\nend\nscene: beach pikachu\npikachu chase\n");
    assert!(written.problems.iter().any(|problem| problem.code == Some(film_core::codes::HIDES)), "{:?}", written.problems);
}

#[test]
fn a_loop_named_t_and_a_member_s_point_given_as_numbers() {
    let film = "uses grenade\nscene: beach piplup pikachu eevee\nlet squad = [pikachu, eevee]\nfor each t in squad\n  t jump\n  let g = new grenade\n  piplup lob g at t.x t.y\nend\nfor each one in squad\n  let g = new grenade\n  piplup lob g at one.x one.y\nend\n";
    let (_, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn a_member_s_point_given_as_numbers_in_a_recipe() {
    let film = "uses grenade\ndefine volley who:pokemon targets:team\n  for each one in targets\n    let g = new grenade\n    who lob g at one.x one.y\n  end\nend\nscene: beach piplup pikachu eevee\npiplup volley pikachu eevee\n";
    let (_, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn who_one_is_and_his_life_are_read() {
    let film = "floe = prinplup\nscene: beach floe pikachu\nlet n = floe.name\nlet s = floe.species\nlet b = floe.shown\nfloe: {n} {s} {b}\nif pikachu.hp < pikachu.max_hp\n  pikachu jump\nend\nif pikachu.level = 30\n  pikachu jump\nend\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    let texts: Vec<&Vec<String>> = lines.iter().filter(|fields| fields[0] == "settext").collect();
    assert!(texts.iter().any(|fields| fields[2] == "Floe") && texts.iter().filter(|fields| fields[2] == "prinplup").count() == 2, "{texts:?}");
    let raw = super::compile(film);
    assert!(
        raw.lines.iter().any(|(_, fields)| fields.first().is_some_and(|first| first == "settext") && fields.get(2).is_some_and(|said| said == "floe")),
        "{:?}",
        raw.lines
    );
    assert!(lines.iter().any(|fields| fields[0] == "get" && fields[3] == "life"), "{lines:?}");
}

#[test]
fn a_record_is_read_and_a_thing_made_in_its_line() {
    let film = "uses grenade\nscene: beach piplup pikachu\nlet plan = [target: pikachu, shots: 2, at: (300, 200)]\nrepeat plan.shots\n  piplup lob new grenade at plan.at\nend\npiplup face plan.target\nif plan.shots > 1\n  piplup jump\nend\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    assert!(lines.iter().filter(|fields| fields[0] == "drawing").count() >= 1, "{lines:?}");
}

#[test]
fn landing_speaking_and_any_of_a_kind_are_events() {
    let film = "uses grenade\nscene: beach piplup pikachu\nwhenever any grenade goes_off as blast\n  pikachu jump\nend\nwhen pikachu lands\n  pikachu: Ow!\nend\nwhen pikachu said\n  piplup jump\nend\nwait until piplup says\npiplup lob new grenade at 300 200\npiplup lob new grenade at 320 200\npikachu jump 20 20f\npiplup: Duck!\n";
    let raw = super::compile(film);
    let wrong: Vec<_> = raw.problems.iter().filter(|problem| !problem.is_remark()).collect();
    assert!(wrong.is_empty(), "{wrong:?}");
    let watches: Vec<&Vec<String>> = raw.lines.iter().map(|(_, fields)| fields).filter(|fields| fields[0] == "watch").collect();
    assert!(watches.iter().any(|fields| fields.ends_with(&["any".to_string()])), "{watches:?}");
    assert!(
        watches.iter().any(|fields| fields.contains(&"lands".to_string())) && watches.iter().any(|fields| fields.contains(&"said".to_string())),
        "{watches:?}"
    );
    let drawn: Vec<&Vec<String>> = raw.lines.iter().map(|(_, fields)| fields).filter(|fields| fields[0] == "drawing").collect();
    let any = watches.iter().find(|fields| fields.ends_with(&["any".to_string()])).expect("any");
    assert!(drawn.iter().all(|fields| fields[1].split('.').next() == Some(any[any.len() - 2].as_str())), "{drawn:?} {any:?}");
}

#[test]
fn an_event_named_reads_where_and_who_set_it_off() {
    // (`blast.at` within its lines: the event, not only the task.)
    let film = "uses grenade\nscene: beach piplup pikachu\nlet gang = [pikachu]\nwhenever any grenade goes_off as blast\n  for each v in gang where distance(it, blast.at) < 60px\n    v jump 6 8f &\n  end\nend\npiplup lob new grenade at 300 200\n";
    let raw = super::compile(film);
    let wrong: Vec<_> = raw.problems.iter().filter(|problem| !problem.is_remark()).collect();
    assert!(wrong.is_empty(), "{wrong:?}");
    assert!(raw.lines.iter().any(|(_, fields)| fields.iter().any(|field| field.contains("_at_x"))), "{:?}", raw.lines);
}

#[test]
fn ko_is_an_event_outside_a_fight_too() {
    let film = "scene: beach pikachu piplup\nwhen piplup is ko\n  pikachu jump\nend\npiplup faint\n";
    let raw = super::compile(film);
    let wrong: Vec<_> = raw.problems.iter().filter(|problem| !problem.is_remark()).collect();
    assert!(wrong.is_empty(), "{wrong:?}");
    assert!(raw.lines.iter().any(|(_, fields)| fields[0] == "watch" && fields.contains(&"ko".to_string())), "{:?}", raw.lines);
}

#[test]
fn a_recipe_called_in_a_line_s_place_gives_its_value() {
    let film = "define halfway a:pokemon b:pokemon -> point\n  return a.feet + (b.feet - a.feet) * 0.5\nend\nscene: beach pikachu piplup\npikachu walk to halfway(pikachu, piplup)\n";
    let (_, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn a_turn_at_once_tidies_up_in_on_stop() {
    // (`face down fast` takes no time; `face down` does.)
    let typed = |line: &str| {
        let text = format!("scene: beach pikachu\ndo\n  on stop\n    {line}\n  end\n  pikachu wander\nend & as roam\nstop roam\n");
        film_core::text::front::internal(&crate::LEXICON, &text, 0, film_core::tables::ENGLISH)
            .diagnostics
            .iter()
            .filter_map(|(_, told)| told.code)
            .collect::<Vec<_>>()
    };
    assert!(!typed("pikachu face down fast").contains(&film_core::codes::STOP_TIME));
    assert!(typed("pikachu face down").contains(&film_core::codes::STOP_TIME));
}
