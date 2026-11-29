//! A picture drawn by hand, larger than the game's screen: pictures keep
//! all their pixels, even with the view drawn back.

use glam::Vec2;

use crate::images::{Cover, Frame};

/// One of the console's screens.
pub const SCREEN_WIDTH: usize = 256;
pub const SCREEN_HEIGHT: usize = 192;

/// How a picture is laid on what is there.
#[derive(Clone, Copy)]
pub enum Laid {
    Whole,
    /// As its own alpha has it, over a picture laid just the same way.
    SeeThrough,
    /// That much of it, of 255.
    Faded(u32),
    /// Only its light: what is dark of it shows nothing.
    Light,
}

/// What `Laid::Light` takes for dark.
const DARK: u32 = 40;

/// A light as a palette's colours are changed by it, each colour mapped to
/// another, crisp: each part of a colour so much of itself, and a little of
/// its brightness moved to the light's own hue (dusk and night darker and
/// bluer, a fire warmer); then kept to the console's 32 steps. No colour laid
/// over: black stays black, nothing is veiled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shade {
    pub keep: [f32; 3],
    /// How much of a colour's brightness each part takes on.
    pub lift: [f32; 3],
}

impl Shade {
    /// No change.
    pub const NONE: Shade = Shade { keep: [1.0; 3], lift: [0.0; 3] };
    /// How much of the brightness lost goes to the light's hue.
    const HUE: f32 = 0.45;

    /// The light of a tint (red, green, blue, how strong of 255): each part
    /// kept as much as the tint has of it, the stronger the less, and the
    /// tint's hue taken on in proportion to how bright a colour is.
    pub fn of_tint([red, green, blue, much]: [f32; 4]) -> Shade {
        let much = (much / 255.0).clamp(0.0, 1.0);
        let parts = [red, green, blue].map(|part| (part / 255.0).clamp(0.0, 1.0));
        Shade { keep: parts.map(|part| 1.0 - much * (1.0 - part)), lift: parts.map(|part| much * part * Shade::HUE) }
    }

    /// What is left to do after another is done: this one's keep over the
    /// other's, the hue it has not taken on yet.
    pub fn after(self, done: Shade) -> Shade {
        Shade {
            keep: [0, 1, 2].map(|at| (self.keep[at] / done.keep[at].max(0.001)).clamp(0.0, 1.0)),
            lift: [0, 1, 2].map(|at| (self.lift[at] - done.lift[at]).max(0.0)),
        }
    }

    pub fn is_none(self) -> bool {
        self.keep.iter().all(|keep| *keep >= 0.999) && self.lift.iter().all(|lift| *lift <= 0.001)
    }

    /// A colour in this light: crisp, on the console's 32 steps a part.
    pub fn of(self, colour: [u8; 3]) -> [u8; 3] {
        if self.is_none() {
            return colour;
        }
        let bright = (colour[0] as f32 * 3.0 + colour[1] as f32 * 6.0 + colour[2] as f32) / 10.0;
        [0, 1, 2].map(|at| {
            let part = (colour[at] as f32 * self.keep[at] + bright * self.lift[at]).round().clamp(0.0, 255.0) as u8;
            (part & 0xF8) | (part >> 5)
        })
    }
}

/// A picture, so many times as wide and as high as the game's screen.
pub struct Screen {
    pub scale: usize,
    pub wide: usize,
    pub high: usize,
    pub rgba: Vec<u8>,
    /// Which column of a picture each column drawn shows: kept, not to be
    /// made anew for each sprite.
    columns: Vec<usize>,
}

/// A part of a colour (already multiplied by its alpha) over a part of a
/// pixel (by what is left of it): the sum divided by 255, without dividing.
#[inline(always)]
fn mixed(over: u16, under: u8, rest: u16) -> u8 {
    let sum = over + under as u16 * rest;
    ((sum + 1 + (sum >> 8)) >> 8) as u8
}

/// A colour blended over a pixel.
#[inline]
fn blended(under: &mut [u8; 4], colour: [u8; 3], alpha: u32) {
    for (under, over) in under.iter_mut().zip(colour) {
        *under = mixed(over as u16 * alpha as u16, *under, 255 - alpha as u16);
    }
}

/// How a sprite is coloured: each of its colours multiplied by so much (1: as
/// it is), and how much of it is seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tint {
    pub colour: [f32; 3],
    pub alpha: f32,
}

/// The surface a sunk sprite goes into (water, sand): the row of the screen
/// it is at, its two colours, and, if it waves, how far its wave has gone
/// along it (a pixel of the picture each step).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub row: i32,
    pub colours: [[u8; 3]; 2],
    pub wave: Option<usize>,
}

/// How long a wave of the surface is, in pixels of the picture, and how
/// much of it is a crest (a pixel higher).
const WAVE: usize = 10;
const CREST: usize = 4;

/// Whether that column of a picture is under a crest of the wave, gone so
/// far along it.
fn crest(column: usize, wave: usize) -> bool {
    (column + WAVE - wave % WAVE) % WAVE < CREST
}

impl Screen {
    pub fn new(scale: usize) -> Self {
        let (wide, high) = (SCREEN_WIDTH * scale, SCREEN_HEIGHT * scale);
        Screen { scale, wide, high, rgba: vec![0; wide * high * 4], columns: Vec::new() }
    }

    /// One as tall as both of the game's screens.
    pub fn tall(scale: usize) -> Self {
        let (wide, high) = (SCREEN_WIDTH * scale, SCREEN_HEIGHT * 2 * scale);
        Screen { scale, wide, high, rgba: vec![0; wide * high * 4], columns: Vec::new() }
    }

    /// Another screen as big as one of the game's, as the lower of two.
    pub fn lower(&mut self, world: &Screen) {
        let start = (self.high - world.high) * self.wide * 4;
        self.rgba[start..].copy_from_slice(&world.rgba);
    }

    /// A whole canvas over it, both screens.
    pub fn canvas(&mut self, rgba: &[u8]) {
        self.enlarged(rgba);
    }

    /// Pixels of the canvas, each made a square of the scale, from the top.
    fn enlarged(&mut self, rgba: &[u8]) {
        let scale = self.scale;
        for (at, &[red, green, blue, alpha]) in rgba.as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = (at % SCREEN_WIDTH * scale, at / SCREEN_WIDTH * scale);
            match alpha {
                0 => {}
                // (Most of what shows hides what is under it.)
                255 => {
                    for row in y..y + scale {
                        let start = (row * self.wide + x) * 4;
                        for pixel in self.rgba[start..start + scale * 4].as_chunks_mut::<4>().0 {
                            *pixel = [red, green, blue, 255];
                        }
                    }
                }
                _ => self.fill(x as i32, y as i32, scale as i32, scale as i32, [red, green, blue, alpha]),
            }
        }
    }

    /// All black.
    pub fn clear(&mut self) {
        for pixel in self.rgba.as_chunks_mut::<4>().0 {
            *pixel = [0, 0, 0, 255];
        }
    }

    /// All of it without its colours.
    /// Every pixel's colour mapped through a light (see [`Shade`]): the
    /// dark stays dark, nothing laid over it.
    pub fn shade(&mut self, shade: Shade) {
        if shade.is_none() {
            return;
        }
        for [red, green, blue, _] in self.rgba.as_chunks_mut::<4>().0 {
            [*red, *green, *blue] = shade.of([*red, *green, *blue]);
        }
    }

    pub fn grey(&mut self) {
        for [red, green, blue, _] in self.rgba.as_chunks_mut::<4>().0 {
            let light = ((*red as u32 * 3 + *green as u32 * 6 + *blue as u32) / 10) as u8;
            (*red, *green, *blue) = (light, light, light);
        }
    }

    /// A box of a colour, blended, cut to the picture.
    pub fn fill(&mut self, x: i32, y: i32, wide: i32, high: i32, [red, green, blue, alpha]: [u8; 4]) {
        let (left, right) = (x.max(0), (x + wide).min(self.wide as i32));
        if alpha == 0 || right <= left {
            return;
        }
        let (left, right) = (left as usize, right as usize);
        // (All four parts of each pixel, its fourth full and staying so, by
        // sixteens: the machine does those together.)
        let colour = [red, green, blue, 255].map(|part| part as u16 * alpha as u16);
        let rest = 255 - alpha as u16;
        let row_of_colour: [u16; 16] = std::array::from_fn(|at| colour[at % 4]);
        for row in y.max(0)..(y + high).min(self.high as i32) {
            let line = row as usize * self.wide;
            let (sixteens, others) = self.rgba[(line + left) * 4..(line + right) * 4].as_chunks_mut::<16>();
            for parts in sixteens {
                for at in 0..16 {
                    parts[at] = mixed(row_of_colour[at], parts[at], rest);
                }
            }
            for (at, part) in others.iter_mut().enumerate() {
                *part = mixed(colour[at % 4], *part, rest);
            }
        }
    }

    /// A shadow on the ground, in the game's own shape: rows of pixels of
    /// the game, each `pixel` wide here, about a point.
    pub fn shadow(&mut self, (x, y): (i32, i32), rows: &[usize], pixel: i32, alpha: u8) {
        let (x, y) = (x - x.rem_euclid(pixel), y - y.rem_euclid(pixel));
        let top = y - rows.len() as i32 * pixel / 2;
        for (at, &wide) in rows.iter().enumerate() {
            let wide = wide as i32 * pixel;
            self.fill(x - wide / 2, top + at as i32 * pixel, wide, pixel, [0, 0, 0, alpha]);
        }
    }

    /// A picture about a point, laid as asked.
    pub fn layer(&mut self, rgba: &[u8], wide: usize, high: usize, centre: Vec2, close: f32, laid: Laid) {
        // (All of it or none: nothing to blend.)
        let laid = match laid {
            Laid::Faded(0) => return,
            Laid::Faded(255) => Laid::Whole,
            laid => laid,
        };
        let across = (0..self.wide).map(|x| centre.x + (x as f32 - self.wide as f32 / 2.0) / close);
        let shown: Vec<(usize, usize)> =
            across.enumerate().filter(|(_, along)| (0.0..wide as f32).contains(along)).map(|(x, along)| (x, along as usize)).collect();
        let (Some(&(first, _)), Some(&(last, _))) = (shown.first(), shown.last()) else {
            return;
        };
        let columns: Vec<usize> = shown.into_iter().map(|(_, column)| column).collect();
        let mut drawn = None;
        for y in 0..self.high {
            let from = centre.y + (y as f32 - self.high as f32 / 2.0) / close;
            if from < 0.0 || from >= high as f32 {
                continue;
            }
            let from = from as usize;
            let Some(source) = rgba.get(from * wide * 4..(from + 1) * wide * 4) else {
                continue;
            };
            let source = source.as_chunks::<4>().0;
            let start = y * self.wide;
            // (A row like the one above it, the picture being larger here.)
            if let (Laid::Whole | Laid::SeeThrough, Some((above, row))) = (laid, drawn)
                && row == from
            {
                self.rgba.copy_within((above + first) * 4..(above + last + 1) * 4, (start + first) * 4);
                continue;
            }
            drawn = Some((start, from));
            let line = self.rgba[(start + first) * 4..(start + last + 1) * 4].as_chunks_mut::<4>().0;
            match laid {
                Laid::Whole => {
                    for (pixel, &column) in line.iter_mut().zip(&columns) {
                        let [red, green, blue, _] = source[column];
                        pixel[..3].copy_from_slice(&[red, green, blue]);
                    }
                }
                Laid::SeeThrough => {
                    for (pixel, &column) in line.iter_mut().zip(&columns) {
                        let [red, green, blue, alpha] = source[column];
                        match alpha {
                            0 => {}
                            255 => pixel[..3].copy_from_slice(&[red, green, blue]),
                            _ => blended(pixel, [red, green, blue], alpha as u32),
                        }
                    }
                }
                Laid::Faded(much) => {
                    for (pixel, &column) in line.iter_mut().zip(&columns) {
                        let [red, green, blue, _] = source[column];
                        blended(pixel, [red, green, blue], much);
                    }
                }
                Laid::Light => {
                    for (pixel, &column) in line.iter_mut().zip(&columns) {
                        let [red, green, blue, _] = source[column];
                        if red as u32 + green as u32 + blue as u32 > DARK {
                            pixel[..3].copy_from_slice(&[red, green, blue]);
                        }
                    }
                }
            }
        }
    }

    /// A sprite's picture centred on a point, at that size, multiplied by a
    /// colour, showing that much.
    pub fn sprite(&mut self, frame: &Frame, at: (i32, i32), size: f32, colour: [f32; 3], alpha: f32) {
        self.sprite_turned(frame, at, size, Tint { colour, alpha }, false, None);
    }

    /// The same, drawn the other way round, left to right, if `flipped`; none
    /// of it from the surface down (under the water, or the sand: its row,
    /// its two colours, how far its wave has gone), a line of that surface's
    /// colours on it.
    pub fn sprite_turned(&mut self, frame: &Frame, (x, y): (i32, i32), size: f32, tint: Tint, flipped: bool, under: Option<Surface>) {
        let Tint { colour, alpha } = tint;
        let (under, surface, wave) = match under {
            Some(Surface { row, colours, wave }) => (Some(row), colours, wave),
            None => (None, [[0; 3]; 2], None),
        };
        let size = size.max(0.01);
        let (wide, high) = ((frame.wide as f32 * size) as i32, (frame.high as f32 * size) as i32);
        let (left, top) = (x - wide / 2, y - high / 2);
        let (first, end) = ((-left).max(0), wide.min(self.wide as i32 - left));
        if end <= first {
            return;
        }
        self.columns.clear();
        let last = frame.wide.saturating_sub(1);
        self.columns.extend((first..end).map(|column| ((column as f32 / size) as usize).min(last)).map(|column| if flipped { last - column } else { column }));
        // (As it is, most often: nothing to work out for its pixels.)
        let plain = colour == [255.0; 3] && alpha >= 1.0;
        let source = frame.rgba.as_chunks::<4>().0;
        let low = under.map_or(high, |under| high.min(under - top));
        // (The surface waving, if it does: a whole pixel of the picture higher
        // on some of its columns, the crests going along it.)
        let pixel = size.round().max(1.0) as i32;
        let lows: Vec<i32> = match wave {
            Some(wave) => self.columns.iter().map(|&column| (low - if crest(column, wave) { pixel } else { 0 }).min(high)).collect(),
            None => vec![low; self.columns.len()],
        };
        // (Where it goes into the water, a line of foam on it: light, darker,
        // by turns, of whole pixels.)
        if under.is_some() {
            let source = frame.rgba.as_chunks::<4>().0;
            for (at, &column) in self.columns.clone().iter().enumerate() {
                let low = lows[at];
                if low <= 0 || low >= high {
                    continue;
                }
                let from = (low as f32 / size) as usize * frame.wide;
                if source.get(from + column).is_some_and(|colour| colour[3] > 0) {
                    let x = left + first + at as i32;
                    let foam = surface[((column + wave.unwrap_or(0)) / 3) % 2];
                    for y in (top + low).max(0)..(top + low + pixel).min(self.high as i32) {
                        let start = (y as usize * self.wide + x as usize) * 4;
                        self.rgba[start..start + 3].copy_from_slice(&foam);
                    }
                }
            }
        }
        let lowest = lows.iter().copied().max().unwrap_or(low);
        for row in (-top).max(0)..lowest.min(self.high as i32 - top) {
            let from = (row as f32 / size) as usize * frame.wide;
            let Some(source) = source.get(from..from + frame.wide) else {
                continue;
            };
            let start = (top + row) as usize * self.wide + (left + first) as usize;
            let line = self.rgba[start * 4..(start + self.columns.len()) * 4].as_chunks_mut::<4>().0;
            for ((pixel, &column), &low) in line.iter_mut().zip(&self.columns).zip(&lows) {
                if row >= low {
                    continue;
                }
                let [red, green, blue, shows] = source[column];
                if plain {
                    match shows {
                        0 => {}
                        255 => pixel[..3].copy_from_slice(&[red, green, blue]),
                        _ => blended(pixel, [red, green, blue], shows as u32),
                    }
                    continue;
                }
                let shows = (shows as f32 * alpha) as u32;
                if shows > 0 {
                    let tinted = [red as f32 * colour[0] / 255.0, green as f32 * colour[1] / 255.0, blue as f32 * colour[2] / 255.0].map(|part| part as u8);
                    blended(pixel, tinted, shows);
                }
            }
        }
    }

    /// A sprite's picture laid through any map, from its pixels to the
    /// screen's (see [`crate::blit::blit`]): turned, sized, slanted.
    pub fn blit(&mut self, frame: &Frame, map: glam::Affine2, paint: &crate::blit::Paint) {
        crate::blit::blit(&mut self.rgba, (self.wide, self.high), &frame.rgba, (frame.wide, frame.high), map, paint);
    }

    /// The same, with what `around` asks laid under it (see `blit_with`).
    pub fn blit_with(&mut self, frame: &Frame, map: glam::Affine2, paint: &crate::blit::Paint, around: &crate::blit::Around) {
        crate::blit::blit_with(&mut self.rgba, (self.wide, self.high), &frame.rgba, (frame.wide, frame.high), map, paint, around);
    }

    /// What of the upper layer `rgba` stands before someone whose feet are at
    /// `feet`, painted again over a box of the picture, in the light of the
    /// place. Pictures laid as `layer` lays them.
    pub fn cover(
        &mut self,
        rgba: &[u8],
        (wide, high): (usize, usize),
        cover: &Cover,
        centre: Vec2,
        close: f32,
        feet: f32,
        (left, top, right, bottom): (i32, i32, i32, i32),
        shade: Shade,
    ) {
        let (left, right) = (left.max(0) as usize, right.clamp(0, self.wide as i32) as usize);
        let (top, bottom) = (top.max(0) as usize, bottom.clamp(0, self.high as i32) as usize);
        let place = |pixel: usize, middle: f32, size: usize| middle + (pixel as f32 - size as f32 / 2.0) / close;
        // (Most stand before nothing: look at the tiles first.)
        let tile = |x: f32, y: f32| -> Option<usize> {
            let (column, row) = (x as usize / Cover::TILE, y as usize / Cover::TILE);
            (x >= 0.0 && y >= 0.0 && column < cover.tiles_wide).then(|| row * cover.tiles_wide + column)
        };
        let near = |x: f32, y: f32| tile(x, y).and_then(|tile| cover.ground_line.get(tile)).is_some_and(|line| *line as f32 > feet);
        let (from, to) = (place(left, centre.x, self.wide), place(right, centre.x, self.wide));
        let (above, below) = (place(top, centre.y, self.high), place(bottom, centre.y, self.high));
        let any = (0..=((below - above) / Cover::TILE as f32) as usize + 1).any(|row| {
            (0..=((to - from) / Cover::TILE as f32) as usize + 1).any(|column| near(from + (column * Cover::TILE) as f32, above + (row * Cover::TILE) as f32))
        });
        if !any {
            return;
        }
        for y in top..bottom {
            let from_y = place(y, centre.y, self.high);
            for x in left..right {
                let along = place(x, centre.x, self.wide);
                if near(along, from_y) && along < wide as f32 && from_y < high as f32 {
                    let source = (from_y as usize * wide + along as usize) * 4;
                    if let Some(&[r, g, b, alpha]) = rgba.get(source..source + 4).and_then(|pixel| <&[u8; 4]>::try_from(pixel).ok())
                        && alpha > 0
                    {
                        let pixel: &mut [u8; 4] = (&mut self.rgba[(y * self.wide + x) * 4..][..4]).try_into().expect("four parts");
                        blended(&mut *pixel, [r, g, b], alpha as u32);
                        let [red, green, blue] = shade.of([pixel[0], pixel[1], pixel[2]]);
                        (pixel[0], pixel[1], pixel[2]) = (red, green, blue);
                    }
                }
            }
        }
    }

    /// The tiles of a piece of the upper layer `rgba`, laid as `layer` lays
    /// the whole of it (`Laid::SeeThrough`), in the light of the place.
    pub fn lay_tiles(
        &mut self,
        rgba: &[u8],
        (wide, high): (usize, usize),
        tiles_wide: usize,
        piece: &crate::images::Piece,
        centre: Vec2,
        close: f32,
        shade: Shade,
    ) {
        let tile = Cover::TILE as f32;
        let on_screen = |at: f32, middle: f32, size: usize| ((at - middle) * close + size as f32 / 2.0).floor() as i32;
        let (left, top, right, bottom) = piece.tile_box;
        let (x0, x1) =
            (on_screen(f32::from(left) * tile, centre.x, self.wide).max(0), on_screen(f32::from(right) * tile, centre.x, self.wide).min(self.wide as i32));
        let (y0, y1) =
            (on_screen(f32::from(top) * tile, centre.y, self.high).max(0), on_screen(f32::from(bottom) * tile, centre.y, self.high).min(self.high as i32));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let mine: std::collections::HashSet<u32> = piece.tiles.iter().copied().collect();
        let place = |pixel: i32, middle: f32, size: usize| middle + (pixel as f32 - size as f32 / 2.0) / close;
        for y in y0..y1 {
            let from_y = place(y, centre.y, self.high);
            if from_y < 0.0 || from_y >= high as f32 {
                continue;
            }
            for x in x0..x1 {
                let along = place(x, centre.x, self.wide);
                if along < 0.0 || along >= wide as f32 {
                    continue;
                }
                let at = (from_y as usize / Cover::TILE) * tiles_wide + along as usize / Cover::TILE;
                if !mine.contains(&(at as u32)) {
                    continue;
                }
                let source = (from_y as usize * wide + along as usize) * 4;
                if let Some(&[r, g, b, alpha]) = rgba.get(source..source + 4).and_then(|pixel| <&[u8; 4]>::try_from(pixel).ok())
                    && alpha > 0
                {
                    let pixel: &mut [u8; 4] = (&mut self.rgba[(y as usize * self.wide + x as usize) * 4..][..4]).try_into().expect("four parts");
                    blended(&mut *pixel, [r, g, b], alpha as u32);
                    let [red, green, blue] = shade.of([pixel[0], pixel[1], pixel[2]]);
                    (pixel[0], pixel[1], pixel[2]) = (red, green, blue);
                }
            }
        }
    }

    /// The lower screen of a canvas over it: its words, its light.
    pub fn over(&mut self, rgba: &[u8]) {
        self.enlarged(&rgba[SCREEN_WIDTH * SCREEN_HEIGHT * 4..]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Night maps each colour to a darker, bluer one, on the console's steps:
    /// black stays black (no veil), and the cast's light then the place's
    /// come to the whole one.
    #[test]
    fn a_light_maps_colours_without_a_veil() {
        let night = Shade::of_tint([20.0, 30.0, 90.0, 120.0]);
        assert_eq!(night.of([0, 0, 0]), [0, 0, 0]);
        let [red, green, blue] = night.of([240, 240, 240]);
        assert!(red < 200 && blue > red && blue > green, "{red} {green} {blue}");
        assert!([red, green, blue].iter().all(|part| part & 0x07 == part >> 5), "on 32 steps");
        assert_eq!(Shade::NONE.of([13, 200, 77]), [13, 200, 77]);
        let cast = Shade::of_tint([20.0, 30.0, 90.0, 60.0]);
        let place = night.after(cast);
        assert!(place.keep.iter().zip(night.keep).all(|(place, whole)| *place >= whole));
    }

    #[test]
    fn a_colour_laid_over_is_mixed_as_its_alpha_says() {
        // (Over every grey, every alpha: the exact blend, rounded, within one.)
        let mut screen = Screen::new(1);
        for under in [0u8, 1, 37, 128, 200, 255] {
            for alpha in [1u8, 64, 128, 200, 254, 255] {
                screen.rgba[..4].copy_from_slice(&[under, under, under, 255]);
                screen.fill(0, 0, 1, 1, [255, 0, 90, alpha]);
                let exact = |over: u8| (over as f32 * alpha as f32 + under as f32 * (255 - alpha) as f32) / 255.0;
                for (part, over) in [255u8, 0, 90].into_iter().enumerate() {
                    assert!((screen.rgba[part] as f32 - exact(over)).abs() <= 1.0, "{under} under {over} at {alpha}");
                }
                assert_eq!(screen.rgba[3], 255);
            }
        }
    }

    #[test]
    fn the_lower_screen_laid_over_is_the_canvas_s_own() {
        // (Its pixels, whole or seen through, each a square of the scale.)
        let mut canvas = vec![0u8; SCREEN_WIDTH * SCREEN_HEIGHT * 2 * 4];
        for (at, pixel) in canvas.as_chunks_mut::<4>().0.iter_mut().enumerate().skip(SCREEN_WIDTH * SCREEN_HEIGHT) {
            pixel.copy_from_slice(&[(at % 251) as u8, (at % 97) as u8, 40, [0, 255, 128][at % 3]]);
        }
        let (mut over, mut whole) = (Screen::new(2), Screen::new(2));
        over.over(&canvas);
        whole.canvas(&canvas[SCREEN_WIDTH * SCREEN_HEIGHT * 4..]);
        assert!(over.rgba == whole.rgba);
    }
}
