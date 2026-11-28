//! What a film reads on the stage, as it is now (the registry's
//! `Readable`s whose source is the scene, or the sprite's points kept on
//! it): someone's or something's (`read`), the camera's (`read_camera`), the
//! place's (`read_place`).

use super::*;
use crate::props::Reading;

/// What shows of the place on the console's screen, in pixels.
const SCREEN: Vec2 = Vec2::new(256.0, 192.0);
/// How wide one is taken to be when what shows of it is not said.
const USUAL_WIDTH: f32 = 16.0;

impl Stage {
    /// A property of someone or something of the stage, by its name in the
    /// registry (`head`, `velocity`, `holds`…); none if it is not there, or
    /// the property is not one the stage keeps.
    pub fn read(&self, who: Who, name: &str) -> Option<Reading> {
        let actor = self.cast.get(&who)?;
        let scale = actor.looks.scale;
        let facing = facing(actor.direction);
        let width = actor.drawn.map_or(USUAL_WIDTH, |drawn| drawn.x) * scale;
        let feet = actor.shown_at() - Vec2::new(0.0, actor.shown_height() - actor.sunk);
        let flip = if actor.flipped { -1.0 } else { 1.0 };
        let hand = |at: usize| actor.body.map(|body| feet + body.now[at] * Vec2::new(flip, 1.0) * scale);
        let centre = || match (actor.body, actor.drawn) {
            (None, Some(drawn)) => Some(feet - Vec2::new(0.0, drawn.y * scale / 2.0)),
            _ => self.body_point(who, BodyPart::Middle),
        };
        let moving = actor.way.left > 0.0 || !actor.way.route.is_empty();
        let them = |of: &dyn Fn(&Actor) -> bool| self.cast.iter().filter(|(_, other)| of(other)).map(|(them, _)| *them).collect::<Vec<Who>>();
        Some(match name {
            "feet" => Reading::Point(actor.position),
            "x" => Reading::Number(f64::from(actor.position.x)),
            "y" => Reading::Number(f64::from(actor.position.y)),
            "height" => Reading::Number(f64::from(actor.shown_height())),
            "head" => Reading::Point(self.body_point(who, BodyPart::Head)?),
            "hands" => Reading::Point(self.body_point(who, BodyPart::Hands)?),
            "left_hand" => Reading::Point(hand(1).or_else(|| self.body_point(who, BodyPart::Hands))?),
            "right_hand" => Reading::Point(hand(2).or_else(|| self.body_point(who, BodyPart::Hands))?),
            "centre" | "middle" => Reading::Point(centre()?),
            "top" => Reading::Number(f64::from(self.body_point(who, BodyPart::Top)?.y)),
            "mouth" => Reading::Point(self.body_point(who, BodyPart::Head)? + facing * width / 4.0),
            "back" => Reading::Point(centre()? - facing * width / 4.0),
            "belly" => Reading::Point(centre()? + facing * width / 4.0),
            "width" => Reading::Number(f64::from(actor.drawn?.x * scale)),
            "tall" => Reading::Number(f64::from(actor.drawn?.y * scale)),
            "size" => Reading::Point(actor.drawn? * scale),
            "facing" => Reading::Number(f64::from(actor.direction)),
            "speed" => Reading::Number(f64::from(actor.way.pace * 60.0)),
            "moving" => Reading::Bool(moving),
            "velocity" => Reading::Point(match moving {
                true => (actor.way.to - actor.position).normalize_or_zero() * actor.way.pace * 60.0,
                false => Vec2::ZERO,
            }),
            "going_to" => Reading::Point(match moving {
                true => actor.way.route.back().copied().unwrap_or(actor.way.to),
                false => actor.position,
            }),
            "holds" => Reading::Who(them(&|other| other.habits.carried_by == Some(who) && other.habits.held).first().copied()),
            "mount" => Reading::Who(actor.habits.carried_by.filter(|_| actor.habits.rides.is_some())),
            "riders" => Reading::Many(them(&|other| other.habits.carried_by == Some(who) && other.habits.rides.is_some())),
            "carries" => Reading::Many(them(&|other| other.habits.carried_by == Some(who))),
            "carried_by" | "holder" => Reading::Who(actor.habits.carried_by),
            "visible" => Reading::Bool(actor.seen()),
            "opacity" => Reading::Number(f64::from(actor.looks.opacity)),
            "flying" => Reading::Bool(self.place.flying.contains(&who) || (actor.body.is_none() && actor.air.arc.is_some())),
            "swimming" => Reading::Bool(self.place.swimming.contains(&who)),
            "sunk" => Reading::Number(f64::from(actor.sunk)),
            _ => return None,
        })
    }

    /// Where the view is told to be: on someone, at a point, else the
    /// place's middle.
    fn view_centre(&self) -> Vec2 {
        match &self.view.camera {
            Some(Cam::At(at)) => at.vec2(),
            Some(Cam::Who(who)) => self.cast.get(who).map_or(self.place.middle, |actor| actor.position),
            None => self.place.middle,
        }
    }

    /// A property of the camera, by its name in the registry.
    pub fn read_camera(&self, name: &str) -> Option<Reading> {
        let zoom = self.view.zoom.now.max(0.01);
        Some(match name {
            "centre" => Reading::Point(self.view_centre()),
            "zoom" => Reading::Number(f64::from(zoom)),
            "view" => {
                let seen = SCREEN / zoom;
                let corner = self.view_centre() - seen / 2.0;
                Reading::Area([corner.x, corner.y, seen.x, seen.y])
            }
            "follows" => Reading::Who(match &self.view.camera {
                Some(Cam::Who(who)) => Some(*who),
                _ => None,
            }),
            "gliding" => Reading::Bool(self.view.pan.is_some()),
            "shaking" => Reading::Bool(self.view.quake.is_some() || self.view.shake.strength > 0.0),
            _ => return None,
        })
    }

    /// A property of the place, by its name in the registry, given the
    /// points it takes (`ground_at(p)`, `path(a, b)`).
    pub fn read_place(&self, name: &str, given: &[Vec2]) -> Option<Reading> {
        let ground = self.place.ground.as_ref();
        let size = ground.map_or(self.place.middle * 2.0, Ground::size);
        let first = given.first().copied();
        Some(match name {
            "size" => Reading::Point(size),
            "width" => Reading::Number(f64::from(size.x)),
            "height" => Reading::Number(f64::from(size.y)),
            "centre" => Reading::Point(size / 2.0),
            "ground_at" => Reading::Text(if ground?.blocked(first?, 0) { "wall" } else { "walk" }.to_string()),
            "walkable" => Reading::Bool(!ground?.blocked(first?, 0)),
            "free_near" => Reading::Point(ground?.free(first?)),
            "path" => Reading::Points(ground?.route(first?, *given.get(1)?)?),
            "spots" => {
                let mut spots: Vec<(&String, &Vec2)> = self.place.spots.iter().collect();
                spots.sort_by(|a, b| a.0.cmp(b.0));
                Reading::Points(spots.into_iter().map(|(_, at)| *at).collect())
            }
            "entrances" | "exits" => Reading::Points(self.place.entrances.iter().map(|(_, at)| *at).collect()),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_stands_on_the_stage_is_read_as_it_is() {
        let mut stage = Stage::default();
        let (pikachu, apple) = (Who::Monster(25), Who::Item { item: 70, copy: 0 });
        stage.put(pikachu, Vec2::new(100.0, 80.0), 1);
        stage.put(apple, Vec2::new(40.0, 60.0), 1);
        assert_eq!(stage.read(pikachu, "x"), Some(Reading::Number(100.0)));
        assert_eq!(stage.read(pikachu, "feet"), Some(Reading::Point(Vec2::new(100.0, 80.0))));
        assert_eq!(stage.read(pikachu, "moving"), Some(Reading::Bool(false)));
        assert_eq!(stage.read(pikachu, "velocity"), Some(Reading::Point(Vec2::ZERO)));
        assert_eq!(stage.read(pikachu, "holds"), Some(Reading::Who(None)));
        assert_eq!(stage.read(pikachu, "nothing"), None);
        stage.cast.get_mut(&pikachu).expect("put").go(Vec2::new(160.0, 80.0), 30.0, false);
        assert_eq!(stage.read(pikachu, "moving"), Some(Reading::Bool(true)));
        assert_eq!(stage.read(pikachu, "going_to"), Some(Reading::Point(Vec2::new(160.0, 80.0))));
        stage.cast.get_mut(&apple).expect("put").habits.carried_by = Some(pikachu);
        stage.cast.get_mut(&apple).expect("put").habits.held = true;
        assert_eq!(stage.read(pikachu, "holds"), Some(Reading::Who(Some(apple))));
        assert_eq!(stage.read(apple, "holder"), Some(Reading::Who(Some(pikachu))));
        assert_eq!(stage.read_camera("zoom"), Some(Reading::Number(1.0)));
        stage.place.ground = Some(Ground::new(vec![vec![false, true]; 3]));
        assert_eq!(stage.read_place("size", &[]), Some(Reading::Point(Vec2::new(16.0, 24.0))));
        assert_eq!(stage.read_place("ground_at", &[Vec2::new(12.0, 4.0)]), Some(Reading::Text("wall".to_string())));
        assert_eq!(Reading::Bool(true).numbers(), Some((1.0, 0.0)));
    }
}
