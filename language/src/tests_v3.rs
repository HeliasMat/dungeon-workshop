//! The language's v3 read (`PROPOSITION`'s steps 1 and 2): the blocks of
//! time, the lines stopped, the events, the units, records and lists.

use crate::ast::{ArgKind, DistanceUnit, Event, ExprKind, Kind, Opening, Stmt};
use crate::expr::{bare_path, expression, path_parts};
use crate::{formatted, parse};

const V3: &str = "scene: market agent guard pichu
race
  agent run to 300 200
  wait guard
end
do
  pichu run to 480 160 fast
  pichu exit via right
end & as off
track pichu
  run to 380 200 fast
  (bubble, happy): Faster!
end
whenever rocket hits meowth as hit
  meowth hurt back 10
end
when guard sees agent within 120px : guard emote exclaim
murkrow wander until murkrow sees agent
meowth chase pikachu within 3s
stop off
stop pichu
on stop
  gone crosshair
end
let plan = [target: meowth, shots: 3]
let near = villagers where it.x < 300 sorted by distance(it, boom)
let first = villagers nearest boom
let far = 5 tiles + 40px
let turn = 45deg
let g = new grenade
pikachu walk to meowth.back
rocket fly to (target.centre + way * 70) &
";

fn body() -> Vec<Stmt> {
    let parsed = parse(V3);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    parsed.file.scenes[0].body.clone()
}

fn opening(stmt: &Stmt) -> &Opening {
    match &stmt.kind {
        Kind::Block(block) => &block.opening,
        other => panic!("not a block: {other:?}"),
    }
}

#[test]
fn the_blocks_of_time_read() {
    let body = body();
    assert!(matches!(opening(&body[0]), Opening::Race));
    assert!(matches!(opening(&body[1]), Opening::Do));
    // (`end & as off`: the block beside, named.)
    assert_eq!(body[1].beside.as_ref().and_then(|beside| beside.named.as_ref()).map(|name| name.text.as_str()), Some("off"));
    assert!(matches!(opening(&body[2]), Opening::Track(who) if who.text == "pichu"));
    let Kind::Block(track) = &body[2].kind else { unreachable!() };
    assert!(matches!(&track.body[1].kind, Kind::Said(said) if said.who.text.is_empty() && said.manners.len() == 2));
    assert!(matches!(opening(&body[3]), Opening::Whenever(Event::Happens(happening)) if happening.verb.text == "hits"));
    assert!(matches!(opening(&body[4]), Opening::When(Event::Happens(happening))
        if happening.verb.text == "sees" && happening.other.as_ref().is_some_and(|other| other.text == "agent")
            && matches!(happening.measure.as_ref().map(|measure| &measure.kind), Some(ExprKind::Distance(120.0, DistanceUnit::Pixels)))));
    assert!(
        matches!(&body[5].kind, Kind::Until { line, event: Event::Happens(_), .. } if matches!(&line.kind, Kind::Call(call) if call.word.text == "murkrow"))
    );
    assert!(matches!(&body[6].kind, Kind::Within { limit, .. } if matches!(limit.kind, ExprKind::Duration(_))));
    // (`stop off`: what `as off` names; `stop pichu` stays the word.)
    assert!(matches!(&body[7].kind, Kind::Stop(name) if name.text == "off"));
    assert!(matches!(&body[8].kind, Kind::Call(call) if call.word.text == "stop"));
    assert!(matches!(opening(&body[9]), Opening::OnStop));
}

#[test]
fn records_lists_and_units_read() {
    let body = body();
    let value = |at: usize| match &body[at].kind {
        Kind::Let { value, .. } => value.clone(),
        other => panic!("not a let: {other:?}"),
    };
    assert!(matches!(value(10).kind, ExprKind::Record(fields) if fields.len() == 2));
    assert!(matches!(value(11).kind, ExprKind::SortedBy(list, _) if matches!(list.kind, ExprKind::Where(..))));
    assert!(matches!(value(12).kind, ExprKind::Nearest(..)));
    assert!(matches!(value(13).kind, ExprKind::Binary(_, left, _) if matches!(left.kind, ExprKind::Distance(40.0, DistanceUnit::Tiles))));
    assert!(matches!(value(14).kind, ExprKind::Angle(45.0)));
    assert!(matches!(value(15).kind, ExprKind::New(made) if made.text == "grenade"));
    // (A path with no braces, a calculation between parentheses.)
    let Kind::Call(walk) = &body[16].kind else { unreachable!() };
    assert!(bare_path(&walk.args[2].text, walk.args[2].span.start).is_some());
    let Kind::Call(fly) = &body[17].kind else { unreachable!() };
    assert!(matches!(&fly.args[2].kind, ArgKind::Value(value) if matches!(value.kind, ExprKind::Binary(..))));
    assert!(body[17].beside.is_some());
}

#[test]
fn paths_and_methods_read() {
    let read = |text: &str| expression(text, 0).expect(text);
    let (name, _, fields) = path_parts(&read("a.head.x")).map(|(name, span, fields)| (name.to_string(), span, fields.len())).expect("a path");
    assert_eq!((name.as_str(), fields), ("a", 2));
    assert!(matches!(read("v.turned(90deg)").kind, ExprKind::Method(_, name, args) if name.text == "turned" && args.len() == 1));
    assert!(bare_path("who.1", 0).is_none());
    assert!(bare_path("m25.1", 0).is_none());
    assert!(bare_path("pikachu", 0).is_none());
}

#[test]
fn the_v3_lines_are_written_back_as_they_read() {
    let once = formatted(V3);
    assert_eq!(formatted(&once), once);
    for line in [
        "end & as off",
        "  (bubble, happy): Faster!",
        "when guard sees agent within 120px : guard emote exclaim",
        "let far = 5 tiles + 40px",
        "rocket fly to (target.centre + way * 70) &",
        "stop off",
        "on stop",
        "track pichu",
    ] {
        assert!(once.contains(line), "“{line}” not in:\n{once}");
    }
}

#[test]
fn what_was_read_before_reads_the_same() {
    // (`track` with more words is the engine's command; `race` a name.)
    let parsed = parse("scene: beach a\ntrack rocket y / 40 150 out_quad\nwait race\nwhen a arrives : jump a\nwhen health(a) <= 5 or a.x > 3 : jump a\n");
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let body = &parsed.file.scenes[0].body;
    assert!(matches!(&body[0].kind, Kind::Call(call) if call.word.text == "track"));
    assert!(matches!(&body[1].kind, Kind::Call(call) if call.word.text == "wait"));
    assert!(matches!(opening(&body[2]), Opening::When(Event::Arrives(_))));
    assert!(matches!(opening(&body[3]), Opening::When(Event::Becomes(_))));
}

#[test]
fn a_block_is_named_at_its_end_as_at_its_opening() {
    // (`do … end as one`: a race's branch named at its end.)
    let parsed = parse("scene: beach a\nrace\n  do\n    wait 1s\n  end as one\n  wait 2s\nend\n");
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let Kind::Block(race) = &parsed.file.scenes[0].body[0].kind else { panic!("not a block") };
    let Kind::Block(branch) = &race.body[0].kind else { panic!("not a block") };
    assert_eq!(branch.named.as_ref().map(|name| name.text.as_str()), Some("one"));
    // (Written back at its opening; a block that takes no name, told.)
    assert!(formatted("scene: beach a\ndo\n  wait 1s\nend as one\n").contains("do as one"));
    let wrong = parse("scene: beach a\nif 1 = 1\n  wait 1s\nend as one\n");
    assert!(wrong.diagnostics.iter().any(|one| one.message.contains("names a “do” or a “race”")), "{:?}", wrong.diagnostics);
}

#[test]
fn a_call_in_a_line_s_place_is_its_value() {
    // (`halfway(nix, gus)`: one value, its spaces within; written back as is.)
    let parsed = parse("scene: beach a\na walk to halfway(a, b)\na walk to target.front(20px)\n");
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let Kind::Call(call) = &parsed.file.scenes[0].body[0].kind else { panic!("not a line") };
    assert!(matches!(&call.args.last().map(|arg| &arg.kind), Some(ArgKind::Value(value)) if matches!(value.kind, ExprKind::Call(..))), "{:?}", call.args);
    let Kind::Call(path) = &parsed.file.scenes[0].body[1].kind else { panic!("not a line") };
    assert!(matches!(path.args.last().map(|arg| &arg.kind), Some(ArgKind::Word)));
    assert!(formatted("scene: beach a\na walk to halfway(a, b)\n").contains("a walk to halfway(a, b)"));
}
