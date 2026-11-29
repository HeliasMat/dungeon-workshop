//! Vehicles and guns: ridden, driven, got off; a tank's cannon; a pistol
//! and a rifle (`film_moving::vehicles`, `film/recipes/vehicles.film`,
//! `film/recipes/guns.film`).

use super::{clean, played, point_of, starts};

const SCENE: &str = "scene: beach pikachu meowth\npikachu put 260 215 facing right\nmeowth put 520 220 facing left\n";

fn with(lines: &str) -> String {
    format!("{SCENE}{lines}wait 0.5s\n")
}

/// A thing of the scene ridden is his vehicle (the engine's `vehicle`, so
/// far ahead of him by its picture's length), his seat as high as its
/// picture says, his still picture held.
#[test]
fn a_thing_ridden_is_a_vehicle_under_him() {
    let lines = clean(&with("put object moto 300 215\npikachu ride moto\n"));
    assert!(lines.iter().any(|fields| starts(fields, &["vehicle", "moto", "pikachu", "4"])), "{lines:?}");
    assert!(lines.iter().any(|fields| starts(fields, &["rise", "pikachu", "10"])), "{lines:?}");
    assert!(!lines.iter().any(|fields| starts(fields, &["ride", "pikachu"])), "{lines:?}");
    let tank = clean(&with("put object tank 300 215\npikachu ride tank\n"));
    assert!(tank.iter().any(|fields| starts(fields, &["vehicle", "tank", "pikachu"]) && fields.last().is_some_and(|last| last == "in")), "{tank:?}");
}

/// Driven there, he and his vehicle get there; got off, it stays where it
/// is; driven off the picture, both are gone.
#[test]
fn a_vehicle_goes_where_it_is_driven_and_stays_when_left() {
    let driven = played(&with("put object moto 300 215\npikachu ride moto\npikachu drive to 420 210 wheelie\npikachu get_off to 380 240\n"));
    assert_eq!(point_of(&driven, "pikachu"), glam::Vec2::new(380.0, 240.0));
    assert!((point_of(&driven, "moto").x - 424.0).abs() <= 1.0, "{:?}", point_of(&driven, "moto"));
    let gone = played(&with("put object moto 300 215\npikachu ride moto\npikachu drive off right fast\n"));
    assert!(!gone.0.names.iter().any(|(code, name)| name == "pikachu" && gone.1.cast.contains_key(&engine::Who::parse(code).expect("someone"))));
}

/// Words of their own, only for who rides: told when he rides nothing.
#[test]
fn driving_nothing_is_told() {
    super::told(&with("pikachu drive to 400 200\n"), "he rides nothing");
}

/// The cannon, the pistol, the rifle: each plays to its end, nothing wrong.
#[test]
fn the_cannon_and_the_guns_play() {
    for lines in [
        "put object tank 300 215\npikachu ride tank\npikachu cannon at meowth\npikachu face left\npikachu cannon at 150 230\n",
        "pikachu draw pistol\npikachu shoot meowth\npikachu shoot meowth miss\npikachu shoot meowth 3\n",
        "pikachu shoulder sniper\npikachu snipe meowth\n",
    ] {
        let film = with(lines);
        let wrong: Vec<String> = played(&film).0.problems.iter().filter(|problem| !problem.is_remark()).map(|problem| problem.message.clone()).collect();
        assert!(wrong.is_empty(), "{lines}: {wrong:?}");
    }
}

/// `sound vroom or jolt`: the first that is a sound; none: told.
#[test]
fn a_sound_or_another() {
    let sound = |lines: Vec<Vec<String>>| lines.into_iter().filter(|fields| fields[0] == "sound").collect::<Vec<_>>();
    assert_eq!(sound(clean(&with("sound no_such_sound_here or jolt\n"))), sound(clean(&with("sound jolt\n"))));
    super::told(&with("sound no_such_sound_here or nor_this_one\n"), "none of them is a sound");
}

/// A recipe given a value read as it plays tests it as it is: `_side(who,
/// meowth.x)` is 1 when meowth stands to his right.
#[test]
fn a_value_read_as_it_plays_is_tested_as_it_is() {
    let film = with("let side = _side(pikachu, meowth.x)\nif side > 0\n  pikachu walk to 400 215\nelse\n  pikachu walk to 150 215\nend\n");
    assert_eq!(point_of(&played(&film), "pikachu"), glam::Vec2::new(400.0, 215.0));
}
