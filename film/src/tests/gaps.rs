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
