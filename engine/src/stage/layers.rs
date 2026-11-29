//! In what order a scene is drawn: the one account of it, for whoever draws
//! the stage. The picture is made of [`SHEETS`], from the furthest back;
//! among the bodies, each has its [`Layer`] and its depth.
//!
//! Each is drawn at its rank, a number, `z` ([`Sheet::z`], [`Layer::z`]):
//! [`Stage::drawing_order`] gives every sheet, every body and thing, every
//! picture and every halo, sorted by it, those of the same rank as they
//! come (the sheets' order, the bodies by their feet). Nothing told, it is
//! today's order; a node told a `z` (`prop a z 400`) goes where its number
//! puts it, over the dialogue box if it is higher ([`Sheet::Box`]).

use super::node::DEEPEST;
use super::*;

/// A sheet of a scene's picture. Whoever draws goes through [`SHEETS`] in
/// their order and draws each; it keeps no order of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    /// The place's lower layer, with its animations and palette cycles.
    Place,
    /// Its upper layer (tree crowns, roofs): over the ground, under everyone;
    /// it covers again who stands behind it (see `Bodies`).
    PlaceUpper,
    /// The light's colour, stronger on the place than on the cast.
    PlaceLight,
    /// Those of the stage by depth ([`Stage::in_drawing_order`]): each with
    /// its shadow, what it holds, a glint if it shines.
    Bodies,
    /// The fishing lines, over the cast: nobody stands on them.
    Lines,
    /// What moves throw.
    Shots,
    /// The statuses over heads, then emotes and effects (see `Emotes`).
    Statuses,
    Effects,
    /// The light's colour on the cast.
    CastLight,
    /// A thing shown large, over the scene.
    Large,
    /// A picture instead of the scene (`plan`, `scene: <image>`).
    Cutaway,
    /// A dungeon's name on a dark screen.
    Banner,
    /// What falls (rain, snow...), the spotlight or its lights, halos, the
    /// pictures put about, bolts, the ripples.
    Weather,
    Lights,
    Halos,
    Pictures,
    Bolts,
    Ripples,
    /// The particles in the game's pixels, the bars of life, the words
    /// rising, the bubbles, the film bands.
    Particles,
    Bars,
    Popups,
    Bubbles,
    Bands,
    /// The numbers of blows, in the game's digits.
    Digits,

    /// The screen without colours, then the fade.
    Grey,
    Fade,
    /// Over the fade: black coming from a side, the credits, a caption, the
    /// words kept on screen, a fight's log, the gauges, a dungeon's map.
    Wipe,
    Credits,
    Caption,
    Hud,
    Log,
    Gauges,
    Minimap,
    /// The dialogue box and its choices: drawn by whoever has the words,
    /// at its rank (see `Stage::drawing_order`).
    Box,
}

/// The sheets of a scene, from the furthest back.
pub const SHEETS: [Sheet; 34] = [
    Sheet::Place,
    Sheet::PlaceUpper,
    Sheet::PlaceLight,
    Sheet::Bodies,
    Sheet::Lines,
    Sheet::Shots,
    Sheet::Statuses,
    Sheet::Effects,
    Sheet::CastLight,
    Sheet::Large,
    Sheet::Cutaway,
    Sheet::Banner,
    Sheet::Weather,
    Sheet::Lights,
    Sheet::Halos,
    Sheet::Pictures,
    Sheet::Bolts,
    Sheet::Ripples,
    Sheet::Particles,
    Sheet::Bars,
    Sheet::Popups,
    Sheet::Bubbles,
    Sheet::Bands,
    Sheet::Digits,
    Sheet::Grey,
    Sheet::Fade,
    Sheet::Wipe,
    Sheet::Credits,
    Sheet::Caption,
    Sheet::Hud,
    Sheet::Log,
    Sheet::Gauges,
    Sheet::Minimap,
    Sheet::Box,
];

/// Between the ranks of two sheets one after the other.
const Z_STEP: f32 = 10.0;

impl Sheet {
    /// Drawn on the game's own grid of pixels (words, bubbles, digits), not
    /// in all the screen's: what is drawn so goes over what was drawn in the
    /// screen's pixels before it.
    pub fn in_game_pixels(self) -> bool {
        matches!(
            self,
            Sheet::Banner
                | Sheet::Weather
                | Sheet::Lights
                | Sheet::Halos
                | Sheet::Pictures
                | Sheet::Bolts
                | Sheet::Ripples
                | Sheet::Particles
                | Sheet::Bars
                | Sheet::Popups
                | Sheet::Bubbles
                | Sheet::Bands
                | Sheet::Digits
                | Sheet::Wipe
                | Sheet::Credits
                | Sheet::Caption
                | Sheet::Hud
                | Sheet::Log
                | Sheet::Gauges
                | Sheet::Minimap
                | Sheet::Box
        )
    }

    /// Its rank: ten more than the one before it, the bodies' at 0 (the
    /// place -30, the pictures 120, the fade 230, the box 310).
    pub fn z(self) -> f32 {
        let at = SHEETS.iter().position(|sheet| *sheet == self).unwrap_or(0) as f32;
        let bodies = SHEETS.iter().position(|sheet| *sheet == Sheet::Bodies).unwrap_or(0) as f32;
        (at - bodies) * Z_STEP
    }

    /// Its name, as the table of ranks says it.
    pub fn said(self) -> &'static str {
        match self {
            Sheet::Place => "the place",
            Sheet::PlaceUpper => "the top of the place (roofs, trees)",
            Sheet::PlaceLight => "the light on the place",
            Sheet::Bodies => "bodies and things, by their feet (on the ground -1, among 0, over 1)",
            Sheet::Lines => "fishing lines",
            Sheet::Shots => "what moves throw",
            Sheet::Statuses => "statuses",
            Sheet::Effects => "emotes and effects",
            Sheet::CastLight => "the light on bodies",
            Sheet::Large => "a thing shown large",
            Sheet::Cutaway => "a picture in place of the scene (shot)",
            Sheet::Banner => "a dungeon's name",
            Sheet::Weather => "the weather",
            Sheet::Lights => "the spotlight, the lights",
            Sheet::Halos => "halos",
            Sheet::Pictures => "pictures (node … picture) told a z, or at no point; the others among the bodies, by their feet",
            Sheet::Bolts => "lightning bolts",
            Sheet::Ripples => "ripples",
            Sheet::Particles => "particles over everyone (smoke, dust, strands, rings: among the bodies, at their source's feet)",
            Sheet::Bars => "health bars",
            Sheet::Popups => "words rising",
            Sheet::Bubbles => "bubbles",
            Sheet::Bands => "film bands",
            Sheet::Digits => "the digits of blows",

            Sheet::Grey => "the screen without colours",
            Sheet::Fade => "the fade",
            Sheet::Wipe => "the wipe",
            Sheet::Credits => "the credits",
            Sheet::Caption => "the caption",
            Sheet::Hud => "words kept on screen",
            Sheet::Log => "a fight's log",
            Sheet::Gauges => "gauges",
            Sheet::Minimap => "a dungeon's map",
            Sheet::Box => "the dialogue box and its choices",
        }
    }
}

/// What is drawn at a rank: a sheet, or one of those of the stage drawn
/// each at its own (a body or thing, its parts; a picture by its rank
/// among them, a halo by its).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawn {
    Sheet(Sheet),
    Body(Who),
    /// One around another (a tank about its driver), before it: whole if
    /// its picture has a front part, else nothing yet.
    Back(Who),
    /// Its front part again, over what is inside it; `or_whole`: one
    /// around another, whole if its picture has no front part.
    Front(Who, bool),
    /// A piece of the place's upper layer (a crown, a roof), among those
    /// of the stage at its feet, when they are sorted with them.
    Decor(usize),
    /// A particle among them, at its feet (smoke, dust, a strand behind or
    /// before the one it winds round).
    Particle(usize),
    Picture(usize),
    Halo(usize),
}

/// The ranks, as FILMS.md has them (“z ranks”, checked by
/// `film/src/tests/docs.rs`).
pub fn z_table() -> String {
    let mut out = String::from("| z | What is drawn |\n|---|---|\n");
    for sheet in SHEETS {
        out.push_str(&format!("| {} | {} |\n", sheet.z(), sheet.said()));
    }
    out
}

/// Where someone is drawn among the others, from the furthest back. A
/// place's own pictures, its upper layer too, are under all of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    /// Lying on the ground, or told to stay under everyone.
    Ground,
    /// Among the others: who stands lower hides who stands higher.
    Among,
    /// Over everyone.
    Over,
}

impl Layer {
    /// The layer of someone with these attributes (`flat`: its picture lies
    /// on the ground).
    pub fn of(attributes: u16, flat: bool) -> Self {
        let has = |bits: u16| attributes & bits != 0;
        match () {
            _ if has(attribute::OVER_MAP) => Layer::Over,
            _ if has(attribute::UNDER) => Layer::Ground,
            _ if has(attribute::OVER | attribute::ON_SCREEN) => Layer::Over,
            _ if flat => Layer::Ground,
            _ => Layer::Among,
        }
    }

    /// Its rank, about the bodies' sheet's (see `Sheet::z`).
    pub fn z(self) -> f32 {
        let around = Sheet::Bodies.z();
        match self {
            Layer::Ground => around - 1.0,
            Layer::Among => around,
            Layer::Over => around + 1.0,
        }
    }
}

impl Stage {
    /// Whom someone is drawn with, and where about them: the body it hangs
    /// on (`attach`, going where it goes, with no `z` of its own), or who
    /// carries it, holds it, has it on its back or under it; or the one it
    /// was told to be with (`infront a b inside`).
    pub fn drawn_with(&self, who: Who) -> Option<(Who, Rank)> {
        use crate::beat::NodeRef;
        let hung = self.nodes.get(&NodeRef::Who(who)).filter(|kept| kept.z.is_none() && kept.inherit.pos);
        if let Some(kept) = hung
            && let Some(NodeRef::Who(parent)) = kept.parent
            && self.cast.contains_key(&parent)
        {
            return Some((parent, kept.rank));
        }
        let actor = self.cast.get(&who)?;
        match actor.habits.carried_by.filter(|by| *by != who && self.cast.contains_key(by)) {
            Some(by) => Some((by, actor.habits.rank)),
            None => actor.looks.with.filter(|(with, _)| *with != who && self.cast.contains_key(with)),
        }
    }

    /// The first of those someone is drawn with: itself if it is with no
    /// one. Its group is sorted at its feet.
    pub fn drawn_root(&self, who: Who) -> Who {
        // (A loop, one carrying who hangs on it: each alone.)
        let mut chain = vec![who];
        while let Some((parent, _)) = self.drawn_with(*chain.last().unwrap_or(&who)) {
            if chain.contains(&parent) || chain.len() > DEEPEST {
                return who;
            }
            chain.push(parent);
        }
        chain.last().copied().unwrap_or(who)
    }

    /// Where someone is sorted among the others: its group's feet (with
    /// their depth), however high or low it shows on them.
    pub fn sorted_feet(&self, who: Who) -> f32 {
        let root = self.drawn_root(who);
        self.cast.get(&root).or_else(|| self.cast.get(&who)).map_or(0.0, Actor::drawn_at)
    }

    /// Those who show, in the order to draw them (`flat`: whose picture
    /// lies on the ground). Each group (one, and those drawn with it: see
    /// [`Stage::drawn_with`]) by its layer, then its feet (a little before
    /// at the same feet with `FRONT`); in it, each by its rank about its
    /// parent, those of the same rank as they were hung there.
    pub fn in_drawing_order(&self, flat: impl Fn(Who) -> bool) -> Vec<(Who, &Actor)> {
        let bodies = self.bodies_in_order(flat).into_iter().filter_map(|drawn| match drawn {
            Drawn::Body(who) | Drawn::Back(who) => Some(who),
            _ => None,
        });
        bodies.filter_map(|who| Some((who, self.cast.get(&who)?))).collect()
    }

    /// The same, with the parts of those that have something inside them
    /// (`Drawn::Body`, `Drawn::Back`, `Drawn::Front`): a chest's face over
    /// what is in it, a tank's over its driver.
    pub fn bodies_in_order(&self, flat: impl Fn(Who) -> bool) -> Vec<Drawn> {
        let showing = |who: Who| self.cast.get(&who).is_some_and(|actor| actor.attributes & attribute::HIDDEN == 0);
        // (Each one's parent, with its rank and when it was hung: a loop
        // left as it is, each alone.)
        let mut children: BTreeMap<Who, Vec<(Rank, u32, Who)>> = BTreeMap::new();
        let mut roots: Vec<(Layer, f32, bool, Who)> = Vec::new();
        for (who, actor) in &self.cast {
            let root = self.drawn_root(*who);
            match self.drawn_with(*who) {
                Some((parent, rank)) if root != *who => {
                    let order = self.nodes.get(&crate::beat::NodeRef::Who(*who)).map_or(0, |kept| kept.order);
                    children.entry(parent).or_default().push((rank, order, *who));
                }
                _ => roots.push((Layer::of(actor.attributes, flat(*who)), actor.drawn_at(), actor.attributes & attribute::FRONT != 0, *who)),
            }
        }
        roots.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)).then(a.3.cmp(&b.3)));
        let mut roots: Vec<Who> = roots.into_iter().map(|(.., who)| who).collect();
        // (Who was told to be in front of someone: just after them, with
        // those drawn with it.)
        let told: Vec<(Who, Who)> = roots.iter().filter_map(|who| Some((*who, self.drawn_root(self.cast.get(who)?.in_front_of()?)))).collect();
        for (who, other) in told {
            let at = |roots: &[Who], one: Who| roots.iter().position(|shown| *shown == one);
            if let (Some(mine), Some(theirs)) = (at(&roots, who), at(&roots, other))
                && mine < theirs
            {
                let moved = roots.remove(mine);
                roots.insert(theirs, moved);
            }
        }
        for kids in children.values_mut() {
            kids.sort();
        }
        // (The place's pieces among them by their feet: a piece before one
        // standing at its feet or lower, after one standing higher, before
        // all of those over everyone.)
        let pieces: Vec<(f32, usize)> = match self.place.upper.as_ref().filter(|upper| upper.sorted) {
            Some(upper) => upper.pieces.iter().enumerate().map(|(at, feet)| (*feet, at)).collect(),
            None => Vec::new(),
        };
        // (The particles among them too, by their feet: a strand behind
        // the one it winds round, or before him.)
        let dust = self.light.particles.iter().enumerate().filter_map(|(at, particle)| {
            let feet = particle.feet?;
            let behind = Stage::swirled(particle).1;
            Some((if behind { feet - 0.5 } else { feet + 0.5 }, at))
        });
        // (The film's pictures, told no rank, among them by their feet as
        // things: the bottom of the picture.)
        let pictures = self.words.pictures.iter().enumerate().filter(|(_, picture)| self.sorted_picture(picture)).map(|(at, picture)| {
            let node = self.node(&crate::beat::NodeRef::Named(picture.name.clone()));
            let (pos, scale) = node.map_or((picture.at, 1.0), |node| (node.transform.pos, node.transform.scale.y.abs()));
            (pos.y + picture.high.max(0.0) * scale / 2.0, Drawn::Picture(at))
        });
        let mut pieces: Vec<(f32, Drawn)> =
            pieces.into_iter().map(|(feet, at)| (feet, Drawn::Decor(at))).chain(dust.map(|(feet, at)| (feet, Drawn::Particle(at)))).chain(pictures).collect();
        pieces.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut pieces = pieces.into_iter().peekable();
        let mut order = Vec::new();
        for root in roots {
            if let Some(actor) = self.cast.get(&root) {
                let (layer, feet) = (Layer::of(actor.attributes, flat(root)), actor.drawn_at());
                while let Some((_, piece)) = pieces.next_if(|(at, _)| layer == Layer::Over || (layer == Layer::Among && *at <= feet)) {
                    order.push(piece);
                }
            }
            self.group_in_order(root, &children, &showing, &mut order, 0);
        }
        order.extend(pieces.map(|(_, piece)| piece));
        order
    }

    /// One and those drawn with it, in their order: those behind it, those
    /// around it (their back), it, those inside it, its front part again,
    /// those in front of it, over it, then the front of those around it.
    fn group_in_order(&self, who: Who, children: &BTreeMap<Who, Vec<(Rank, u32, Who)>>, showing: &dyn Fn(Who) -> bool, order: &mut Vec<Drawn>, deep: usize) {
        if deep > DEEPEST {
            return;
        }
        let kids = children.get(&who).map_or(&[][..], Vec::as_slice);
        let of = |rank: Rank| kids.iter().filter(move |(own, ..)| *own == rank).map(|(.., kid)| *kid);
        for kid in of(Rank::Behind) {
            self.group_in_order(kid, children, showing, order, deep + 1);
        }
        order.extend(of(Rank::Around).filter(|kid| showing(*kid)).map(Drawn::Back));
        if showing(who) {
            order.push(Drawn::Body(who));
        }
        for kid in of(Rank::Inside) {
            self.group_in_order(kid, children, showing, order, deep + 1);
        }
        if showing(who) && of(Rank::Inside).next().is_some() {
            order.push(Drawn::Front(who, false));
        }
        for kid in of(Rank::Front).chain(of(Rank::Over)) {
            self.group_in_order(kid, children, showing, order, deep + 1);
        }
        order.extend(of(Rank::Around).filter(|kid| showing(*kid)).map(|kid| Drawn::Front(kid, true)));
    }

    /// Whether a picture of the film's is sorted among the bodies by its
    /// feet: put at a point of the scene, told no rank (`prop moon z 200`,
    /// or no point, keeps it for the interface).
    pub(crate) fn sorted_picture(&self, picture: &super::words::PlacedPicture) -> bool {
        picture.at != Vec2::ZERO && self.told_z(&crate::beat::NodeRef::Named(picture.name.clone())).is_none()
    }

    /// A node's own rank, if it was told one.
    fn told_z(&self, node: &crate::beat::NodeRef) -> Option<f32> {
        self.nodes.get(node).and_then(|kept| kept.z)
    }

    /// Whether someone is drawn over the place's upper layer (tree crowns,
    /// roofs): told a rank over it (`prop a z 1`), or over everyone
    /// (`layer a over`), it or the one it is drawn with. Whoever draws
    /// does not cover it again with that layer when it stands behind it.
    /// Told one under it (`prop a z -25`), it is under that layer whole.
    pub fn over_place_upper(&self, who: Who) -> bool {
        use crate::beat::NodeRef;
        let root = self.drawn_root(who);
        let told = self.told_z(&NodeRef::Who(who)).or_else(|| self.told_z(&NodeRef::Who(root)));
        let over = self.cast.get(&root).is_some_and(|actor| Layer::of(actor.attributes, false) == Layer::Over);
        told.map_or(over, |z| z > Sheet::PlaceUpper.z())
    }

    /// Everything drawn, at its rank, from the furthest back (`flat`: whose
    /// picture lies on the ground). The sheets, the bodies and things (by
    /// their layer and their feet), the pictures and the halos, each at its
    /// `z` if told one, else at its sheet's (its layer's); sorted by rank,
    /// those of the same one in today's order.
    pub fn drawing_order(&self, flat: impl Fn(Who) -> bool) -> Vec<(f32, Drawn)> {
        use crate::beat::NodeRef;
        let mut drawn = Vec::new();
        for sheet in SHEETS {
            match sheet {
                Sheet::Bodies => {
                    // (Those drawn with someone at its rank, but for one
                    // told its own.)
                    for one in self.bodies_in_order(&flat) {
                        let (Drawn::Body(who) | Drawn::Back(who) | Drawn::Front(who, _)) = one else {
                            drawn.push((Layer::Among.z(), one));
                            continue;
                        };
                        let root = self.drawn_root(who);
                        let layer = self.cast.get(&root).map_or(Layer::Among, |actor| Layer::of(actor.attributes, flat(root)));
                        let z = self.told_z(&NodeRef::Who(who)).or_else(|| self.told_z(&NodeRef::Who(root))).unwrap_or(layer.z());
                        drawn.push((z, one));
                    }
                }
                // (Those of the interface, at their rank; the others are
                // among the bodies.)
                Sheet::Pictures => {
                    for (at, picture) in self.words.pictures.iter().enumerate().filter(|(_, picture)| !self.sorted_picture(picture)) {
                        drawn.push((self.told_z(&NodeRef::Named(picture.name.clone())).unwrap_or(sheet.z()), Drawn::Picture(at)));
                    }
                }
                Sheet::Halos => {
                    for at in 0..self.light.halos.len() {
                        let told = u16::try_from(at).ok().and_then(|rank| self.told_z(&NodeRef::Halo(rank)));
                        drawn.push((told.unwrap_or(sheet.z()), Drawn::Halo(at)));
                    }
                }
                sheet => drawn.push((sheet.z(), Drawn::Sheet(sheet))),
            }
        }
        // (Stable: the same rank, as they came.)
        drawn.sort_by(|a, b| a.0.total_cmp(&b.0));
        drawn
    }
}

#[cfg(test)]
mod tests {
    use super::super::node::Inherit;
    use super::*;

    #[test]
    fn each_sheet_is_drawn_once_and_the_words_after_the_bodies() {
        for sheet in SHEETS {
            assert_eq!(SHEETS.iter().filter(|other| **other == sheet).count(), 1, "{sheet:?}");
        }
        let at = |sheet: Sheet| SHEETS.iter().position(|other| *other == sheet);
        assert!(at(Sheet::Place) < at(Sheet::PlaceUpper) && at(Sheet::PlaceUpper) < at(Sheet::Bodies));
        assert!(at(Sheet::Bodies) < at(Sheet::Bubbles) && at(Sheet::Fade) < at(Sheet::Caption));
    }

    #[test]
    fn untold_everything_is_drawn_in_today_s_order() {
        let mut stage = Stage::default();
        let (a, b, low) = (Who::Character(1), Who::Character(2), Who::Character(3));
        stage.put(a, Vec2::new(0.0, 50.0), 1);
        stage.put(b, Vec2::new(0.0, 10.0), 1);
        stage.put(low, Vec2::new(0.0, 90.0), 1);
        stage.cast.get_mut(&low).expect("put").attributes = attribute::UNDER;
        stage.words.pictures.push(PlacedPicture { name: "moon".to_string(), file: "moon.png".to_string(), at: Vec2::new(0.0, 5.0), high: 0.0 });
        let order: Vec<Drawn> = stage.drawing_order(|_| false).into_iter().map(|(_, drawn)| drawn).collect();
        // (The sheets as they are, the bodies and the picture in the place of theirs.)
        let mut today = Vec::new();
        for sheet in SHEETS {
            match sheet {
                // (The picture, told no rank, among them by its feet.)
                Sheet::Bodies => today.extend([Drawn::Body(low), Drawn::Picture(0), Drawn::Body(b), Drawn::Body(a)]),
                Sheet::Pictures => {}
                Sheet::Halos => {}
                sheet => today.push(Drawn::Sheet(sheet)),
            }
        }
        assert_eq!(order, today);
        let ranks: Vec<f32> = SHEETS.iter().map(|sheet| sheet.z()).collect();
        assert!(ranks.windows(2).all(|pair| pair[0] < pair[1]), "{ranks:?}");
        assert!(Layer::Over.z() < Sheet::Lines.z() && Sheet::PlaceLight.z() < Layer::Ground.z());
    }

    #[test]
    fn a_rank_told_puts_it_where_its_number_says_ties_as_they_came() {
        use crate::beat::NodeRef;
        use crate::props::{Given, PropId, Value};
        let mut stage = Stage::default();
        let (a, b, c) = (Who::Character(1), Who::Character(2), Who::Character(3));
        stage.put(a, Vec2::new(0.0, 90.0), 1);
        stage.put(b, Vec2::new(0.0, 10.0), 1);
        stage.put(c, Vec2::new(0.0, 50.0), 1);
        let z = |stage: &mut Stage, who: Who, z: f32| stage.set(&NodeRef::Who(who), PropId::Z, &Given::Is(Value::Number(z))).expect("set");
        let at = |stage: &Stage, drawn: Drawn| stage.drawing_order(|_| false).iter().position(|(_, one)| *one == drawn).expect("drawn");
        // (Over the box; under the place's light; the same rank as another: by feet still.)
        z(&mut stage, a, 400.0);
        z(&mut stage, b, -15.0);
        assert!(at(&stage, Drawn::Body(a)) > at(&stage, Drawn::Sheet(Sheet::Box)));
        assert!(
            at(&stage, Drawn::Body(b)) < at(&stage, Drawn::Sheet(Sheet::PlaceLight))
                && at(&stage, Drawn::Body(b)) > at(&stage, Drawn::Sheet(Sheet::PlaceUpper))
        );
        z(&mut stage, a, 0.0);
        z(&mut stage, b, 0.0);
        assert!(at(&stage, Drawn::Body(b)) < at(&stage, Drawn::Body(c)) && at(&stage, Drawn::Body(c)) < at(&stage, Drawn::Body(a)));
        // (A picture told under the bodies.)
        stage.words.pictures.push(PlacedPicture { name: "moon".to_string(), file: "moon.png".to_string(), at: Vec2::ZERO, high: 0.0 });
        stage.set(&NodeRef::Named("moon".to_string()), PropId::Z, &Given::Is(Value::Number(-5.0))).expect("set");
        assert!(at(&stage, Drawn::Picture(0)) < at(&stage, Drawn::Body(b)));
    }

    #[test]
    fn one_told_over_the_place_s_upper_layer_is_not_covered_by_it() {
        use crate::beat::NodeRef;
        use crate::props::{Given, PropId, Value};
        let mut stage = Stage::default();
        let (peeks, hides, untold) = (Who::Character(1), Who::Character(2), Who::Character(3));
        for who in [peeks, hides, untold] {
            stage.put(who, Vec2::new(0.0, 40.0), 1);
        }
        stage.set(&NodeRef::Who(peeks), PropId::Z, &Given::Is(Value::Number(1.0))).expect("set");
        stage.set(&NodeRef::Who(hides), PropId::Z, &Given::Is(Value::Number(-25.0))).expect("set");
        assert!(stage.over_place_upper(peeks) && !stage.over_place_upper(hides) && !stage.over_place_upper(untold));
        // (Under it whole: drawn before the upper layer.)
        let at = |drawn: Drawn| stage.drawing_order(|_| false).iter().position(|(_, one)| *one == drawn).expect("drawn");
        assert!(at(Drawn::Body(hides)) < at(Drawn::Sheet(Sheet::PlaceUpper)) && at(Drawn::Body(peeks)) > at(Drawn::Sheet(Sheet::PlaceUpper)));
    }

    #[test]
    fn the_ranks_are_in_their_table() {
        let table = z_table();
        assert!(table.contains("| 0 | bodies") && table.contains("| 300 | the dialogue box"), "{table}");
    }

    #[test]
    fn what_a_body_is_told_outweighs_what_it_lies_on() {
        assert_eq!(Layer::of(0, false), Layer::Among);
        assert_eq!(Layer::of(0, true), Layer::Ground);
        assert_eq!(Layer::of(attribute::OVER, true), Layer::Over);
        assert_eq!(Layer::of(attribute::UNDER | attribute::OVER, false), Layer::Ground);
        assert_eq!(Layer::of(attribute::OVER_MAP | attribute::UNDER, false), Layer::Over);
    }

    #[test]
    fn who_is_told_to_be_in_front_is_drawn_after_and_depth_counts_as_standing_lower() {
        let mut stage = Stage::default();
        let (a, b) = (Who::Character(1), Who::Character(2));
        stage.put(a, Vec2::new(0.0, 10.0), 1);
        stage.put(b, Vec2::new(0.0, 50.0), 1);
        let order = |stage: &Stage| stage.in_drawing_order(|_| false).into_iter().map(|(who, _)| who).collect::<Vec<Who>>();
        assert_eq!(order(&stage), [a, b]);
        let depth = |stage: &mut Stage, depth: f32| {
            use crate::props::{Given, PropId, Value};
            stage.set(&crate::beat::NodeRef::Who(a), PropId::Depth, &Given::Is(Value::Number(depth))).expect("set");
        };
        depth(&mut stage, 60.0);
        assert_eq!(order(&stage), [b, a]);
        depth(&mut stage, 0.0);
        stage.direct(Beat::Body(BodyBeat::InFront { who: a, of: Some(b), rank: None }), Vec2::ZERO);
        assert_eq!(order(&stage), [b, a]);
        stage.direct(Beat::Body(BodyBeat::InFront { who: a, of: None, rank: None }), Vec2::ZERO);
        assert_eq!(order(&stage), [a, b]);
    }

    #[test]
    fn a_group_is_sorted_at_its_parent_s_feet_each_by_its_rank() {
        use crate::beat::NodeRef;
        use crate::props::{Given, PropId, Value};
        let mut stage = Stage::default();
        let (pikachu, moto, hat, gun, meowth, snorlax) =
            (Who::Character(1), Who::Character(2), Who::Character(3), Who::Character(4), Who::Character(5), Who::Character(6));
        stage.put(pikachu, Vec2::new(0.0, 50.0), 1);
        stage.put(moto, Vec2::new(0.0, 54.0), 1);
        stage.put(hat, Vec2::new(0.0, 30.0), 1);
        stage.put(gun, Vec2::new(0.0, 40.0), 1);
        stage.put(meowth, Vec2::new(0.0, 52.0), 1);
        stage.put(snorlax, Vec2::new(0.0, 49.0), 1);
        let hang = |stage: &mut Stage, who: Who, rank: Rank| assert!(stage.attach(&NodeRef::Who(who), &NodeRef::Who(pikachu), None, Inherit::default(), rank));
        hang(&mut stage, hat, Rank::Over);
        hang(&mut stage, moto, Rank::Behind);
        hang(&mut stage, gun, Rank::Front);
        let order = |stage: &Stage| stage.in_drawing_order(|_| false).into_iter().map(|(who, _)| who).collect::<Vec<Who>>();
        // (All at Pikachu's feet: the moto lower behind him, Meowth lower in front of all.)
        assert_eq!(order(&stage), [snorlax, moto, pikachu, gun, hat, meowth]);
        // (His depth and his rank are the group's.)
        stage.set(&NodeRef::Who(pikachu), PropId::Depth, &Given::Is(Value::Number(10.0))).expect("set");
        assert_eq!(order(&stage), [snorlax, meowth, moto, pikachu, gun, hat]);
        stage.set(&NodeRef::Who(pikachu), PropId::Z, &Given::Is(Value::Number(5.0))).expect("set");
        let drawn: Vec<Drawn> = stage.drawing_order(|_| false).into_iter().map(|(_, drawn)| drawn).collect();
        let at = |one: Who| drawn.iter().position(|drawn| *drawn == Drawn::Body(one)).expect("drawn");
        assert!(at(meowth) < at(moto) && at(moto) + 1 == at(pikachu) && at(pikachu) + 2 == at(hat), "{drawn:?}");
        // (Of the same rank, the later hung in front.)
        stage.attach(&NodeRef::Who(snorlax), &NodeRef::Who(pikachu), None, Inherit::default(), Rank::Front);
        assert_eq!(order(&stage)[3..], [gun, snorlax, hat]);
    }

    #[test]
    fn the_place_s_pieces_are_sorted_among_the_cast_by_their_feet() {
        let mut stage = Stage::default();
        let (behind, at_feet, before, flying) = (Who::Character(1), Who::Character(2), Who::Character(3), Who::Character(4));
        for (who, y) in [(behind, 40.0), (at_feet, 60.0), (before, 80.0), (flying, 10.0)] {
            stage.put(who, Vec2::new(0.0, y), 1);
        }
        stage.cast.get_mut(&flying).expect("put").attributes = attribute::OVER;
        let pieces = std::sync::Arc::new(vec![60.0, 0.0]);
        stage.place.upper = Some(crate::stage::UpperLayer { pieces: pieces.clone(), sorted: true, ..Default::default() });
        let drawn = stage.bodies_in_order(|_| false);
        assert_eq!(drawn, [Drawn::Decor(1), Drawn::Body(behind), Drawn::Decor(0), Drawn::Body(at_feet), Drawn::Body(before), Drawn::Body(flying)]);
        stage.place.upper = Some(crate::stage::UpperLayer { pieces, sorted: false, ..Default::default() });
        assert!(!stage.bodies_in_order(|_| false).iter().any(|drawn| matches!(drawn, Drawn::Decor(_))));
    }

    #[test]
    fn what_is_inside_is_drawn_between_a_back_and_a_front() {
        use crate::beat::NodeRef;
        let mut stage = Stage::default();
        let (chest, bazooka, driver, tank) = (Who::Character(1), Who::Character(2), Who::Character(3), Who::Character(4));
        for (who, y) in [(chest, 50.0), (bazooka, 50.0), (driver, 90.0), (tank, 90.0)] {
            stage.put(who, Vec2::new(0.0, y), 1);
        }
        stage.direct(Beat::Body(BodyBeat::InFront { who: bazooka, of: Some(chest), rank: Some(Rank::Inside) }), Vec2::ZERO);
        assert!(stage.attach(&NodeRef::Who(tank), &NodeRef::Who(driver), None, Inherit::default(), Rank::Around));
        let drawn = stage.bodies_in_order(|_| false);
        assert_eq!(
            drawn,
            [Drawn::Body(chest), Drawn::Body(bazooka), Drawn::Front(chest, false), Drawn::Back(tank), Drawn::Body(driver), Drawn::Front(tank, true)]
        );
        assert_eq!(stage.in_drawing_order(|_| false).into_iter().map(|(who, _)| who).collect::<Vec<Who>>(), [chest, bazooka, tank, driver]);
    }

    #[test]
    fn one_told_over_everyone_is_over_the_place_s_upper_layer_with_what_it_carries() {
        let mut stage = Stage::default();
        let (meowth, apple) = (Who::Character(1), Who::Character(2));
        stage.put(meowth, Vec2::new(0.0, 50.0), 1);
        stage.put(apple, Vec2::new(0.0, 50.0), 1);
        assert!(!stage.over_place_upper(meowth));
        stage.cast.get_mut(&meowth).expect("put").attributes = attribute::OVER;
        stage.cast.get_mut(&apple).expect("put").habits.carried_by = Some(meowth);
        assert!(stage.over_place_upper(meowth) && stage.over_place_upper(apple));
    }

    #[test]
    fn who_stands_lower_is_drawn_after_and_what_lies_first() {
        let mut stage = Stage::default();
        let (high, low, mat, ghost, flying) = (Who::Character(1), Who::Character(2), Who::Character(3), Who::Character(4), Who::Character(5));
        stage.put(low, Vec2::new(0.0, 50.0), 1);
        stage.put(high, Vec2::new(0.0, 10.0), 1);
        stage.put(mat, Vec2::new(0.0, 90.0), 1);
        stage.put(ghost, Vec2::new(0.0, 20.0), 1);
        stage.put(flying, Vec2::new(0.0, 0.0), 1);
        stage.cast.get_mut(&ghost).expect("put").attributes = attribute::HIDDEN;
        stage.cast.get_mut(&flying).expect("put").attributes = attribute::OVER;
        let order: Vec<Who> = stage.in_drawing_order(|who| who == mat).into_iter().map(|(who, _)| who).collect();
        assert_eq!(order, [mat, high, low, flying]);
    }
}
