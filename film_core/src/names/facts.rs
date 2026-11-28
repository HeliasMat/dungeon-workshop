//! What the game's data says of someone, read as the film is compiled: the
//! registry's properties whose source is the ROM (`engine::props::READABLE`)
//! and whose value is the same all the film long (its weight, its types,
//! how it goes about), by its species.

use engine::props::Reading;

use crate::film::Film;
use crate::tables::Movement;

/// How wide one stands on the ground, by its shadow (small, middling, big).
const FOOTINGS: [f64; 3] = [16.0, 24.0, 40.0];

impl Film {
    /// A property of someone's species, by its code (`m25`) and its name in
    /// the registry: none if its species is not known (the hero), or the
    /// property is not the data's.
    pub fn fact(&self, code: &str, prop: &str) -> Option<Reading> {
        super::species(code)?;
        Some(match prop {
            "weight" => Reading::Number(f64::from(self.weight_of(code)?)),
            "family" => Reading::Number(f64::from(self.kind_of(code)?.family)),
            // (Out of a fight: at level 30, its whole life by its base and what each level gives.)
            "max_hp" => Reading::Number(f64::from(self.kind_of(code)?.life30?)),
            "level" => Reading::Number(30.0),
            "footing" => Reading::Number(FOOTINGS[usize::from(self.kind_of(code)?.shadow?.min(2))]),
            "body_size" => Reading::Text(["small", "medium", "big"][usize::from(self.kind_of(code)?.shadow?.min(2))].to_string()),
            "types" => {
                let (first, second) = self.kind_of(code)?.types;
                let named = [first, second].into_iter().filter(|kind| *kind != 0).map(|kind| rules::dungeon::type_name(kind).to_lowercase());
                Reading::Texts(named.collect())
            }
            "movement" => Reading::Text(
                match self.movement_of(code) {
                    Movement::Walks => "walks",
                    Movement::Hovers => "hovers",
                    Movement::Ghost => "ghost",
                    Movement::Lava => "lava",
                    Movement::Swims => "water",
                }
                .to_string(),
            ),
            _ => return None,
        })
    }
}
