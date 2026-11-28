//! What a line reads as it plays (`get`): any property of the registry
//! (`props::READABLE`) whose value is the scene's, on someone or something
//! ([`Of::Who`]), the camera, the place, a vector worked out, or a list kept
//! by an earlier `get`. Read on the stage as it is at that frame: a name in
//! a line is a live reference, read anew each time the line plays.
//!
//! A value is kept in the director's numbers and words, one way for each
//! type ([`keep`]):
//!
//! | Type | Kept as |
//! |---|---|
//! | number, bool, distance, duration | `v` (a yes is 1) |
//! | point, vector | `v_x`, `v_y` |
//! | area | `v_x`, `v_y`, `v_w`, `v_h` |
//! | text | the words `v` |
//! | someone (or none) | `v`, his number (`Who::number`), [`NOBODY`] for none |
//! | a list | `v_count`, then each `v_1`, `v_2`… kept as its type |

use std::collections::{BTreeMap, HashMap};

use glam::Vec2;

use crate::props::Reading;
use crate::stage::Stage;
use crate::who::Who;

/// The number kept for no one (a `holds` of empty hands).
pub const NOBODY: f64 = i32::MIN as f64;

/// What a value is read on.
#[derive(Clone, Debug, PartialEq)]
pub enum Of {
    Who(Who),
    Camera,
    Place,
    /// A vector (or a point) given by its two numbers.
    Vector,
    /// A list kept before, by its name.
    List(String),
}

/// What a property is given (`front(20px)`, `ground_at(p)`, `direction_to(b)`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Given {
    Number(f64),
    Who(Who),
}

impl Given {
    fn number(self) -> Option<f32> {
        match self {
            Given::Number(number) => Some(number as f32),
            Given::Who(_) => None,
        }
    }
}

/// The points given: two numbers each.
fn points(given: &[Given]) -> Vec<Vec2> {
    given.chunks(2).filter_map(|pair| Some(Vec2::new(pair.first()?.number()?, pair.get(1)?.number()?))).collect()
}

impl Stage {
    /// A property of what it is read on, given what it takes, as the stage
    /// is now (a list's: as `get` kept it, in `vars` and `texts`).
    pub fn query(&self, of: &Of, name: &str, given: &[Given]) -> Option<Reading> {
        match of {
            Of::Who(who) => self.query_who(*who, name, given),
            Of::Camera => match name {
                "sees" => {
                    let at = points(given).first().copied()?;
                    Some(Reading::Bool(self.in_view(at)))
                }
                "to_screen" => {
                    let at = points(given).first().copied()?;
                    let Some(Reading::Area([x, y, w, _])) = self.read_camera("view") else { return None };
                    let zoom = 256.0 / w.max(1.0);
                    Some(Reading::Point(((at - Vec2::new(x, y)) * zoom).round()))
                }
                _ => self.read_camera(name),
            },
            Of::Place => self.read_place(name, &points(given)),
            Of::Vector => vector(name, given),
            Of::List(_) => None,
        }
    }

    fn query_who(&self, who: Who, name: &str, given: &[Given]) -> Option<Reading> {
        let actor = self.cast.get(&who)?;
        let ahead = crate::stage::facing(actor.direction);
        let far = || given.first().and_then(|given| given.number()).unwrap_or(16.0);
        let showing = || actor.showing;
        Some(match name {
            "front" => Reading::Point(actor.position + ahead * far()),
            "behind" => Reading::Point(actor.position - ahead * far()),
            // (Its left as it faces: a quarter turn from where it looks, y downwards.)
            "left" => Reading::Point(actor.position + Vec2::new(ahead.y, -ahead.x) * far()),
            "right" => Reading::Point(actor.position + Vec2::new(-ahead.y, ahead.x) * far()),
            "direction_to" => {
                let to = match given {
                    [Given::Who(other)] => self.cast.get(other)?.position,
                    _ => points(given).first().copied()?,
                };
                Reading::Point((to - actor.position).normalize_or_zero())
            }
            "on_screen" => Reading::Bool(self.in_view(actor.position)),
            // (Who it is: kept as a number, `let h = squad.first`.)
            "itself" => Reading::Who(Some(who)),
            // (The share of its life its bar shows: whole when it has none.)
            "life" => Reading::Number(f64::from(actor.bar.unwrap_or(1.0))),
            "animation" => Reading::Number(showing()?.animation as f64),
            "frame" => Reading::Number(showing()?.step as f64 + 1.0),
            "frames" => Reading::Number(showing()?.steps as f64),
            "hit_frame" => Reading::Number(showing()?.hit_step? as f64 + 1.0),
            "hit_at" => Reading::Number(f64::from(showing()?.hit_at?)),
            _ => return self.read(who, name),
        })
    }

    /// Whether a point of the place is in the camera's view.
    pub fn in_view(&self, at: Vec2) -> bool {
        matches!(self.read_camera("view"), Some(Reading::Area([x, y, w, h])) if at.x >= x && at.x <= x + w && at.y >= y && at.y <= y + h)
    }
}

/// A vector's (or a point's) property, given its two numbers (and an angle
/// in degrees, `turned`).
fn vector(name: &str, given: &[Given]) -> Option<Reading> {
    let v = points(given).first().copied()?;
    Some(match name {
        "x" => Reading::Number(f64::from(v.x)),
        "y" => Reading::Number(f64::from(v.y)),
        "length" => Reading::Number(f64::from(v.length())),
        "direction" => Reading::Point(v.normalize_or_zero()),
        // (Clockwise on the screen, y downwards.)
        "turned" => Reading::Point(Vec2::from_angle(given.get(2)?.number()?.to_radians()).rotate(v)),
        _ => return None,
    })
}

/// The kept list's property (`count`, `first`, `item(i)`, `nearest(p)`,
/// `farthest(p)`), read in what `keep` kept.
pub fn list_query(list: &str, name: &str, given: &[Given], vars: &BTreeMap<String, f64>, texts: &HashMap<String, String>) -> Option<Kept> {
    let count = vars.get(&format!("{list}_count")).copied()? as usize;
    let item = |at: usize| -> Option<Kept> {
        let base = format!("{list}_{at}");
        Some(match (texts.get(&base), vars.get(&format!("{base}_x")), vars.get(&base)) {
            (Some(text), ..) => Kept::Text(text.clone()),
            (_, Some(x), _) => Kept::Point(Vec2::new(*x as f32, vars.get(&format!("{base}_y")).copied().unwrap_or(0.0) as f32)),
            (_, _, Some(number)) => Kept::Number(*number),
            _ => return None,
        })
    };
    let point_of = |kept: &Kept| match kept {
        Kept::Point(at) => Some(*at),
        _ => None,
    };
    match name {
        "count" => Some(Kept::Number(count as f64)),
        "first" => item(1),
        "last" => item(count),
        "item" => item(given.first()?.number()?.round() as usize),
        "nearest" | "farthest" => {
            let to = points(given).first().copied()?;
            let mut each: Vec<(f32, Kept)> = (1..=count).filter_map(item).filter_map(|kept| Some((point_of(&kept)?.distance(to), kept))).collect();
            each.sort_by(|a, b| a.0.total_cmp(&b.0));
            match name {
                "nearest" => each.into_iter().next().map(|(_, kept)| kept),
                _ => each.into_iter().last().map(|(_, kept)| kept),
            }
        }
        _ => None,
    }
}

/// One value of a list, as it was kept.
#[derive(Clone, Debug, PartialEq)]
pub enum Kept {
    Number(f64),
    Point(Vec2),
    Text(String),
}

/// A value read kept under a name, one way for each type (see the module).
pub fn keep(var: &str, read: &Reading, vars: &mut BTreeMap<String, f64>, texts: &mut HashMap<String, String>) {
    let mut number = |name: String, value: f64| _ = vars.insert(name, value);
    match read {
        Reading::Number(value) => number(var.to_string(), *value),
        Reading::Bool(yes) => number(var.to_string(), f64::from(u8::from(*yes))),
        Reading::Point(at) => {
            number(format!("{var}_x"), f64::from(at.x));
            number(format!("{var}_y"), f64::from(at.y));
        }
        Reading::Area([x, y, w, h]) => {
            for (side, value) in [("x", x), ("y", y), ("w", w), ("h", h)] {
                number(format!("{var}_{side}"), f64::from(*value));
            }
        }
        Reading::Who(who) => number(var.to_string(), who.map_or(NOBODY, |who| who.number() as f64)),
        Reading::Text(text) => _ = texts.insert(var.to_string(), text.clone()),
        Reading::Texts(all) => {
            number(format!("{var}_count"), all.len() as f64);
            for (at, text) in all.iter().enumerate() {
                texts.insert(format!("{var}_{}", at + 1), text.clone());
            }
        }
        Reading::Many(all) => {
            number(format!("{var}_count"), all.len() as f64);
            for (at, who) in all.iter().enumerate() {
                number(format!("{var}_{}", at + 1), who.number() as f64);
            }
        }
        Reading::Points(all) => {
            number(format!("{var}_count"), all.len() as f64);
            for (at, point) in all.iter().enumerate() {
                number(format!("{var}_{}_x", at + 1), f64::from(point.x));
                number(format!("{var}_{}_y", at + 1), f64::from(point.y));
            }
        }
    }
}

/// A value of a list kept under a name (see `keep`).
pub fn keep_one(var: &str, kept: &Kept, vars: &mut BTreeMap<String, f64>, texts: &mut HashMap<String, String>) {
    let read = match kept {
        Kept::Number(number) => Reading::Number(*number),
        Kept::Point(at) => Reading::Point(*at),
        Kept::Text(text) => Reading::Text(text.clone()),
    };
    keep(var, &read, vars, texts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_kept_one_way_for_each_type_and_a_list_read_back() {
        let (mut vars, mut texts) = (BTreeMap::new(), HashMap::new());
        keep("p", &Reading::Point(Vec2::new(3.0, 4.0)), &mut vars, &mut texts);
        assert_eq!((vars["p_x"], vars["p_y"]), (3.0, 4.0));
        keep("h", &Reading::Who(None), &mut vars, &mut texts);
        assert_eq!(vars["h"], NOBODY);
        keep("ways", &Reading::Points(vec![Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0)]), &mut vars, &mut texts);
        let near = list_query("ways", "nearest", &[Given::Number(90.0), Given::Number(0.0)], &vars, &texts);
        assert_eq!(near, Some(Kept::Point(Vec2::new(100.0, 0.0))));
        assert_eq!(list_query("ways", "count", &[], &vars, &texts), Some(Kept::Number(2.0)));
        keep("types", &Reading::Texts(vec!["water".into()]), &mut vars, &mut texts);
        assert_eq!(list_query("types", "first", &[], &vars, &texts), Some(Kept::Text("water".into())));
    }

    #[test]
    fn vectors_are_worked_out() {
        let given = [Given::Number(3.0), Given::Number(4.0)];
        assert_eq!(vector("length", &given), Some(Reading::Number(5.0)));
        let Some(Reading::Point(turned)) = vector("turned", &[Given::Number(1.0), Given::Number(0.0), Given::Number(90.0)]) else { panic!() };
        assert!((turned - Vec2::new(0.0, 1.0)).length() < 1e-4, "{turned}");
    }

    #[test]
    fn what_stands_before_and_beside_one_is_read_where_it_faces() {
        let mut stage = Stage::default();
        let pikachu = Who::Monster(25);
        // (Facing down, 1: before it is below, its left to our right.)
        stage.put(pikachu, Vec2::new(100.0, 100.0), 1);
        assert_eq!(stage.query(&Of::Who(pikachu), "front", &[Given::Number(10.0)]), Some(Reading::Point(Vec2::new(100.0, 110.0))));
        assert_eq!(stage.query(&Of::Who(pikachu), "left", &[Given::Number(10.0)]), Some(Reading::Point(Vec2::new(110.0, 100.0))));
        let to = stage.query(&Of::Who(pikachu), "direction_to", &[Given::Number(100.0), Given::Number(50.0)]);
        assert_eq!(to, Some(Reading::Point(Vec2::new(0.0, -1.0))));
        assert_eq!(stage.query(&Of::Who(pikachu), "hit_frame", &[]), None);
    }
}
