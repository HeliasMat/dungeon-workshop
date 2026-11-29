//! The words of what someone says and does where they stand (Speech,
//! Presence, Movement, Turning, Body, Emotions): each written who first,
//! each played with the game's own assets, the sprites' animations, the
//! emote balloons and their sounds, the effects (`data/rom/effects`). A word
//! also read by other groups (`jump`, `face`) has its family and DS status
//! on one declaration only; the others add their forms.

use engine::{AnimId, Beat, BodyBeat, EmoteId, MotionBeat, Pose, Spot};

use film_core::emit;
use film_core::film::Film;
use film_core::spots::routes::found;
use film_core::spots::{Goal, goal_of};
use film_core::verbs::{Line, Names, Word};
use film_core::words::{WAYS, plain};

pub const WORDS: &[Word] = &[
    // Speech.
    Word::new("think", &["who:pokemon text..."], "a line thought, in the box, its portrait (face), its words in brackets").family("Speech").ds_direct("message_SetFace, message_Monologue").maybe(thought),
    Word::new(
        "narrate",
        &["text..."],
        "narrate: words of no one's in the box; narrate screen: words on the screen, centred; narrate sign: a sign read, centred in the box",
    ).family("Speech").ds_direct("box: message_EmptyActor, message_Talk; screen: message_Narration; sign: message_Explanation")
    .names(Names::NoOne)
    .maybe(narrated),
    Word::new(
        "box",
        &["auto"],
        "boxside auto: where it hides no speaker, as the game does: at the foot of the screen, at the top for a line of one standing low",
    ).family("Speech").ds_close("top: the portrait on top (FACE_POS_TOP_L_FACEINW); Sky keeps the box at the bottom", "the box stays at the bottom: only the portrait goes on top")
    .maybe(read_box_auto),
    // Presence.
    Word::new("vanish", &["who:pokemon [smoke|fade|flash|vision]"], "gone in the game's smoke, a fade (by default), a flash or a vision").family("Presence").ds_close("fade, vision: SetBlink in three steps (2 shown 1 hidden, 1-1, 1-2), then SetOutputAttribute(128), as Sky fades its actors (m01a10a); smoke: SetEffect(99), hidden under it; gone as the scene opens: hidden from the start", "a blink, not a fade: Sky's actors have no see-through").maybe(read_vanished),
    Word::new(
        "plane",
        &["who:word ground|scene|sky"],
        "the plane he is drawn on: ground (lying under everyone), scene (among the others by his feet, as by default), sky (over everyone and over the decor's top)",
    )
    .family("Presence")
    .ds_direct("ground: SetOutputAttribute(2), under all; sky: SetOutputAttribute(8), over the map; scene: both reset")
    .does(planed),
    // Movement.
    Word::new(
        "shift",
        &["who:pokemon by dx:number dy:number [high h:number] [in d:duration]", "who:pokemon [to] where:place [high h:number] [in d:duration]"],
        "slides there, still looking the same way: go, sliding; high: rising (or coming down) to that height over the ground on the way, its shadow left on the ground: rise",
    ).family("Movement").ds_direct("SlidePositionMark<actor>(speed, Position)")
    .maybe(read_shifted),
    Word::new(
        "jump",
        &["who:pokemon [to] where:place [height h:number]", "who:pokemon height h:number", "who:pokemon"],
        "a leap of his body, higher than a hop: on the spot, or to a place, so high",
    ).family("Movement").ds_close("on the spot: MoveHeight up and down at Sky's hop's pace (CORO_JUMP_…: 2 a frame); to a place: MoveHeight up (Sky's hop's pace), SlidePositionMark across in the air, MoveHeight down: Sky's actors do one move at a time", "to a place: the arc in three straight legs, not a curve")
    .maybe(read_jumped),
    Word::new(
        "hop",
        &["who:pokemon [happy|surprised|angry] [times n:number]"],
        "the game's hop: his Hop animation; happy, surprised, angry: its emote and its sound (angry: two)",
    ).family("Movement").ds_direct("ExecuteCommon<actor>(CORO_JUMP_HAPPY|SURPRISE|ANGRY_FUNC_SERIES, 0), WaitExecuteLives")
    .maybe(hopped),
    Word::new("follow", &["who:pokemon off"], "follow -: stops following").family("Movement").ds_close("after each move of the leader: Wait(16), MovePositionLives<follower>(speed, LEADER) (tools/ds/LIMITS.md)", "the follower catches up after each move, not step by step").maybe(read_stops_following),
    Word::new("chase", &["who:pokemon off"], "stop: stops chasing").family("Movement").ds_close("MovePositionLives<actor>(3, OTHER): runs to where the other is, once", "it runs to where the other was, once").maybe(read_stops),
    Word::new("flee", &["who:pokemon from other:pokemon [to where:place]"], "runs away from the other: to a place, or a little way").family("Movement").ds_direct("MovePositionMark away, at a run").maybe(read_fled),
    Word::new("wander", &["who:pokemon off"], "roams 0: stops wandering").family("Movement").ds_direct("ExecuteCommon<actor>(CORO_MOVE_RANDOM, 0), Sky's own stroll; off: back to its place").maybe(read_stops_wandering),
    // Turning.
    Word::new(
        "face",
        &["who:pokemon away [fast|slow]", "who:pokemon to:word [fast|slow]", "who:pokemon where:place [fast|slow]"],
        "turns that way, to someone, to a point (face a 300 200, face a (b.x) (b.y), face a p), or round (away); fast: at once; slow: through each way in between, a step every few frames (turnslow)",
    ).family("Turning").ds_direct("Turn2DirectionLives<actor>(4, 10, OTHER) / Turn2Direction(4, 10, DIR_…)")
    .at_once_with("fast")
    .maybe(turned),
    Word::new("look", &["who:pokemon around"], "the game's look around: a glance one way, the other, back").family("Turning").ds_direct("ExecuteCommon(CORO_LOOK_AROUND[_LEFT|_RIGHT|_DOWN]_FUNC_SERIES), Sky's own; up: Turn2Direction").maybe(read_looked_around),
    Word::new("nod", &["who:pokemon [times n:number]"], "his Nod animation, so many times").family("Turning").ds_direct("SetAnimation (its nod, once), then 2").maybe(read_nodded),
    Word::new("shake_head", &["who:pokemon"], "the game's head shake: quick turns of the head, one way, the other, back").family("Turning").ds_direct("ExecuteCommon(CORO_HEAD_SHAKE_FUNC_SERIES), Sky's own").maybe(read_shook_head),
    // Body.
    Word::new(
        "pose",
        &["who:pokemon off", "who:pokemon name:word [once|loop|hold]"],
        "one of his sprite's animations by a clear name: once, again and again, or held at its end; off: standing",
    ).family("Body").ds_direct("SetAnimation<actor>(n): the group of that species' own sprite showing it (ds_animations.txt: Dusknoir lies with its 27), through Sky's table (once or looped); off: 2")
    .maybe(posed),
    // (Gestures said in a word of their own: the pose of that name, `POSES`.)
    Word::new("sit", GESTURE_FORMS, "sits down and stays sitting: his Sit animation (else lying, else asleep); once, again and again (loop) or held (hold)").family("Body").ds_direct(GESTURE_DS).maybe(gestured),
    Word::new("lie_down", GESTURE_FORMS, "lies down and stays there: his Laying animation (else asleep); once, again and again (loop) or held (hold)").family("Body").ds_direct(GESTURE_DS).maybe(gestured),
    Word::new("headbutt", GESTURE_FORMS, "a butt of the head: his Head animation (else his Attack); once, again and again (loop) or held (hold)").family("Body").ds_direct(GESTURE_DS).maybe(gestured),
    Word::new("stagger", GESTURE_FORMS, "loses his balance and stays unsteady: his LostBalance animation (else Pain, else Hurt); once, again and again (loop) or held (hold)").family("Body").ds_direct("SetAnimation<actor>(n) as the other gestures (ds_animations.txt), then a stumble: SlidePositionOffset 4 pixels one way, 6 the other, 2 back").maybe(gestured),
    Word::new("bow", GESTURE_FORMS, "a bow: his Bow animation (else a nod); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("dance", GESTURE_FORMS, "a little dance: his Dance animation (else a twirl, a spin, a hop); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("twirl", GESTURE_FORMS, "twirls round: his Twirl animation (else a spin); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("show_off", GESTURE_FORMS, "a showy pose, as to an audience: his Appeal animation (else his proud pose, a hop); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("withdraw", GESTURE_FORMS, "hides in his shell or curls up, and stays so: his Withdraw animation (else a cringe, Pain, Hurt); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("shake_off", GESTURE_FORMS, "shakes his whole body, as to shake off water or dust: his Shake animation (else a wiggle, a hop); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("rear_up", GESTURE_FORMS, "rears up: his RearUp animation (else his proud pose, a charge); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("hover", GESTURE_FORMS, "hovers in place, again and again: his Hover animation (else floating, standing); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("flap", GESTURE_FORMS, "flaps about: his FlapAround animation (else hovering, floating, a hop); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("swell", GESTURE_FORMS, "swells up, puffed: his Swell animation (else a deep breath, a charge); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("sing", GESTURE_FORMS, "sings: his Sing animation (else his cry, a deep breath, a nod); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("yawn", GESTURE_FORMS, "a yawn: his Yawn animation (else a deep breath, a nod); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("stand_up", GESTURE_FORMS, "gets up from lying or sitting: his StandingUp animation (else waking, a hop); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("punch", GESTURE_FORMS, "a punch: his Punch animation (else a jab, his Attack); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("stomp", GESTURE_FORMS, "stamps the ground: his Stomp animation (else a rumble, a landing, a hop); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("tail_whip", GESTURE_FORMS, "wags his tail at someone: his TailWhip animation (else his Attack); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("lick", GESTURE_FORMS, "a lick: his Lick animation (else eating, his Attack); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("focus", GESTURE_FORMS, "gathers his power, a special attack's stance: his SpAttack animation (else a charge); once, again and again (loop) or held (hold)").family("Body").ds_close(COMMUNITY_DS, COMMUNITY_LOST).maybe(gestured),
    Word::new("sleep", &["who:pokemon off"], "awake: his Wake animation, the sleep's mark gone").family("Body").ds_direct("SetAnimation(62), as Sky's INIT_SLEEP; off: its waking, once (63)").maybe(read_woke),
    Word::new("hurt", &["who:pokemon [hard] [back n:number]"], "his Pain animation, knocked back the way he looks; hard: further, the view shaking").family("Body").ds_close("SlidePositionMark back from who struck in 10 frames (the way he looks, from himself), Sky's shiver 3 times (SlidePositionOffset a pixel right and back), its pain animation once", "no little hop as he is knocked back: Sky's actors do one move at a time")
        .maybe(read_hurt),
    Word::new("tremble", &["who:pokemon off", "who:pokemon"], "trembles until told off").family("Body").ds_close("its pain animation looped and Sky's own shiver (SlidePositionOffset a pixel right and back every 2 frames, 8 times, as its scenes shake someone); off: standing", "the shiver lasts half a second (the script waits for it), then its pain stays looped").maybe(read_trembled),
    Word::new("fall", &["who:pokemon [over|back|trip]"], "falls and stays down: his Tumble (over), TumbleBack (back) or Trip animation").family("Body").ds_direct("SetAnimation (tumble), once").maybe(read_fell),
    Word::new("faint", &["who:pokemon off", "who:pokemon"], "his Faint animation, held, until he gets up (off: his Wake animation)").family("Body").ds_direct("SetAnimation (faint), once; off: waking").maybe(read_fainted),
    // Emotions.
    Word::new(
        "emote",
        &["who:pokemon off", "who:pokemon kind:word [silent]"],
        "an emote balloon of the game over him, with its sound (silent: none); off: none",
    ).family("Emotions").ds_direct("SetEffect<actor>(EFFECT_…, 3): the engine's emote numbers are the game's; EFFECT_NONE once the line is said")
    .maybe(emoted),
];

/// Its words, a group of the language (`Lexicon`).
pub const GROUP: film_core::verbs::Group = film_core::verbs::Group::new("acting", WORDS);

/// The forms of a gesture said in a word of its own (`pikachu sit`).
const GESTURE_FORMS: &[&str] = &["who:pokemon [once|loop|hold]"];
/// On the DS, a gesture of Sky's own groups, and one of the community's (and what is lost).
const GESTURE_DS: &str = "SetAnimation<actor>(n): the group of that species' own sprite showing it (ds_animations.txt), through Sky's table";
const COMMUNITY_DS: &str =
    "SetAnimation<actor>(n): the species' own Sky group of that name where it has one (Bow, Yawn...), else the nearest Sky's sprites share";
const COMMUNITY_LOST: &str = "Sky's sprites lack most of the community's animations: the nearest it has";

/// The game's emote balloons by their names in the films: the effect, its sound
/// (as the game's scripts play them beside it most), if any.
pub const EMOTES: [(&str, u16, Option<&str>); 9] = [
    ("exclaim", 88, Some("startle")),
    ("question", 89, Some("question")),
    ("joy", 90, None),
    ("shock", 91, Some("shock")),
    ("sweat", 171, Some("sweat")),
    ("laugh", 93, None),
    ("anger", 94, Some("anger")),
    ("notice", 172, Some("alert")),
    ("munch", 642, None),
];

/// The game's puff of smoke, and its white light.
const SMOKE: u16 = 99;
const LIGHT: u16 = 551;
/// The sparkles that gather into a ring (Sky's EFFECT_LIGHT_ENGULFING2),
/// and their sound, as Uxie appears in Sky (D10P41A/m10a1101).
const GATHERING: u16 = 638;
const GATHERING_SOUND: &str = "6920";

/// The sprites' animations by clear names, each played once, held at its
/// end, or looped when nothing is said. Those of a word of their own
/// (`pikachu sit`) have its name.
pub const POSES: [(&str, &str, Plays); 82] = [
    ("walk", "Walk", Plays::Loop),
    ("attack", "Attack", Plays::Once),
    ("sleep", "Sleep", Plays::Loop),
    ("hurt", "Hurt", Plays::Hold),
    ("stand", "Idle", Plays::Loop),
    ("swing", "Swing", Plays::Once),
    ("double", "Double", Plays::Once),
    ("hop", "Hop", Plays::Once),
    ("charge", "Charge", Plays::Loop),
    ("spin", "Rotate", Plays::Once),
    ("doze", "EventSleep", Plays::Loop),
    ("wake", "Wake", Plays::Once),
    ("eat", "Eat", Plays::Loop),
    ("tumble", "Tumble", Plays::Hold),
    ("proud", "Pose", Plays::Once),
    ("pull", "Pull", Plays::Loop),
    ("pain", "Pain", Plays::Hold),
    ("float", "Float", Plays::Loop),
    ("breathe", "DeepBreath", Plays::Once),
    ("nod", "Nod", Plays::Once),
    ("sit", "Sit", Plays::Hold),
    ("look_up", "LookUp", Plays::Hold),
    ("sink", "Sink", Plays::Hold),
    ("trip", "Trip", Plays::Hold),
    ("lie", "Laying", Plays::Hold),
    ("leap", "LeapForth", Plays::Once),
    ("headbutt", "Head", Plays::Once),
    ("cringe", "Cringe", Plays::Hold),
    ("stagger", "LostBalance", Plays::Hold),
    ("tumble_back", "TumbleBack", Plays::Hold),
    ("faint", "Faint", Plays::Hold),
    ("land", "HitGround", Plays::Once),
    ("shoot", "Shoot", Plays::Once),
    // (The community's own, past Sky's groups.)
    ("lie_down", "Laying", Plays::Hold),
    ("bow", "Bow", Plays::Once),
    ("dance", "Dance", Plays::Once),
    ("twirl", "Twirl", Plays::Once),
    ("show_off", "Appeal", Plays::Once),
    ("appeal", "Appeal", Plays::Once),
    ("wave", "Wave", Plays::Once),
    ("withdraw", "Withdraw", Plays::Hold),
    ("shake_off", "Shake", Plays::Once),
    ("rear_up", "RearUp", Plays::Once),
    ("hover", "Hover", Plays::Loop),
    ("flap", "FlapAround", Plays::Once),
    ("swell", "Swell", Plays::Once),
    ("sing", "Sing", Plays::Once),
    ("cry_out", "Sound", Plays::Once),
    ("yawn", "Yawn", Plays::Once),
    ("stand_up", "StandingUp", Plays::Once),
    ("punch", "Punch", Plays::Once),
    ("jab", "Jab", Plays::Once),
    ("uppercut", "Uppercut", Plays::Once),
    ("stomp", "Stomp", Plays::Once),
    ("rumble", "Rumble", Plays::Once),
    ("tail_whip", "TailWhip", Plays::Once),
    ("lick", "Lick", Plays::Once),
    ("focus", "SpAttack", Plays::Once),
    ("emit", "Emit", Plays::Once),
    ("shock", "Shock", Plays::Once),
    ("gas", "Gas", Plays::Once),
    ("kick", "Kick", Plays::Once),
    ("strike", "Strike", Plays::Once),
    ("quick_strike", "QuickStrike", Plays::Once),
    ("multi_strike", "MultiStrike", Plays::Once),
    ("slam", "Slam", Plays::Once),
    ("bite", "Bite", Plays::Once),
    ("scratch", "Scratch", Plays::Once),
    ("multi_scratch", "MultiScratch", Plays::Once),
    ("slice", "Slice", Plays::Once),
    ("chop", "Chop", Plays::Once),
    ("slap", "Slap", Plays::Once),
    ("ricochet", "Ricochet", Plays::Once),
    ("roar", "Roar", Plays::Once),
    ("cry", "Cry", Plays::Once),
    ("knocked_out", "Fainted", Plays::Hold),
    ("injured", "Injured", Plays::Hold),
    ("raise_arms", "RaiseArms", Plays::Once),
    ("tiptoe", "CarefulWalk", Plays::Loop),
    ("wiggle", "Wiggle", Plays::Once),
    ("dig_in", "DigIn", Plays::Once),
    ("dig_out", "DigOut", Plays::Once),
];

/// How an animation plays: once then standing, held at its end, again and again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plays {
    Once,
    Hold,
    Loop,
}

/// How someone comes or goes: in the game's smoke, a fade, a white flash, a
/// vision, the light that gathers into a ring.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Manner {
    Smoke,
    Fade,
    Flash,
    Vision,
    Light,
}

/// The manner a line says, smoke if none.
pub fn manner(args: &film_core::grammar::Bound) -> Manner {
    match () {
        _ if args.has("fade") => Manner::Fade,
        _ if args.has("flash") => Manner::Flash,
        _ if args.has("vision") => Manner::Vision,
        _ if args.has("light") => Manner::Light,
        _ => Manner::Smoke,
    }
}

/// Someone put there already, shown (`coming`) or hidden in that manner;
/// the film waits for it.
pub fn shows(film: &mut Film, who: &str, manner: Manner, coming: bool) {
    let to = if coming { 1.0 } else { 0.0 };
    if coming {
        film.on(who, |who| emit::opacity(who, 0.0, 0.0));
    }
    match manner {
        Manner::Smoke => {
            film.on(who, |who| emit::emote(who, EmoteId(SMOKE), None));
            film.sound("shock");
            film.wait(6);
            film.on(who, |who| emit::opacity(who, to, 8.0));
            film.wait(16);
        }
        Manner::Fade => {
            film.on(who, |who| emit::opacity(who, to, 40.0));
            film.wait(40);
        }
        Manner::Flash => {
            film.beat(emit::flash([255.0, 255.0, 255.0], 24.0));
            film.sound("flash");
            film.on(who, |who| emit::emote(who, EmoteId(LIGHT), None));
            film.wait(4);
            film.on(who, |who| emit::opacity(who, to, 6.0));
            film.wait(26);
        }
        Manner::Vision => {
            film.sound("vision");
            film.beat(emit::flash([255.0, 255.0, 255.0], 40.0));
            film.wait(8);
            film.on(who, |who| emit::opacity(who, to, 50.0));
            film.wait(50);
        }
        // (As Sky brings Uxie: a double blink 10 frames apart, half a
        // second, the sparkles gathering into a ring with their sound, and
        // in 1.8 s the body fades in at its centre.)
        Manner::Light => {
            for blink in 0..2 {
                film.sound("flash");
                film.beat(emit::flash([255.0, 255.0, 255.0], 12.0));
                film.wait(if blink == 0 { 10 } else { 30 });
            }
            film.sound(GATHERING_SOUND);
            film.on(who, |who| emit::emote(who, EmoteId(GATHERING), None));
            film.wait(108);
            film.on(who, |who| emit::opacity(who, to, 40.0));
            film.wait(40);
        }
    }
}

/// `pikachu think (happy): Hmm`: a line in the box, his portrait, the words
/// in brackets as the game writes a thought.
fn thought(film: &mut Film, line: &Line) -> bool {
    if !line.args.has("who") {
        return false;
    }
    let who = film_core::verbs::who_said(line);
    // (`think a - Hi`, `think a 3 Hi`: the engine's bubble.)
    let first = line.args.words("text").first().cloned().unwrap_or_default();
    if first == "-" || first.parse::<u16>().is_ok() {
        return false;
    }
    let said = line.args.words("text").join(" ");
    let said = said.trim_start_matches(':').trim();
    let (face, text) = match said.strip_prefix('(').and_then(|rest| rest.split_once(')')) {
        Some((face, rest)) => (Some(face.trim().to_string()), rest.trim_start().trim_start_matches(':').trim()),
        None => (None, said),
    };
    if text.is_empty() || face.as_deref().is_some_and(|face| face.parse::<u16>().is_ok()) {
        return false;
    }
    film.said(&who, face.as_deref(), &format!("({text})"), line.number);
    true
}

/// `narrate: words`, `narrate screen: words`, `narrate sign: words`.
fn narrated(film: &mut Film, line: &Line) -> bool {
    if !line.args.has("text") {
        return false;
    }
    let words = line.args.words("text");
    let first = words.first().map(|word| word.trim_end_matches(':').to_lowercase()).unwrap_or_default();
    let (how, rest) = match first.as_str() {
        "box" | "screen" | "sign" => (first.clone(), &words[1..]),
        _ => ("box".to_string(), words),
    };
    let said = rest.join(" ");
    let said = said.trim_start_matches(':').trim();
    if said.is_empty() {
        film.wrong(line.number, "narrate what? narrate: Long ago... (or narrate screen:, narrate sign:)".to_string());
        return true;
    }
    match how.as_str() {
        "screen" => {
            let frames = 90 + said.chars().count() * 3;
            film.caption(frames as f32, &film_core::screen::on_screen(said), false);
            film.wait(frames as i64);
        }
        "sign" => film.narrate(&film_core::screen::on_screen(said)),
        _ => film_speech::said::told_or_logged(film, said),
    }
    true
}

/// `box auto`: where it hides no speaker, as the game does: at the foot
/// of the screen, at the top for a line of one standing low on it.
fn box_auto(film: &mut Film, _: &Line) {
    film.box_kept = false;
    film.beat(emit::box_auto());
}

/// `pikachu vanish [smoke|fade|flash|vision]`: gone, a fade by default.
fn vanished(film: &mut Film, line: &Line) {
    let who = film_core::verbs::who_said(line);
    let how = if line.args.has("smoke") || line.args.has("flash") || line.args.has("vision") { manner(&line.args) } else { Manner::Fade };
    shows(film, &who, how, false);
    film.on(&who, emit::gone);
}

/// `pidgey plane sky`: over everyone and the decor's top; `ground`: under
/// everyone; `scene`: among them by his feet again.
fn planed(film: &mut Film, line: &Line) {
    let who = line.args.word("who").unwrap_or_default().to_string();
    let beat = if line.args.has("sky") {
        emit::on_top
    } else if line.args.has("ground") {
        emit::below
    } else {
        emit::among
    };
    film.on(&who, beat);
}

/// `pikachu shift by 12 0`, `pikachu shift to rock`: slides there, still
/// looking the same way (in so long, a third of a second otherwise).
fn shifted(film: &mut Film, line: &Line) {
    let who = film_core::verbs::who_said(line);
    let frames = line.args.frames("d").unwrap_or(20) as f32;
    let spot = if line.args.has("by") {
        let (dx, dy) = (line.args.number("dx").unwrap_or_default(), line.args.number("dy").unwrap_or_default());
        film.spot_by(&who, dx, dy)
    } else {
        spot_of(film, line)
    };
    let Some(spot) = spot else { return };
    let to = found(film, &who, spot, &["exact"]);
    if let Some(high) = line.args.number("h") {
        film.on(&who, |one| emit::rise(one, high, frames));
    }
    film.on_at(&who, to, |one, at| emit::go_point(one, at, frames, true));
    film.wait_for(&who, line.wait);
}

/// Where a line's `where` says, someone's side for someone.
fn spot_of(film: &mut Film, line: &Line) -> Option<Spot> {
    let place = line.args.words("where").to_vec();
    match goal_of(film, &place, line.number) {
        Goal::Spot(spot) => Some(spot),
        Goal::Nothing => film.spot_beside(place.last().map(String::as_str).unwrap_or_default()),
        Goal::Told => None,
    }
}

/// The frames of a hop, the Hop animation played once.
const HOP: i64 = 24;

/// His Hop animation, so many times (the animation lifts him itself).
fn hop_anim(film: &mut Film, who: &str, times: u16) {
    match emit::anim_of("Hop") {
        Some(group) => film.on(who, |one| emit::anim_times(one, group, times)),
        None => film.jump(who, 10.0, 10.0),
    }
}

/// `pikachu jump`, `pikachu jump to rock height 20`: a leap of his body,
/// higher than a hop (no animation of his, the game's own jump).
fn jumped(film: &mut Film, line: &Line) {
    let who = film_core::verbs::who_said(line);
    let height = line.args.number("h").unwrap_or(16.0);
    if line.args.has("where") {
        let Some(spot) = spot_of(film, line) else { return };
        let to = found(film, &who, spot, &["exact"]);
        film.on_at(&who, to, |one, at| emit::hop_point(one, at, height, 24.0));
        film.wait_for(&who, line.wait);
        return;
    }
    film.jump(&who, height, 16.0);
    film.wait_frames(18, line.wait);
}

/// `pikachu hop [happy|surprised|angry] [times 2]`: the game's routine,
/// his Hop animation and a little leap (two low ones, angry); its emote and
/// sound if a mood is said.
fn hopped(film: &mut Film, line: &Line) -> bool {
    if !line.args.has("who") {
        return false;
    }
    let who = film_core::verbs::who_said(line);
    let Some(times) = line.args.number("n").map_or(Some(1), |times| (times >= 1.0).then_some(times as u32)) else {
        film.not_a(line.args.word("n").unwrap_or_default(), "a number of hops");
        return true;
    };
    let mood = ["happy", "surprised", "angry"].into_iter().find(|mood| line.args.has(mood));
    let emote = match mood {
        Some("happy") => Some("joy"),
        Some("surprised") => Some("exclaim"),
        Some("angry") => Some("anger"),
        _ => None,
    };
    if let Some(emote) = emote {
        balloon(film, &who, emote, true);
    }

    // (Angry: two quick stamps, as the game's.)
    let times = if mood == Some("angry") { times * 2 } else { times };
    hop_anim(film, &who, times as u16);
    film.wait_frames(HOP * i64::from(times), line.wait);
    true
}

/// `pikachu follow off`.
fn stops_following(film: &mut Film, line: &Line) {
    film.on(&film_core::verbs::who_said(line), |who| emit::follow(who, None, None));
}

/// `pikachu chase off`: no longer chasing; he stops where he is.
fn stops(film: &mut Film, line: &Line) {
    film.on(&film_core::verbs::who_said(line), emit::stop);
}

/// `pikachu wander off`: no longer wandering.
fn stops_wandering(film: &mut Film, line: &Line) {
    film.on(&film_core::verbs::who_said(line), |who| emit::roams(who, 0.0));
}

/// `pikachu flee from gengar [to left]`: he runs off, to a place or a
/// little way from the other.
fn fled(film: &mut Film, line: &Line) {
    let who = film_core::verbs::who_said(line);
    let other = plain(line.args.word("other").unwrap_or_default());
    if line.args.has("where") {
        let Some(spot) = spot_of(film, line) else { return };
        film_core::spots::routes::go(film, &who, spot, "run", line.wait, film_core::spots::routes::USUAL, true);
        return;
    }
    if let Some(from) = film.other(&other) {
        film.on(&who, |one| Beat::Motion(MotionBeat::Flee { who: one, from, distance: 48.0 }));
    }
    film.wait_for(&who, line.wait);
}

/// `pikachu face right`, `pikachu face piplup slow`, `pikachu face away`;
/// to a point as `run to` takes one: `face piplup 300 200`, `face piplup
/// (pikachu.x) (pikachu.y)`, `face piplup p` (a point kept), a spot.
fn turned(film: &mut Film, line: &Line) -> bool {
    if !line.args.has("who") {
        return false;
    }
    let who = film_core::verbs::who_said(line);
    let to = plain(line.args.word("to").unwrap_or("away"));
    let spot = film_core::verbs::spot_named(film, &to).is_some() || film_core::words::SPOTS.iter().any(|(name, _)| *name == to);
    let point = line.args.has("where");
    if !point && !line.args.has("away") && !WAYS.contains(&to.as_str()) && film.actor(&to).is_none() && !spot {
        return false;
    }
    // (Slow: through each way in between, a step every few frames, as the
    // game's slow turns; then a moment, the turn done.)
    if line.args.has("slow") {
        film.on(&who, |one| Beat::Body(BodyBeat::TurnSlow { who: one, every: engine::Frames(SLOW_STEP) }));
    }
    if line.args.has("away") {
        film.on(&who, |one| Beat::Body(BodyBeat::TurnAround(one)));
    } else if point {
        let spot = film_core::spots::somewhere(film, line.args.words("where"), line.number);
        let at = found(film, "-", spot, &["exact"]);
        film.on_at(&who, at, emit::look_at_point);
    } else {
        film_core::spots::faced(film, &who, &to);
    }
    if line.args.has("slow") {
        film.wait_for(&who, line.wait);
        film.wait_frames(8, line.wait);
        return true;
    }
    if !line.args.has("fast") {
        film.wait_frames(6, line.wait);
    }
    true
}

/// The frames of each step of a slow turn.
const SLOW_STEP: f32 = 6.0;

/// Turns so many eighths at once (counter-clockwise; clockwise below 0).
fn turn_by(film: &mut Film, who: &str, eighths: f32) {
    film.on(who, |one| Beat::Body(BodyBeat::TurnBy { who: one, eighths }));
}

/// `pikachu look around`: as the game's routine, a glance one way, a
/// longer one the other, and back.
fn looked_around(film: &mut Film, line: &Line) {
    let who = film_core::verbs::who_said(line);
    for (eighths, wait) in [(2.0, 15), (-4.0, 18), (2.0, 10)] {
        turn_by(film, &who, eighths);
        film.wait(wait);
    }
    let _ = line.wait;
}

/// `pikachu shake_head`: the game's head shake, quick turns of an eighth
/// and back (no sprite has an animation of it).
fn shook_head(film: &mut Film, line: &Line) {
    let who = film_core::verbs::who_said(line);
    for eighths in [1.0, -2.0, 2.0, -1.0] {
        turn_by(film, &who, eighths);
        film.wait(5);
    }
    film.wait_frames(10, line.wait);
}

/// The frames of one nod.
const NOD: i64 = 24;

/// `pikachu nod [times 2]`: his Nod animation.
fn nodded(film: &mut Film, line: &Line) {
    let who = film_core::verbs::who_said(line);
    let times = line.args.number("n").unwrap_or(1.0).clamp(1.0, 9.0) as u16;
    match emit::anim_of("Nod") {
        Some(group) => film.on(&who, |one| emit::anim_times(one, group, times)),
        None => film.not_a("Nod", "an animation of the game"),
    }
    film.wait_frames(NOD * i64::from(times), line.wait);
}

/// The animation of a clear name, and how it holds by default.
pub fn pose_named(name: &str) -> Option<(AnimId, Plays)> {
    let (_, anim, hold) = POSES.iter().find(|(said, ..)| *said == name)?;
    Some((emit::anim_of(anim)?, *hold))
}

/// `pikachu pose sit [once|loop|hold]`, `pikachu pose off`.
fn posed(film: &mut Film, line: &Line) -> bool {
    if !line.args.has("who") {
        return false;
    }
    let who = film_core::verbs::who_said(line);
    if line.args.has("off") {
        film.on(&who, |one| emit::pose(one, Pose::Idle));
        return true;
    }
    let name = plain(line.args.word("name").unwrap_or_default());
    played(film, line, &who, &name).is_some()
}

/// `pikachu sit [once|loop|hold]`: the pose of that name (`POSES`).
fn gestured(film: &mut Film, line: &Line) -> bool {
    if !line.args.has("who") {
        return false;
    }
    let who = film_core::verbs::who_said(line);
    // (Played once or held, the film waits for it, as for a nod.)
    let Some(frames) = played(film, line, &who, &line.verb) else {
        return false;
    };
    film.wait_frames(frames, line.wait);
    true
}

/// The pose of that name, played as the line says (once, looped, held) or
/// as it plays by default; on each one of them, the nearest his sprite has.
/// How long the longest of them lasts (none looped); none: no such pose.
fn played(film: &mut Film, line: &Line, who: &str, name: &str) -> Option<i64> {
    let name = name.to_string();
    if matches!(name.as_str(), "spin" | "dance" | "twirl") {
        film_core::groups::aura::moved(film, who, film_core::groups::aura::Mood::Dancing);
    }
    // (`pose a sleep`, said with no way of playing it: the engine's own pose, lying asleep.)
    let said_how = line.args.has("once") || line.args.has("loop") || line.args.has("hold");
    let own = match name.as_str() {
        "sleep" => Some(Pose::Sleep),
        "hurt" => Some(Pose::Hurt),
        "attack" => Some(Pose::Attack),
        "walk" => Some(Pose::Walk),
        _ => None,
    };
    if let Some(pose) = own.filter(|_| !said_how) {
        film.on(who, |one| emit::pose(one, pose));
        return Some(0);
    }
    let (group, by_default) = pose_named(&name)?;
    let hold = match () {
        _ if line.args.has("once") => Plays::Once,
        _ if line.args.has("loop") => Plays::Loop,
        _ if line.args.has("hold") => Plays::Hold,
        _ => by_default,
    };
    let mut lasts = 0;
    for one in film.members(who) {
        // (An animation his sprite lacks: the nearest it has, else he stands, told.)
        let Some(group) = animation_had(film, &one, group, line.number) else {
            continue;
        };
        if hold != Plays::Loop {
            lasts = lasts.max(animation_frames(film, &one, group));
        }
        film.on(&one, |one| match hold {
            Plays::Once => emit::anim_times(one, group, 1),
            Plays::Hold => emit::anim(one, group, false, false),
            Plays::Loop => emit::anim(one, group, true, false),
        });
    }
    Some(lasts)
}

/// How many frames that animation of his sprite lasts (none known: 0).
fn animation_frames(film: &mut Film, who: &str, group: AnimId) -> i64 {
    let number = film.actor(who).and_then(|code| film_core::names::species(&code)?.parse::<u16>().ok());
    let index = u8::try_from(usize::from(group.0) + 5).ok();
    let ticks = number.zip(index).and_then(|key| film.tables.sheet_ticks.get(&key));
    ticks.map_or(0, |ticks| ticks.iter().map(|&tick| i64::from(tick)).sum())
}

/// For an animation a sprite may lack, the nearest ones to play instead,
/// in turn (most sprites have Hurt, Hop, Charge and Attack).
const NEAREST: [(&str, &[&str]); 65] = [
    ("Sit", &["Laying", "Sleep"]),
    ("Laying", &["Sleep"]),
    ("LookUp", &["Charge"]),
    ("Nod", &["Hop"]),
    ("DeepBreath", &["Nod", "Charge"]),
    ("Pose", &["Hop", "Charge"]),
    ("Cringe", &["Pain", "Hurt"]),
    ("LostBalance", &["Pain", "Hurt"]),
    ("Pain", &["Hurt"]),
    ("Faint", &["Sleep", "Hurt"]),
    ("Tumble", &["TumbleBack", "Hurt"]),
    ("TumbleBack", &["Tumble", "Hurt"]),
    ("Trip", &["Tumble", "Hurt"]),
    ("HitGround", &["Hop"]),
    ("LeapForth", &["Hop"]),
    ("Head", &["Attack"]),
    ("Pull", &["Charge"]),
    ("Wake", &["Hop"]),
    // (The community's own, past Sky's groups: each ends with one every sprite has.)
    ("Bow", &["Nod", "Hop"]),
    ("Dance", &["Twirl", "Rotate", "Hop"]),
    ("Twirl", &["Rotate", "Hop"]),
    ("Appeal", &["Pose", "Hop"]),
    ("Wave", &["Appeal", "Pose", "Hop"]),
    ("RaiseArms", &["Appeal", "Pose", "Hop"]),
    ("Withdraw", &["Cringe", "Pain", "Hurt"]),
    ("Shake", &["Wiggle", "Hop"]),
    ("Wiggle", &["Shake", "Hop"]),
    ("RearUp", &["Pose", "Charge"]),
    ("Hover", &["Float", "Idle"]),
    ("FlapAround", &["Hover", "Float", "Hop"]),
    ("Swell", &["DeepBreath", "Charge"]),
    ("Sing", &["Sound", "DeepBreath", "Nod", "Charge"]),
    ("Sound", &["Sing", "DeepBreath", "Charge"]),
    ("Yawn", &["DeepBreath", "Nod", "Charge"]),
    ("StandingUp", &["Wake", "Hop"]),
    ("Punch", &["Jab", "Attack"]),
    ("Jab", &["Punch", "Attack"]),
    ("Uppercut", &["Punch", "Attack"]),
    ("Stomp", &["Rumble", "HitGround", "Hop"]),
    ("Rumble", &["Stomp", "Charge"]),
    ("TailWhip", &["Attack"]),
    ("Lick", &["Eat", "Attack"]),
    ("SpAttack", &["Charge"]),
    ("Emit", &["SpAttack", "Charge"]),
    ("Shock", &["SpAttack", "Charge"]),
    ("Gas", &["Shoot", "Charge"]),
    ("Kick", &["Attack"]),
    ("Strike", &["Attack"]),
    ("QuickStrike", &["Kick", "Attack"]),
    ("MultiStrike", &["Double", "Attack"]),
    ("Slam", &["Attack"]),
    ("Bite", &["Attack"]),
    ("Scratch", &["MultiScratch", "Attack"]),
    ("MultiScratch", &["Scratch", "Attack"]),
    ("Slice", &["Swing", "Attack"]),
    ("Chop", &["Swing", "Attack"]),
    ("Slap", &["Swing", "Attack"]),
    ("Ricochet", &["Attack"]),
    ("Roar", &["Charge"]),
    ("Cry", &["Pain", "Hurt"]),
    ("Fainted", &["Faint", "Laying", "Sleep"]),
    ("Injured", &["Pain", "Hurt"]),
    ("CarefulWalk", &["Walk"]),
    ("DigIn", &["Sink", "Hurt"]),
    ("DigOut", &["HitGround", "Hop"]),
];

/// The animation someone plays for that one: itself if his sprite has it
/// (or his sheets are not known), else the nearest he has; none, told: he
/// stands.
pub fn animation_had(film: &mut Film, who: &str, group: AnimId, number: usize) -> Option<AnimId> {
    let Some(code) = film.actor(who) else {
        return Some(group);
    };
    let has = |film: &Film, group: AnimId| film.has_animation(&code, group.0).unwrap_or(true);
    if has(film, group) {
        return Some(group);
    }
    let name = scenes::vocabulary::POKEMON.animations.iter().find(|(_, at)| *at == usize::from(group.0)).map_or("that", |(name, _)| *name);
    let nearest = NEAREST.iter().find(|(said, _)| *said == name).map_or(&[][..], |(_, nearest)| *nearest);
    if let Some(instead) = nearest.iter().filter_map(|name| emit::anim_of(name)).find(|instead| has(film, *instead)) {
        return Some(instead);
    }
    film.remark(number, format!("{who} has no {name} animation: he stays standing"));
    None
}

/// `pikachu sleep off`: awake, his Wake animation.
fn woke(film: &mut Film, line: &Line) {
    let who = film_core::verbs::who_said(line);
    film.on(&who, |one| emit::status(one, None));
    match emit::anim_of("Wake") {
        Some(group) => film.on(&who, |one| emit::anim_times(one, group, 1)),
        None => film.on(&who, |one| emit::pose(one, Pose::Idle)),
    }
    film.wait_frames(40, line.wait);
}

/// `pikachu hurt [hard] [back 12]`: his Pain animation, knocked back the
/// way he looks; hard: further, the view shaking.
fn hurt(film: &mut Film, line: &Line) {
    let who = film_core::verbs::who_said(line);
    let hard = line.args.has("hard");
    let back = line.args.number("n").unwrap_or(if hard { 20.0 } else { 8.0 });
    // (His pain first, played as he is knocked back: the DS plays its beats one after the other.)
    match emit::anim_of("Pain") {
        Some(group) => film.on(&who, |one| emit::anim_times(one, group, 1)),
        None => film.not_a("Pain", "an animation of the game"),
    }
    film.on(&who, |one| emit::recoil(one, one, back));
    if hard {
        film.beat(emit::quake(3.0, 16.0));
        film.sound("jolt");
    }
    film.wait_frames(if hard { 32 } else { 24 }, line.wait);
}

/// So long as a line's tremble lasts, until told off.
const LASTING: f32 = 1_000_000.0;

/// `pikachu tremble`, `pikachu tremble off`.
fn trembled(film: &mut Film, line: &Line) {
    let frames = if line.args.has("off") { 0.0 } else { LASTING };
    film.on(&film_core::verbs::who_said(line), |one| emit::tremble(one, frames, 1.0));
}

/// `pikachu fall [over|back|trip]`: down and staying down.
fn fell(film: &mut Film, line: &Line) {
    let who = film_core::verbs::who_said(line);
    let anim = match () {
        _ if line.args.has("back") => "TumbleBack",
        _ if line.args.has("trip") => "Trip",
        _ => "Tumble",
    };
    match emit::anim_of(anim) {
        Some(group) => film.on(&who, |one| emit::anim(one, group, false, false)),
        None => film.not_a(anim, "an animation of the game"),
    }
    film.wait(14);
    film.sound("fall");
    film.wait_frames(30, line.wait);
}

/// `pikachu faint`: his Faint animation, held; `faint off`: up again.
fn fainted(film: &mut Film, line: &Line) {
    let who = film_core::verbs::who_said(line);
    let (anim, group_held) = if line.args.has("off") { ("Wake", false) } else { ("Faint", true) };
    match emit::anim_of(anim) {
        Some(group) if group_held => film.on(&who, |one| emit::anim(one, group, false, false)),
        Some(group) => film.on(&who, |one| emit::anim_times(one, group, 1)),
        None => film.not_a(anim, "an animation of the game"),
    }
    film.wait_frames(40, line.wait);
}

/// The frames a line of an emote lasts.
const BALLOON: i64 = 40;

/// An emote balloon of the game over someone, its sound unless `silent`.
fn balloon(film: &mut Film, who: &str, kind: &str, sound: bool) -> bool {
    let Some((_, id, heard)) = EMOTES.iter().find(|(name, ..)| *name == kind) else {
        return false;
    };
    film.on(who, |one| emit::emote(one, EmoteId(*id), Some(60.0)));
    match kind {
        "anger" => film_core::groups::aura::moved(film, who, film_core::groups::aura::Mood::Angry),
        "sweat" | "shock" => film_core::groups::aura::moved(film, who, film_core::groups::aura::Mood::Scared),
        _ => {}
    }
    if let Some(heard) = heard.filter(|_| sound) {
        film.sound(heard);
    }
    true
}

/// `pikachu emote exclaim [silent]`, `pikachu emote off`; a name of before
/// (`surprise`, `tears`) is the older word's.
fn emoted(film: &mut Film, line: &Line) -> bool {
    if !line.args.has("who") {
        return false;
    }
    let who = film_core::verbs::who_said(line);
    if line.args.has("off") {
        film.on(&who, |one| emit::emote(one, EmoteId(0), None));
        return true;
    }
    let kind = plain(line.args.word("kind").unwrap_or_default());
    if !balloon(film, &who, &kind, !line.args.has("silent")) {
        return false;
    }
    // (A moment to see it, as the game waits after one.)
    film.wait_frames(BALLOON, line.wait);
    true
}

/// `pikachu walk to rock backward`: his back to where he goes, stepping
/// (his Walk animation) as he slides there, in so long (a second otherwise).
pub fn backward(film: &mut Film, line: &Line, who: &str, spot: Spot) {
    let frames = line.args.frames("time").unwrap_or(60) as f32;
    let to = found(film, who, spot, &["apart"]);
    film.on_at(who, to.clone(), emit::look_at_point);
    film.on(who, |one| Beat::Body(BodyBeat::TurnAround(one)));
    if let Some(group) = emit::anim_of("Walk") {
        film.on(who, |one| emit::anim(one, group, true, false));
    }
    film.on_at(who, to, |one, at| emit::go_point(one, at, frames, true));
    film.on(who, emit::wait_for);
    film.on(who, |one| emit::pose(one, Pose::Idle));
    let _ = line.wait;
}

/// Each word played only for a line its own form read (who said, or `box
/// auto`): another family's line, read by none of its forms, is not its own.
macro_rules! read_by_its_form {
    ($($read:ident => $play:ident),* $(,)?) => {
        $(fn $read(film: &mut Film, line: &Line) -> bool {
            if !line.args.has("who") && !line.args.has("auto") {
                return false;
            }
            $play(film, line);
            true
        })*
    };
}

read_by_its_form! {
    read_box_auto => box_auto,
    read_vanished => vanished,
    read_shifted => shifted,
    read_jumped => jumped,
    read_stops_following => stops_following,
    read_stops => stops,
    read_fled => fled,
    read_stops_wandering => stops_wandering,
    read_looked_around => looked_around,
    read_nodded => nodded,
    read_shook_head => shook_head,
    read_woke => woke,
    read_hurt => hurt,
    read_trembled => trembled,
    read_fell => fell,
    read_fainted => fainted,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every gesture word is a pose of its name, of an animation the table names.
    #[test]
    fn each_gesture_word_is_a_pose() {
        let gestures: Vec<&str> = WORDS.iter().filter(|word| word.forms == GESTURE_FORMS).map(|word| word.word).collect();
        assert!(gestures.len() >= 20, "{gestures:?}");
        for word in gestures {
            assert!(pose_named(word).is_some(), "{word}: no pose of that name, or no animation of its");
        }
    }

    /// The nearest of each of the community's animations ends with one every sprite has, so a gesture never stays standing.
    #[test]
    fn the_community_s_animations_fall_back_on_a_shared_one() {
        // (assets::tables::NAMED_GROUPS: the first of the community's own.)
        const COMMUNITY: u16 = 60;
        let shared = ["Walk", "Attack", "Sleep", "Hurt", "Idle", "Hop", "Charge"];
        for (_, anim, _) in POSES.iter().filter(|(_, anim, _)| emit::anim_of(anim).is_some_and(|group| group.0 >= COMMUNITY)) {
            let nearest = NEAREST.iter().find(|(name, _)| name == anim).map_or(&[][..], |(_, nearest)| *nearest);
            assert!(nearest.last().is_some_and(|last| shared.contains(last)), "{anim}: {nearest:?}");
            assert!(nearest.iter().all(|name| emit::anim_of(name).is_some()), "{anim}: {nearest:?}");
        }
    }
}
