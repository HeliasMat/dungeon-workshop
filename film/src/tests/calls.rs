//! A recipe called as a function (the language v3, step 6): each call its
//! own scope, what it gives back, recipes calling themselves, a call that
//! starts tasks run as a task of its own, stopped with what it started.

use super::{engine_lines, said_lines, starts};

/// The numbers set by a film's lines whose names start so.
fn set_named<'a>(lines: &'a [Vec<String>], prefix: &str) -> Vec<&'a String> {
    lines.iter().filter(|fields| fields.len() > 1 && fields[0] == "set" && fields[1].starts_with(prefix)).map(|fields| &fields[1]).collect()
}

#[test]
fn each_call_has_its_own_numbers() {
    let film = "define count_up who:pokemon\n  let n = 1\n  who: {n}\nend\nscene: beach pikachu eevee\npikachu count_up\neevee count_up\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    let own = set_named(&lines, "_n_");
    assert!(own.len() == 2 && own[0] != own[1], "{own:?}");
}

#[test]
fn a_call_gives_back_its_own_value() {
    let film = "define triple x:number -> number\n  return x * 3\nend\nscene: beach pikachu\nlet a = triple(2)\nlet b = triple(5)\npikachu: {a} {b}\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    let six = lines.iter().find(|fields| fields.len() == 3 && fields[0] == "set" && fields[2] == "6").expect("6");
    let fifteen = lines.iter().find(|fields| fields.len() == 3 && fields[0] == "set" && fields[2] == "15").expect("15");
    assert!(six[1].starts_with("_return_") && six[1] != fifteen[1], "{six:?} {fifteen:?}");
}

#[test]
fn a_recipe_calls_itself_until_its_numbers_say_stop() {
    let film =
        "define countdown who:pokemon n:number\n  if n > 0\n    who: {n}!\n    countdown who (n - 1)\n  end\nend\nscene: beach pikachu\npikachu countdown 3\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    let said: Vec<String> = said_lines(&lines).into_iter().map(|line| line[2].trim().to_string()).collect();
    assert_eq!(said, ["3!", "2!", "1!"]);
}

#[test]
fn a_recipe_calling_itself_without_end_is_told_its_chain() {
    // (Something played after it calls itself: it cannot go on in place.)
    let film = "define on_and_on who:pokemon\n  if who.x < 300\n    who walk to 10 10\n    on_and_on who\n    who jump\n  end\nend\nscene: beach pikachu\npikachu on_and_on\n";
    let (_, problems) = engine_lines(film);
    assert_eq!(problems.iter().filter(|problem| problem.contains("64 deep")).count(), 1, "{problems:?}");
    assert!(problems.iter().any(|problem| problem.contains("on_and_on ×65")), "{problems:?}");
}

#[test]
fn a_recipe_calling_itself_last_goes_on_as_the_film_plays() {
    let film = "define patrol who:pokemon\n  if who.x < 300\n    who walk to 320 200\n    patrol who\n  else\n    who jump\n  end\nend\nscene: beach pikachu\npikachu patrol\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    let again = lines.iter().filter(|fields| fields.len() == 2 && fields[1].starts_with("_again_")).count();
    assert_eq!(again, 2, "a label and its goto: {lines:?}");
}

#[test]
fn recipes_call_each_other() {
    let film = "define twice x:number -> number\n  return x * 2\nend\ndefine quadruple x:number -> number\n  let half = twice(x)\n  return twice(half)\nend\nscene: beach pikachu\nlet q = quadruple(3)\npikachu: {q}\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    assert!(lines.iter().any(|fields| starts(fields, &["set", "_q", "_return_quadruple"])), "{lines:?}");
}

#[test]
fn a_call_with_its_own_when_is_a_task_that_stops_it() {
    let film = "define lookout who:pokemon other:pokemon\n  when other near who 20px\n    who emote exclaim\n  end\n  wait 1s\nend\nscene: beach pikachu piplup\npikachu lookout piplup\npiplup walk to pikachu\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    // (The call a task, named; the when a task never ending of itself,
    // started in it: stopped at its end.)
    let call = lines.iter().position(|fields| fields[0] == "task" && fields.iter().any(|field| field.starts_with("_call"))).expect("the call's task");
    let when = lines.iter().position(|fields| fields[0] == "task" && fields.iter().any(|field| field == "endless")).expect("the when's task");
    let walk = lines.iter().position(|fields| fields[0] == "walk" || fields[0] == "walkto" || fields.iter().any(|field| field == "walk")).unwrap_or(usize::MAX);
    assert!(call < walk && when < call, "{lines:?}");
    // (The scene waits for the call before piplup walks.)
    assert!(lines.iter().any(|fields| fields[0] == "waituntil"), "{lines:?}");
}

#[test]
fn a_call_with_nothing_of_its_own_beside_stays_in_its_caller() {
    let film = "define nod_twice who:pokemon\n  who bow\n  wait 0.3s\n  who bow\nend\nscene: beach pikachu\npikachu nod_twice\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    assert!(!lines.iter().any(|fields| fields[0] == "task"), "{lines:?}");
}

#[test]
fn a_call_beside_gives_its_task_a_result() {
    let film = "define double x:number -> number\n  wait 0.5s\n  return x * 2\nend\nscene: beach pikachu\ndouble 4 & as job\nwait job\npikachu: {job.result}\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    assert!(lines.iter().any(|fields| fields.len() == 3 && fields[0] == "set" && fields[1] == "_task_job_result"), "{lines:?}");
}

#[test]
fn a_call_in_a_calculation_gives_its_values_in_turn() {
    let film = "define volley who:pokemon at *targets:pokemon -> number\n  let hit = 0\n  for each t in targets\n    who face t\n    hit = hit + 1\n  end\n  return hit\nend\nscene: beach pikachu piplup eevee\nlet n = volley(pikachu, [piplup, eevee])\npikachu: {n}\n";
    let (_, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn calls_are_written_the_same_each_time() {
    let film = "define countdown who:pokemon n:number\n  if n > 0\n    who: {n}!\n    countdown who (n - 1)\n  end\n  when who near who 1px\n    who jump\n  end\nend\nscene: beach pikachu\npikachu countdown 2\n";
    assert_eq!(engine_lines(film), engine_lines(film));
}

#[test]
fn a_team_is_typed_as_a_team() {
    for ty in ["team", "list<pokemon>"] {
        let film = format!(
            "define cheer_all who:pokemon targets:{ty}\n  for each one in targets\n    one jump\n  end\nend\nscene: beach pikachu piplup eevee\npikachu cheer_all piplup eevee\n"
        );
        let (lines, problems) = engine_lines(&film);
        assert!(problems.is_empty(), "{ty}: {problems:?}");
        assert_eq!(lines.iter().filter(|fields| fields[0] == "jump").count(), 2, "{ty}: {lines:?}");
    }
}

#[test]
fn a_task_ends_is_waited_for_and_reacted_to() {
    let film = "scene: beach pikachu piplup\npikachu walk to 300 200 & as trip\nwhen trip ends\n  piplup jump\nend\nwait until trip ends\npikachu jump\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    let waits = lines.iter().filter(|fields| fields[0] == "waituntil" && fields.iter().any(|field| field == "_task_trip_done")).count();
    assert_eq!(waits, 2, "{lines:?}");
    let (_, problems) = engine_lines("scene: beach pikachu\nwait until nothing ends\n");
    assert!(problems.iter().any(|problem| problem.contains("no task is named")), "{problems:?}");
}

#[test]
fn a_thing_made_new_has_a_name_of_its_own() {
    let film = "define two_more who:pokemon\n  let a = new grenade\n  let b = new grenade\n  who hold a\n  who throw a at 300 200\n  who hold b\n  who throw b at 320 200\nend\nscene: beach piplup\npiplup two_more\npiplup two_more\n";
    let (lines, problems) = engine_lines(film);
    assert!(problems.is_empty(), "{problems:?}");
    // (Four things drawn, one each.)
    assert_eq!(lines.iter().filter(|fields| fields[0] == "drawing").count(), 4, "{lines:?}");
}
