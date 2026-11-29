//! Who speaks out of sight as its line shows: off the screen, or behind
//! the dialogue box.

use super::*;

/// Why who speaks is not seen as the line shows, if it is not: off the
/// screen, or behind the dialogue box. Nothing for who is not on the
/// stage, hidden, or a dark screen; nor before the scene has a view.
/// How much of someone is hidden, of 1: points of its picture (its middle
/// part across, all of it up and down) under the place's upper layer as it
/// covers it, or in the picture of one drawn after it not of its group.
pub(super) fn hidden_share(stage: &Stage, who: Who) -> f32 {
    const ACROSS: usize = 5;
    let Some(actor) = stage.cast.get(&who) else { return 0.0 };
    // (Its pixels as drawn, in the air as high as it is; across, its middle.)
    let box_of = |one: &crate::stage::Actor| {
        let [left, top, right, bottom] = one.drawn_box?.map(|side| side * one.looks.scale);
        let feet = one.position - Vec2::new(0.0, one.shown_height() - one.sunk);
        let inset = (right - left) * 0.15;
        Some((feet + Vec2::new(left + inset, top), feet + Vec2::new(right - inset, bottom)))
    };
    let Some((low, high)) = box_of(actor) else { return 0.0 };
    let order = stage.bodies_in_order(|_| false);
    let Some(mine) = order.iter().position(|drawn| *drawn == crate::stage::Drawn::Body(who)) else { return 0.0 };
    let group = stage.drawn_root(who);
    let after: Vec<(Vec2, Vec2)> = order[mine + 1..]
        .iter()
        .filter_map(|drawn| match drawn {
            crate::stage::Drawn::Body(other) | crate::stage::Drawn::Front(other, _) => Some(*other),
            _ => None,
        })
        .filter(|other| stage.drawn_root(*other) != group)
        .filter_map(|other| stage.cast.get(&other))
        .filter(|other| other.attributes & attribute::HIDDEN == 0 && other.shown_opacity() > 0.5)
        .filter_map(box_of)
        .collect();
    let (feet, over) = (stage.sorted_feet(who), stage.over_place_upper(who));
    let covered = |at: Vec2| {
        (!over && stage.place.upper.as_ref().is_some_and(|upper| upper.covers(at, feet)))
            || after.iter().any(|(low, high)| at.x >= low.x && at.x <= high.x && at.y >= low.y && at.y <= high.y)
    };
    let points: Vec<Vec2> = (0..ACROSS)
        .flat_map(|x| (0..ACROSS).map(move |y| (x, y)))
        .map(|(x, y)| low + (high - low) * Vec2::new((x as f32 + 0.5) / ACROSS as f32, (y as f32 + 0.5) / ACROSS as f32))
        .collect();
    points.iter().filter(|at| covered(**at)).count() as f32 / points.len() as f32
}

pub(super) fn out_of_sight(stage: &Stage, focus: Option<Vec2>, who: Who, text: &str) -> Option<diagnostics::Said> {
    let focus = focus?;
    let actor = stage.cast.get(&who).filter(|actor| actor.looks.opacity > 0.1)?;
    if stage.light.fade.level > 0.5 {
        return None;
    }
    let zoom = stage.view.closeness();
    let on_screen = (actor.position - focus) * zoom;
    let words: String = without_tags(text).chars().filter(|c| *c != '\n').take(30).collect();
    if on_screen.x.abs() > HALF.x + 8.0 || on_screen.y < -HALF.y + HEAD || on_screen.y > HALF.y + 8.0 {
        let side = super::side(actor.position, focus, zoom);
        return Some(told!("{} speaks out of the picture, {} (“{}”) → camera on {}", who, side, words.trim(), who));
    }
    // (Its feet low enough that the box hides most of it, wherever the box is.)
    let hidden = match stage.words.box_top {
        true => on_screen.y < -HALF.y + crate::stage::BOX_HIGH + HEAD_IN_THE_BOX,
        false => on_screen.y > HALF.y - crate::stage::BOX_HIGH + FEET_IN_THE_BOX,
    };
    if hidden {
        return Some(told!("{} speaks hidden by the dialogue box (“{}”) → box top, or move them up in the picture", who, words.trim()));
    }
    None
}
