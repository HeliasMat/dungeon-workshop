//! The task machine's own rules, without a director: the order tasks are
//! stopped in, those a `cancel` names, each one's chance, the channels.

use super::*;
use crate::base::{Direction, Frames};
use crate::beat::{Beat, BodyBeat, FlowBeat, MotionBeat, Point};
use crate::who::Who;

fn passage(parent: Runner, label: &str, beat: usize) -> Spawn {
    let at = Mark { event: 0, scene: 0, beat };
    Spawn { parent, label: Some(label.to_string()), name: None, body: Body::Passage { at }, pause: 0.0, endless: false, from: at }
}

#[test]
fn a_task_stops_its_children_first_the_most_recent_first() {
    let mut tasks = Tasks::default();
    let outer = tasks.spawn(passage(None, "outer", 1));
    let first = tasks.spawn(passage(Some(outer), "first", 2));
    let second = tasks.spawn(passage(Some(outer), "second", 3));
    let inner = tasks.spawn(passage(Some(first), "inner", 4));
    assert_eq!(tasks.stopping(outer), [second, inner, first, outer]);
    assert_eq!(tasks.stopping(first), [inner, first]);
}

#[test]
fn a_cancel_names_the_outermost_of_those_it_picks() {
    let mut tasks = Tasks::default();
    let outer = tasks.spawn(passage(None, "a", 1));
    let _inner = tasks.spawn(passage(Some(outer), "a", 2));
    let other = tasks.spawn(Spawn { name: Some("chase".to_string()), ..passage(None, "b", 3) });
    let again = tasks.spawn(Spawn {
        body: Body::Again { between: 10.0, more: 0.0, beat: Beat::Flow(FlowBeat::Log("tick".into())) },
        endless: true,
        label: None,
        ..passage(None, "", 4)
    });
    assert_eq!(tasks.named("a"), [outer]);
    assert_eq!(tasks.named("chase"), [other]);
    assert_eq!(tasks.named("endless"), [again]);
    assert_eq!(tasks.named("again"), [again]);
    assert_eq!(tasks.named("all"), [outer, other, again]);
    assert!(tasks.named("nobody").is_empty());
}

#[test]
fn each_task_draws_its_own_chance() {
    let draws = |extra: bool| {
        let mut tasks = Tasks { seed: 7, ..Tasks::default() };
        let one = tasks.spawn(passage(None, "one", 5));
        if extra {
            let other = tasks.spawn(passage(None, "other", 9));
            let mut own = 0;
            tasks.draw(Some(other), &mut own, 100);
        }
        let mut own = 0;
        (0..4).map(|_| tasks.draw(Some(one), &mut own, 1000)).collect::<Vec<u32>>()
    };
    // (Another task, drawing too, changes nothing of this one's draws.)
    assert_eq!(draws(false), draws(true));
    // (Two started from the same line draw otherwise.)
    let mut tasks = Tasks::default();
    let (a, b) = (tasks.spawn(passage(None, "x", 2)), tasks.spawn(passage(None, "x", 2)));
    let mut own = 0;
    assert_ne!(tasks.draw(Some(a), &mut own, 1 << 15), tasks.draw(Some(b), &mut own, 1 << 15));
}

#[test]
fn an_order_overtakes_only_its_own_channel() {
    let (a, mut channels) = (Who::Character(1), Channels::default());
    let walk = Beat::Motion(MotionBeat::Walk { who: a, at: Point::at(glam::Vec2::new(10.0, 10.0)), run: false });
    let turn = Beat::Body(BodyBeat::Turn { who: a, direction: Direction::Left });
    assert_eq!(claims(&walk), [(a, Channel::Movement)]);
    assert_eq!(claims(&turn), [(a, Channel::Gaze)]);
    assert!(channels.take(a, Channel::Movement, Some(1), 3, 10).is_none());
    // (Another channel: nothing lost.)
    assert!(channels.take(a, Channel::Gaze, Some(2), 4, 10).is_none());
    assert!(!channels.lost(Some(1), a, Channel::Movement));
    // (The same channel, a frame later: overtaken, not told.)
    assert!(channels.take(a, Channel::Movement, Some(2), 5, 11).is_none());
    assert!(channels.lost(Some(1), a, Channel::Movement));
    // (In the same frame, from another course: told, both lines.)
    let told = channels.take(a, Channel::Movement, None, 6, 11).expect("told");
    assert_eq!((told.first, told.then, told.channel), (5, 6, Channel::Movement));
    // (Ordered again, it holds it again.)
    channels.take(a, Channel::Movement, Some(1), 7, 12);
    assert!(!channels.lost(Some(1), a, Channel::Movement));
    assert_eq!(channels.held_by(Some(1)), [(a, Channel::Movement)]);
    channels.release(Some(1));
    assert!(channels.held_by(Some(1)).is_empty());
    let _ = Frames(0.0);
}
