//! The defects a film must never ship with (`SeenKind::strict`): someone
//! left off the picture without going, a bar of life over one fainted or
//! gone, a thing held over who holds it, an animation its sprite lacks.

use super::watch::*;
use super::*;

/// The frames a defect lasts before it is told: a flicker is not one.
const LASTS: u32 = 30;
/// How far someone has gone, since last in the picture, to have walked out
/// of it (the view going elsewhere is not him straying).
const WALKED_OUT: f32 = 24.0;
/// The share of its holder a thing held before it may hide.
const MOST_HIDDEN: f32 = 0.5;
/// How far up the screen one may slide on the ground (a step back, a
/// shove) before it looks like rising.
const CLIMB: f32 = 16.0;

/// Whether one of the cast is a body (not a thing, a picture, the camera).
fn body(who: &Who) -> bool {
    matches!(who, Who::Character(_) | Who::Monster(_) | Who::Another { .. })
}

/// A box of a picture as drawn on the place: left, top, right, bottom.
fn drawn_box(actor: &crate::stage::Actor, size: Vec2) -> (Vec2, Vec2) {
    let feet = actor.position - Vec2::new(0.0, actor.shown_height() - actor.sunk);
    (feet - Vec2::new(size.x / 2.0, size.y), feet + Vec2::new(size.x / 2.0, 0.0))
}

impl Watch {
    /// Each frame: the four defects.
    pub(super) fn defects(&mut self, stage: &Stage, centre: Vec2, line: i32) {
        self.strays(stage, centre, line);
        self.bars(stage, line);
        self.covered(stage, line);
        self.unanimated(stage, line);
        self.climbs(stage, line);
    }

    /// Someone sliding far up the screen with its feet on the ground (not
    /// carried, not flying): it rises for the eye, but is sorted, shadowed
    /// and covered by the place as one standing further back. Not a fighter
    /// while the fight is on: a blow's step back and its coming back to its
    /// place are the fight's.
    fn climbs(&mut self, stage: &Stage, line: i32) {
        let fighters = std::mem::take(&mut self.fighters);
        for (who, actor) in stage.cast.iter().filter(|(who, _)| !fighters.contains(who)) {
            let up = actor.position.y - actor.way.to.y;
            let sliding = actor.way.slide && actor.way.left > 0.0 && actor.air.height <= 0.0 && stage.drawn_with(*who).is_none();
            if sliding && up > CLIMB && up > 2.0 * (actor.way.to.x - actor.position.x).abs() {
                let up = up.round().to_string();
                let text = match who.is_thing() {
                    true => told!(
                        "a thing slides {} pixels up the screen on the ground: it is drawn as standing further back, behind the rest and the decor → <thing> rise <height> <time> (put object <thing> in <chest> first, to come out of it), or shift … high <height>",
                        up
                    ),
                    false => told!(
                        "{} slides {} pixels up the screen on the ground: it is drawn as standing further back, behind the rest and the decor → {} rise <height> <time>, shift … high <height>, or fly",
                        *who,
                        up,
                        *who
                    ),
                };
                self.tell(line, SeenKind::Climbs, format!("climbs {who} {line} {}", self.scene), text);
            }
        }
        self.fighters = fighters;
    }

    /// Someone seen in the picture who walked out of it and stays there, at
    /// rest, never gone: no exit, fade or smoke took him away.
    fn strays(&mut self, stage: &Stage, centre: Vec2, line: i32) {
        let zoom = stage.view.closeness();
        let half = HALF / zoom;
        let crowd = self.crowd.clone();
        for (who, actor) in stage.cast.iter().filter(|(who, _)| body(who) && !crowd.contains(who)) {
            let shown = actor.attributes & attribute::HIDDEN == 0 && actor.shown_opacity() > 0.5 && !actor.going() && !actor.carried();
            let off = actor.position - centre;
            let inside = off.x.abs() < half.x - 8.0 && off.y.abs() < half.y && off.y > -half.y + 8.0;
            if !shown || inside {
                if shown {
                    self.in_picture.insert(*who, actor.position);
                }
                self.walked_out.remove(who);
                self.strayed.remove(who);
                continue;
            }
            // (Out on its own feet, from in the picture: not put there, nor
            // left behind by the view.)
            if actor.busy() {
                if self.in_picture.get(who).is_some_and(|was| was.distance(actor.position) > WALKED_OUT) {
                    self.walked_out.insert(*who);
                }
                self.strayed.remove(who);
                continue;
            }
            if !self.walked_out.contains(who) {
                continue;
            }
            let frames = self.strayed.entry(*who).or_insert(0);
            *frames += 1;
            if *frames == LASTS * 2 {
                let text = told!(
                    "{} walked {} and stays there, never gone → {} exit (left, right, up, down), or vanish, or bring them back",
                    *who,
                    super::side(actor.position, centre, zoom),
                    *who
                );
                self.tell(line, SeenKind::Strays, format!("strays {who} {}", self.scene), text);
            }
        }
    }

    /// A bar of life still shown over one going (fading out, gone once
    /// there), or empty over one who fainted and lies there.
    fn bars(&mut self, stage: &Stage, line: i32) {
        for (who, actor) in &stage.cast {
            let shown = actor.attributes & attribute::HIDDEN == 0 && actor.shown_opacity() > 0.1;
            let wrong = shown && actor.bar.is_some_and(|share| actor.going() || share <= 0.0);
            let frames = self.barred.entry(*who).or_insert(0);
            *frames = if wrong { *frames + 1 } else { 0 };
            if *frames == LASTS * 2 {
                let text = told!("a bar of life stays over {}, who has fainted or is going → its bar off ({} bar off), and have them leave", *who, *who);
                self.tell(line, SeenKind::Bar, format!("bar {who} {}", self.scene), text);
            }
        }
    }

    /// A thing held before its holder that hides most of him, for half a
    /// second.
    fn covered(&mut self, stage: &Stage, line: i32) {
        for (what, thing) in &stage.cast {
            let Some(by) = thing.habits.carried_by.filter(|_| thing.habits.held) else {
                continue;
            };
            let Some(holder) = stage.cast.get(&by) else { continue };
            let (Some(size), Some(holder_size)) = (thing.drawn, holder.drawn) else { continue };
            let shown = thing.attributes & attribute::HIDDEN == 0 && thing.shown_opacity() > 0.5;
            // (Drawn after him, in front of him.)
            let before = stage.drawn_with(*what).is_some_and(|(_, rank)| rank != crate::base::Rank::Behind);
            let ((low, high), (holder_low, holder_high)) = (drawn_box(thing, size * thing.looks.scale), drawn_box(holder, holder_size * holder.looks.scale));
            let common = (high.min(holder_high) - low.max(holder_low)).max(Vec2::ZERO);
            let hidden = common.x * common.y / (holder_size.x * holder_size.y * holder.looks.scale * holder.looks.scale).max(1.0);
            let frames = self.hidden_by.entry(*what).or_insert(0);
            *frames = if shown && before && hidden > MOST_HIDDEN { *frames + 1 } else { 0 };
            if *frames == LASTS {
                let text = told!("what {} holds hides {} % of them → a smaller thing, or held aside", by, (hidden * 100.0).round().to_string());
                self.tell(line, SeenKind::Covered, format!("covered {by} {what} {}", self.scene), text);
            }
        }
    }

    /// An animation asked of someone that its sprite does not have, or a way
    /// of it with no steps: its idle shows, for half a second.
    fn unanimated(&mut self, stage: &Stage, line: i32) {
        for (who, actor) in &stage.cast {
            let lacks = actor.lacks.filter(|_| actor.attributes & attribute::HIDDEN == 0 && actor.shown_opacity() > 0.1);
            let frames = self.lacking.entry(*who).or_insert(0);
            *frames = if lacks.is_some() { *frames + 1 } else { 0 };
            if *frames == LASTS
                && let Some(index) = lacks
            {
                let text = told!(
                    "{} has no animation {} in its sprite (or none this way): its idle shows instead → another pose, or another sprite",
                    *who,
                    index.to_string()
                );
                self.tell(line, SeenKind::Unanimated, format!("unanimated {who} {index} {}", self.scene), text);
            }
        }
    }
}
