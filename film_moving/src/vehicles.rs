//! Vehicles: a picture of ours someone rides (`pikachu ride moto`), drives
//! (`drive to`, `drive off`), rears on its back wheel (`wheelie`), and a
//! tank's cannon (`cannon at`). The engine keeps the vehicle under him
//! (`BodyBeat::Vehicle`): on the ground, wherever he goes, turned over when
//! he faces left. How high he sits and how far ahead of him it stands are
//! read from its picture and his body; what it shows as it goes is the
//! library's recipes (`film/recipes/vehicles.film`).

use film_core::film::{Film, Kind, Vehicle};
use film_core::names::things::{Thing, thing_said};
use film_core::verbs::{Line, Word};
use film_core::words::plain;

pub const WORDS: &[Word] = &[
    Word::new(
        "drive",
        &[
            "who:pokemon to x:number y:number [slow|fast] [wheelie] [in time:duration]",
            "who:pokemon to other:pokemon [slow|fast] [wheelie]",
            "who:pokemon off left|right [slow|fast] [wheelie]",
        ],
        "turned that way, the recipes _rev and _parked (the engine's roar, a shake of a pixel, crisp dust behind), he slides there on his vehicle as a run or a walk would take him (no steps); to someone: before him (_drive_up); off: out of the picture by that side, and gone with it; wheelie: on its back wheel all the way",
    )
    .family("Movement")
    .ds_none("a vehicle of ours driven: Sky's scenes have no such object")
    .ds_fix("“walk” or “run”")
    .does(driven),
    Word::new(
        "wheelie",
        &["who:pokemon [on|off]"],
        "the recipe _wheelie: his vehicle rears on its back wheel (25°), he leans back with it (15°), the way he faces; off: down on both wheels",
    )
    .family("Movement")
    .ds_none("a vehicle of ours on its back wheel: Sky's scenes have no such object")
    .ds_fix("“jump”")
    .does(reared),
    Word::new(
        "cannon",
        &["who:pokemon at target:pokemon", "who:pokemon at x:number y:number"],
        "the recipe _cannon: his tank turns to the target, rocks back, a puff of black smoke at the muzzle, the shell flies from the cannon's end and blows up as the bazooka's rocket",
    )
    .family("Objects")
    .ds_none("a tank of ours firing: Sky's scenes have no such object")
    .ds_fix("“attack” with a move")
    .does(fired),
];

/// Its words, a group of the language (`Lexicon`).
pub const GROUP: film_core::verbs::Group = film_core::verbs::Group::new("vehicles", WORDS);

/// A hop on or off: how high, how many frames.
const HOP_HEIGHT: f32 = 20.0;
const HOP_FRAMES: f32 = 24.0;
/// How long the rider takes to settle on his seat.
const SETTLE: f32 = 6.0;
/// On a vehicle (a motorbike): his seat so high up its picture, the
/// picture's middle so far ahead of him, of its width.
const SEAT: f32 = 0.4;
const AHEAD: f32 = 0.1;
/// In one (a tank): its rim so high up its picture, the rider's middle at
/// it; the picture's middle so far ahead of him.
const RIM: f32 = 0.81;
const AHEAD_IN: f32 = 0.02;
/// His middle over his feet, his body not known.
const MIDDLE: f32 = 10.0;
/// The back wheel so far in from the picture's end; the seat so much
/// higher on one wheel.
const WHEEL: f32 = 6.0;
/// How far the nose of a vehicle driven up to someone stops off his feet.
const NOSE: f32 = 18.0;
const RAISED: f32 = 4.0;

/// The size of a picture of ours, a cell of it, from its file's head (a
/// PNG's): none if it is not one.
fn picture_size(film: &Film, thing: &Thing) -> Option<(f32, f32)> {
    let Kind::Drawn(file, cells) = &thing.kind else {
        return None;
    };
    let folders = film.tables.project.folders("images");
    let hand = std::path::Path::new(&film.tables.data).join("hand");
    let path = folders.iter().map(|folder| folder.join(file)).chain([hand.join(file)]).find(|path| path.exists())?;
    let head = std::fs::read(path).ok()?;
    let read = |at: usize| head.get(at..at + 4).map(|bytes| u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
    let (width, height) = (read(16)?, read(20)?);
    Some((width as f32 / f32::from((*cells).max(1)), height as f32))
}

/// The thing's word on the stage: the one lying there, else brought beside
/// him, fading in.
fn on_stage(film: &mut Film, who: &str, thing: &Thing) -> String {
    let lying =
        film.things.stuff.iter().rposition(|stuff| stuff.key == thing.key && stuff.owner.is_none() && (thing.said == thing.key || stuff.word == thing.said));
    if let Some(at) = lying {
        return film.things.stuff[at].word.clone();
    }
    let code = film_core::groups::things::thing_out(film, thing);
    if let Some(by) = film.other(who) {
        film.on(&code, |it| film_core::emit::put_near(it, by, engine::Direction::Right));
    }
    film_core::groups::things::arrives(film, &code, thing);
    film.on(&code, |it| film_core::emit::opacity(it, 0.0, 0.0));
    film.on(&code, |it| film_core::emit::opacity(it, 1.0, 20.0));
    film.wait(20);
    film.things.stuff.last().map_or(code, |stuff| stuff.word.clone())
}

/// `a ride moto [in] [seat 9] [ahead 4]`: he hops onto it and sits there,
/// on its seat (in its turret: `in`, a tank's own), still (his standing
/// picture held: his idle moves too much on a vehicle).
pub fn board(film: &mut Film, line: &Line, who: &str, said: &[String]) {
    let Some(thing) = thing_said(film, said, line.number) else {
        return;
    };
    let word = on_stage(film, who, &thing);
    let size = picture_size(film, &thing).unwrap_or((40.0, 24.0));
    let inside = line.args.has("in") || thing.key.starts_with("tank");
    let middle = film.actor(who).and_then(|code| film.points_of(&code)).map_or(MIDDLE, |points| (-points[3].1) as f32);
    let seat = line.args.number("s").unwrap_or(if inside { (size.1 * RIM - middle).round().max(0.0) } else { (size.1 * SEAT).round() });
    let ahead = line.args.number("a").unwrap_or((size.0 * if inside { AHEAD_IN } else { AHEAD }).round());
    let Some(under) = film.one(&word) else {
        return;
    };
    film.face(who, &word);
    film.on(who, |it| film_core::emit::throw(it, under, HOP_HEIGHT, HOP_FRAMES));
    film.sound("hop");
    film.wait(HOP_FRAMES as i64);
    let ahead_said = format!("{ahead}");
    let mut vehicle = vec![word.as_str(), who, ahead_said.as_str()];
    if inside {
        vehicle.push("in");
    }
    film.call(line.number, "vehicle", &vehicle);
    film.on(who, |it| film_core::emit::rise(it, seat, SETTLE));
    film.on(who, |it| film_core::emit::shadow(it, false));
    film.call(line.number, "pose", &[who, "Idle", "image", "1"]);
    film.sound("click");
    film.staging.vehicles.insert(who.to_string(), Vehicle { word, seat, inside, size });
    film.wait_frames(10, line.wait);
}

/// `a get_off [to x y]` off a vehicle: it stays where it is, he hops down
/// there (beside it). False if he rides none.
pub fn alights(film: &mut Film, line: &Line, who: &str) -> bool {
    let Some(vehicle) = film.staging.vehicles.remove(who) else {
        return false;
    };
    film.call(line.number, "vehicle", &[&vehicle.word, "off"]);
    film.call(line.number, "pose", &[who, "off"]);
    film.on(who, |it| film_core::emit::shadow(it, true));
    super::riding::hops_down(film, line, who, Some(vehicle.word), false);
    film.wait_frames(10, line.wait);
    true
}

/// The vehicle he rides, told if none.
fn ridden(film: &mut Film, line: &Line, who: &str) -> Option<Vehicle> {
    let vehicle = film.staging.vehicles.get(who).cloned();
    if vehicle.is_none() {
        film.wrong(line.number, format!("{who} {}: he rides nothing ({who} ride moto)", line.verb));
    }
    vehicle
}

/// `a drive to x y`, `to b`, `off left`: turned that way, the recipe
/// `_rev` (the roar, the shaking, the dust); he goes there as he would
/// walk or run, sliding on his vehicle (the engine's riders never step);
/// then `_parked`. Off the picture: he leaves by that side as `walk to
/// offright` does, gone, and his vehicle with him.
fn driven(film: &mut Film, line: &Line) {
    let who = film_core::verbs::who_said(line);
    let Some(vehicle) = ridden(film, line, &who) else {
        return;
    };
    let wheelie = line.args.has("wheelie");
    let mut going: Vec<String> = vec![who.clone(), "to".to_string()];
    let off = line.args.has("off");
    if let (Some(x), Some(y)) = (line.args.number("x"), line.args.number("y")) {
        film.call(line.number, "face", &[&who, &format!("{x}"), &format!("{y}")]);
        going.extend([format!("{x}"), format!("{y}")]);
    } else if let Some(other) = line.args.word("other").map(plain) {
        film.call(line.number, "face", &[&who, &other]);
    } else {
        let side = if line.args.has("left") { "left" } else { "right" };
        film.call(line.number, "face", &[&who, side]);
        going.push(format!("off{side}"));
    }
    let mut verb = "run";
    if line.args.has("slow") {
        verb = "walk";
    } else if line.args.has("fast") {
        going.push("fast".to_string());
    }
    if let Some(time) = line.args.word("time") {
        (verb, going) = ("walk", going.into_iter().chain(["in".to_string(), time.to_string()]).collect());
    }
    film.call(line.number, "_rev", &[&who]);
    if wheelie {
        rears(film, line, &who, &vehicle, true);
    }
    match line.args.word("other").map(plain) {
        // (Before him, the way he faces, the vehicle's nose a little off his feet.)
        Some(other) => {
            let gap = format!("{}", (vehicle.size.0 / 2.0 + NOSE).round());
            let pace = if verb == "walk" {
                "0"
            } else if line.args.has("fast") {
                "2"
            } else {
                "1"
            };
            film.call(line.number, "_drive_up", &[&who, &other, &gap, pace]);
        }
        None => {
            let said: Vec<&str> = going.iter().map(String::as_str).collect();
            film.call(line.number, verb, &said);
        }
    }
    film.call(line.number, "_parked", &[&who]);
    if off {
        film.call(line.number, "gone", &[&vehicle.word]);
        film.staging.vehicles.remove(&who);
    } else if wheelie {
        rears(film, line, &who, &vehicle, false);
    }
}

/// `a wheelie [on|off]`: the recipe `_wheelie`, or `_level`.
fn reared(film: &mut Film, line: &Line) {
    let who = film_core::verbs::who_said(line);
    let Some(vehicle) = ridden(film, line, &who) else {
        return;
    };
    rears(film, line, &who, &vehicle, !line.args.has("off"));
}

/// His vehicle up on its back wheel (`_wheelie`: its pivot there, either
/// way he faces; his seat a little higher), or down again (`_level`).
fn rears(film: &mut Film, line: &Line, who: &str, vehicle: &Vehicle, up: bool) {
    let back = (vehicle.size.0 / 2.0 - WHEEL).round();
    let (right, left) = (format!("{},0", -back), format!("{back},0"));
    let (seat, raised) = (format!("{}", vehicle.seat), format!("{}", vehicle.seat + RAISED));
    match up {
        true => film.call(line.number, "_wheelie", &[who, &vehicle.word, &right, &left, &raised]),
        false => film.call(line.number, "_level", &[who, &vehicle.word, &seat]),
    }
}

/// `a cannon at b`, `at x y`: the recipe `_cannon` from his tank's muzzle.
fn fired(film: &mut Film, line: &Line) {
    let who = film_core::verbs::who_said(line);
    let Some(vehicle) = ridden(film, line, &who) else {
        return;
    };
    // (The muzzle: the picture's end ahead, as high as the turret's top.)
    let (reach, high) = (format!("{}", (vehicle.size.0 / 2.0).round()), format!("{}", (vehicle.size.1 * RIM).round()));
    match (line.args.number("x"), line.args.number("y")) {
        (Some(x), Some(y)) => {
            let (x, y) = (format!("{x}"), format!("{y}"));
            film.call(line.number, "_cannon_at", &[&who, &vehicle.word, &x, &y, &reach, &high]);
        }
        _ => {
            let target = plain(line.args.word("target").unwrap_or_default());
            film.call(line.number, "_cannon", &[&who, &vehicle.word, &target, &reach, &high]);
        }
    }
}
