//! The words scene files use, by what they mean.

use super::*;

/// What is in the air over a scene, by a name.
pub fn weather_named(name: &str) -> Option<Weather> {
    Some(match name {
        "none" => Weather::Clear,
        "rain" => Weather::Rain,
        "snow" => Weather::Snow,
        "petals" => Weather::Petals,
        "sparkles" => Weather::Sparkles,
        "leaves" => Weather::Leaves,
        "hail" => Weather::Hail,
        "sand" => Weather::Sand,
        "mist" => Weather::Mist,
        "sun" => Weather::Sun,
        _ => return None,
    })
}

/// The light of a moment, by what code writes (`Daylight::Night`); a film
/// names one by its word (`light_named`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Daylight {
    Normal,
    Dawn,
    Evening,
    Night,
    Cave,
    Storm,
    Dream,
    Fire,
}

impl Daylight {
    /// Its tint: red, green, blue and how strong (see `ScreenBeat::Tint`).
    pub fn tint(self) -> [f32; 4] {
        match self {
            Daylight::Normal => [0.0, 0.0, 0.0, 0.0],
            Daylight::Dawn => [255.0, 190.0, 150.0, 50.0],
            Daylight::Evening => [200.0, 80.0, 50.0, 80.0],
            Daylight::Night => [20.0, 30.0, 90.0, 120.0],
            Daylight::Cave => [0.0, 0.0, 0.0, 110.0],
            Daylight::Storm => [40.0, 40.0, 60.0, 100.0],
            Daylight::Dream => [200.0, 150.0, 255.0, 60.0],
            Daylight::Fire => [255.0, 80.0, 20.0, 60.0],
        }
    }

    /// The light of a word, if it is one (`day` is `normal`).
    pub fn of(name: &str) -> Option<Daylight> {
        Some(match name {
            "normal" | "day" => Daylight::Normal,
            "dawn" => Daylight::Dawn,
            "evening" => Daylight::Evening,
            "night" => Daylight::Night,
            "cave" => Daylight::Cave,
            "storm" => Daylight::Storm,
            "dream" => Daylight::Dream,
            "fire" => Daylight::Fire,
            _ => return None,
        })
    }
}

/// The light of a moment, by a name (see `ScreenBeat::Tint`).
pub fn light_named(name: &str) -> Option<[f32; 4]> {
    Daylight::of(name).map(Daylight::tint)
}

/// A note of the scale, by what code writes (`Pitch::E`); a film names one
/// by its word (`note_named`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pitch {
    C,
    D,
    E,
    F,
    G,
    A,
    B,
}

impl Pitch {
    /// The note, half tones over `c`.
    pub fn half_tones(self) -> i32 {
        match self {
            Pitch::C => 0,
            Pitch::D => 2,
            Pitch::E => 4,
            Pitch::F => 5,
            Pitch::G => 7,
            Pitch::A => 9,
            Pitch::B => 11,
        }
    }

    /// The note an octave up (`e2`), half tones over `c`.
    pub fn high(self) -> i32 {
        self.half_tones() + 12
    }
}

/// A note by its name (`c`, `d`, `e`, `f`, `g`, `a`, `b`, then
/// the octave above with a 2: `c2`), or by half tones: how many half
/// tones over `c`.
pub fn note_named(name: &str) -> Option<i32> {
    const NOTES: [(&str, Pitch); 7] = [("c", Pitch::C), ("d", Pitch::D), ("e", Pitch::E), ("f", Pitch::F), ("g", Pitch::G), ("a", Pitch::A), ("b", Pitch::B)];
    if let Ok(half_tones) = name.parse() {
        return Some(half_tones);
    }
    let (note, octave) = match name.strip_suffix('2') {
        Some(note) => (note, 12),
        None => (name, 0),
    };
    NOTES.iter().find(|(named, _)| *named == note).map(|(_, known)| known.half_tones() + octave)
}

/// The particles a scene shows, by their name (see `ScreenBeat::Particles`):
/// fireworks bursting and falling, sparks thrown up, fireflies drifting
/// and blinking, embers rising, smoke, bubbles, dust coming down, drops
/// flung about, a healing light, rings widening on water (all of them crisp
/// puffs of the game's pixels, never a soft glow); in single pixels,
/// cinders rising about a body, a zap of a spark, a drip, leaves falling,
/// rainbow strands winding round a body.
pub(crate) const PARTICLES: [(&str, ParticleKind); 15] = [
    ("firework", ParticleKind::Fireworks),
    ("sparks", ParticleKind::Sparks),
    ("fireflies", ParticleKind::Fireflies),
    ("embers", ParticleKind::Embers),
    ("smoke", ParticleKind::Smoke),
    ("bubbles", ParticleKind::Bubbles),
    ("dust", ParticleKind::Dust),
    ("drops", ParticleKind::Drops),
    ("healing", ParticleKind::Healing),
    ("rings", ParticleKind::Rings),
    ("cinders", ParticleKind::Cinders),
    ("zap", ParticleKind::Zap),
    ("drip", ParticleKind::Drip),
    ("leaves", ParticleKind::Leaves),
    ("strands", ParticleKind::Strands),
];

/// A kind of particles by its name (`dust`, `sparks`, `bubbles`…).
pub fn particle_kind(name: &str) -> Option<ParticleKind> {
    PARTICLES.iter().find(|(known, _)| *known == name).map(|(_, kind)| *kind)
}

/// The particles by their names, one for each kind.
pub fn particle_names() -> impl Iterator<Item = &'static str> {
    PARTICLES.iter().enumerate().filter(|(at, (_, kind))| PARTICLES[..*at].iter().all(|(_, before)| before != kind)).map(|(_, (name, _))| *name)
}

/// Where words kept on screen go (`hud <place> <words>`): on the left, in
/// the middle, on the right.
pub(crate) const HUD_PLACES: [(&str, usize); 4] = [("left", 0), ("middle", 1), ("center", 1), ("right", 2)];

/// A place of words kept on screen by its name (see `HUD_PLACES`).
pub fn hud_place(name: &str) -> Option<usize> {
    HUD_PLACES.iter().find(|(named, _)| *named == name).map(|(_, at)| *at)
}

#[cfg(test)]
mod typed_names {
    use super::*;
    use crate::base::Colour;

    #[test]
    fn each_typed_name_has_its_word() {
        for colour in Colour::ALL {
            assert_eq!(Colour::of(colour.name()), Some(colour));
        }
        assert_eq!(light_named("night"), Some(Daylight::Night.tint()));
        assert_eq!(note_named("e2"), Some(Pitch::E.high()));
        assert_eq!(note_named("g"), Some(Pitch::G.half_tones()));
    }
}
