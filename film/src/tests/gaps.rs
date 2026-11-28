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
    let film = "scene: beach murkrow pikachu\nwait until not murkrow could_see pikachu\npikachu run to 300 200\nif murkrow near pikachu 30px\n  murkrow jump\nend\n";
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
    let named: Vec<&String> = lines.iter().filter(|fields| fields[0] == "task").filter_map(|fields| fields.iter().find(|field| field.starts_with("stroll"))).collect();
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
