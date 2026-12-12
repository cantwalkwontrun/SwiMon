//! Pixel-art riverbank. A second texture lives only during sunrise or sunset.
use eframe::egui::{
    self, Color32, ColorImage, Mesh, Painter, Rect, TextureHandle, TextureId, TextureOptions,
    emath::RectTransform, pos2, vec2,
};

use std::sync::Arc;

pub(super) const HEIGHT: usize = 36;
const PIXEL: f32 = super::SCALE;

const fn ink(rgb: u32) -> Color32 {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

// The two original silhouettes use the same eight inks in daylight and moonlight.
// Rows run from the tips to the roots, so each can bend without moving its base.
const BULRUSH: &[&str] = &[
    "............t............",
    "............t............",
    "............h............",
    "...........Hhh...........",
    "...........Hhh.....t.....",
    "...........Hhh.....t.....",
    "...........Hhh.....h.....",
    "....t.......h.....Hhh....",
    "....t.......t.....Hhh....",
    "....h.......t.....Hhh....",
    "...Hh.......t......h.....",
    "...Hh.......t......t.....",
    "....h.......t....sst.....",
    "....t...l...t....stss....",
    "....t.lll...t...sst......",
    ".....t..ll..t...sst......",
    ".....ts..l..t...lll......",
    "....ssts.l..t...lt.......",
    "..ss..ts.ll.t..slt.L.....",
    ".......tsll.t..ll.LLLL...",
    "......LLsll.t..ll.L...LL.",
    ".......Lsll.t..llLL......",
    ".......LLsllt..lLL.......",
    ".......LLsllt.slLL.......",
    "........LLllt.lLL........",
    "........LLllt.lLL........",
];
const PLUME: &[&str] = &[
    "....PP.............................",
    ".....p..PP.........................",
    "......pp.p.........................",
    "....ppppppp........................",
    ".PPp...ppppppp.....................",
    ".....pp....p..t....................",
    "....PP...pp....t...................",
    "........PP......t..................",
    "................t..................",
    "..............l..t.................",
    "............ll.l..t..........s.....",
    "..........lls..ll.t...l.....sss....",
    ".........lss.ss.l..tlll.....s..s...",
    "........ss....ssLl.t..ll...ssL..s..",
    "......ss.......LsLlt..ll..sLL.L....",
    ".............LL..LLt..ll.LLL...LL..",
    "............L....sLLt.llLLss.....L.",
    "..................lLL..lLLs........",
    "..................lLL..LLss........",
];
const REED_INKS: &[u8; 8] = b"slLthHpP";

struct Colours {
    sky: [Color32; 2],
    hill: Color32,
    shore: Color32,
    water: Color32,
    ripples: [Color32; 2],
    glints: [Color32; 2],
    turf: Color32,
    turf_light: Color32,
    soil: Color32,
    reeds: [Color32; 8],
}

const DAY: Colours = Colours {
    sky: [ink(0x58afe4), ink(0xa3d9ef)],
    hill: ink(0x75aa89),
    shore: ink(0x6ca99d),
    water: ink(0x54aab5),
    ripples: [ink(0x76c2c3), ink(0x91d0c6)],
    glints: [ink(0xc7dba3), ink(0xa3d1b4)],
    turf: ink(0x93b663),
    turf_light: ink(0xbbcc74),
    soil: ink(0x729654),
    reeds: [
        ink(0x426e50),
        ink(0x5b8350),
        ink(0xa2b65f),
        ink(0x758d4e),
        ink(0x805032),
        ink(0xc58a4c),
        ink(0xa38856),
        ink(0xd7be7a),
    ],
};
const NIGHT: Colours = Colours {
    sky: [ink(0x16213d), ink(0x35435e)],
    hill: ink(0x2a3d4d),
    shore: ink(0x3a5062),
    water: ink(0x284558),
    ripples: [ink(0x36566b), ink(0x44677a)],
    glints: [ink(0x90acbc), ink(0x658c9f)],
    turf: ink(0x344e47),
    turf_light: ink(0x466059),
    soil: ink(0x293d3c),
    reeds: [
        ink(0x314f4a),
        ink(0x507464),
        ink(0x769486),
        ink(0x748c7c),
        ink(0x69554e),
        ink(0xa58970),
        ink(0x8e918b),
        ink(0xb1beb3),
    ],
};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Scene {
    width: usize,
    dark: bool,
}

impl Scene {
    // Landscape in the top 36 rows; below it, a transparent strip for the two stands.
    fn atlas_size(self) -> [usize; 2] {
        [
            self.width.max(BULRUSH[0].len() + PLUME[0].len()),
            HEIGHT + BULRUSH.len(),
        ]
    }

    fn pixels(self) -> ColorImage {
        let c = if self.dark { &NIGHT } else { &DAY };
        let mut atlas = ColorImage::filled(self.atlas_size(), Color32::TRANSPARENT);
        let pitch = atlas.width();
        let w = self.width as i32;
        let mut span = |x: i32, y: usize, len: i32, colour: Color32| {
            let row = y * pitch;
            atlas.pixels[row + x.clamp(0, w) as usize..row + (x + len).clamp(0, w) as usize]
                .fill(colour);
        };
        for y in 0..HEIGHT {
            let colour = match y {
                0..20 => c.sky[0].lerp_to_gamma(c.sky[1], (y as f32 + 0.5) / 20.0),
                20 => c.shore,
                21..29 => c.water,
                29 => c.turf_light,
                30..34 => c.turf,
                _ => c.soil,
            };
            span(0, y, w, colour);
        }
        let light = (w as f32 * if self.dark { 0.68 } else { 0.72 }).round() as i32;
        if self.dark {
            for (at, y, bright) in [
                (0.09, 3, false),
                (0.19, 8, true),
                (0.27, 4, false),
                (0.39, 2, true),
                (0.48, 9, false),
                (0.57, 5, true),
                (0.78, 3, false),
                (0.88, 8, true),
                (0.96, 4, false),
            ] {
                let x = (w as f32 * at).round() as i32;
                if (x - light).abs() > 8 {
                    span(x, y, 1, if bright { ink(0x97a9c5) } else { ink(0x667a99) });
                }
            }
            for (y, row) in [
                "...##....",
                "..##.....",
                ".##......",
                "###......",
                "###......",
                ".###....#",
                ".####..##",
                "..######.",
                "....###..",
            ]
            .iter()
            .enumerate()
            {
                for (x, pixel) in row.bytes().enumerate() {
                    if pixel == b'#' {
                        span(
                            light - 4 + x as i32,
                            2 + y,
                            1,
                            if y < 7 { ink(0xd3e4ef) } else { ink(0xacbfd8) },
                        );
                    }
                }
            }
        } else {
            for (y, len) in [3, 5, 7, 7, 7, 5, 3].into_iter().enumerate() {
                span(
                    light - len / 2,
                    3 + y,
                    len,
                    if y < 5 { ink(0xffdf87) } else { ink(0xf4c46a) },
                );
            }
        }
        for x in (0..w).step_by(8) {
            let xf = x as f32;
            let hill = (2.0 * (xf / 41.0).sin() + (xf / 19.0).cos()).round() as i32;
            for y in 16 - hill..20 {
                span(x, y as usize, 8, c.hill);
            }
        }
        for (i, x) in (-11..w).step_by(39).enumerate() {
            let phase = i % 3;
            span(x, 22 + phase, 7 + 2 * phase as i32, c.ripples[0]);
            span(x + 13, 26 - phase, 4, c.ripples[1]);
        }
        for (x, y, len) in [(-2, 21, 4), (-4, 23, 7), (2, 25, 3), (-5, 27, 5)] {
            span(light + x, y, len, c.glints[usize::from(y >= 24)]);
        }
        for x in (12..w).step_by(31) {
            span(x, 32, 3, c.turf_light);
            span(x + 9, 35, 2, c.turf);
        }
        for (x0, mask) in [(0, BULRUSH), (BULRUSH[0].len(), PLUME)] {
            for (y, row) in mask.iter().enumerate() {
                for (x, pixel) in row.bytes().enumerate() {
                    if let Some(i) = REED_INKS.iter().position(|&ink| ink == pixel) {
                        atlas[(x0 + x, HEIGHT + y)] = c.reeds[i];
                    }
                }
            }
        }
        atlas
    }

    fn mesh(self, texture: TextureId, lane: Rect, bends: [f32; 2]) -> Mesh {
        self.frame(texture, lane, bends, None)
    }

    fn frame(self, texture: TextureId, lane: Rect, bends: [f32; 2], fall: Option<f32>) -> Mesh {
        let w = self.width as f32;
        let [aw, ah] = self.atlas_size();
        let rect = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(pos2(x, y), vec2(w, h));
        let land = rect(0.0, 0.0, w, HEIGHT as f32);
        let screen = RectTransform::from_to(land, lane);
        let uv = RectTransform::from_to(
            rect(0., 0., aw as f32, ah as f32),
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
        );
        let mut mesh = Mesh::with_texture(texture);
        let mut emit = |source: Rect, destination: Rect| {
            mesh.add_rect_with_uv(
                screen.transform_rect(destination),
                uv.transform_rect(source),
                Color32::WHITE,
            );
        };
        let mut quad = |source: Rect, destination: Rect| {
            if let Some(time) = fall {
                falling_tiles(destination, time, |tile, moved| {
                    emit(tile.translate(source.min - destination.min), moved);
                });
            } else {
                emit(source, destination);
            }
        };
        quad(land, land);
        let left = (w * 0.05).round().clamp(12., 19.) - 12.;
        let right = w - (w * 0.065).round().clamp(16., 25.) - 19.;
        for (mask, sx, x, base, bend) in [
            (BULRUSH, 0, left, 32, bends[0]),
            (PLUME, BULRUSH[0].len(), right, 31, bends[1]),
        ] {
            if sx != 0 && self.width < 96 {
                continue;
            }
            let width = mask[0].len() as f32;
            let top = base + 1 - mask.len();
            reed_bands(mask.len(), bend, |row, rows, dx| {
                quad(
                    rect(sx as f32, (HEIGHT + row) as f32, width, rows as f32),
                    rect(x + dx as f32, (top + row) as f32, width, rows as f32),
                );
            });
        }
        mesh
    }
}

// Use the same grid for the landscape and both reed sprites. Lower tiles
// start first, then the rows above them drop into the gaps like falling sand.
const FALL_SECONDS: f32 = 2.1;
fn falling_tiles(area: Rect, seconds: f32, mut emit: impl FnMut(Rect, Rect)) {
    const BLOCK: i32 = 3;
    let first = |v: f32| (v as i32).div_euclid(BLOCK) * BLOCK;
    for x in (first(area.left())..area.right() as i32).step_by(BLOCK as usize) {
        let hash = (x as u32).wrapping_mul(0x9e37_79b9);
        // Mix the low bits back in so neighbouring columns don't form stripes.
        let hash = (hash ^ (hash >> 16)).wrapping_mul(0x85eb_ca6b);
        let delay = (hash >> 24) as f32 / 256. * 0.48;
        for y in (first(area.top())..area.bottom() as i32).step_by(BLOCK as usize) {
            let start = delay + (HEIGHT as i32 - BLOCK - y) as f32 * 0.032;
            if seconds <= start {
                continue;
            }
            let progress = ((seconds - start) / 0.55).min(1.);
            let distance = (HEIGHT as f32 * (1. - progress * progress)).round();
            let tile = area.intersect(Rect::from_min_size(
                pos2(x as f32, y as f32),
                vec2(BLOCK as f32, BLOCK as f32),
            ));
            let moved = tile.translate(vec2(0., -distance));
            if moved.bottom() > 0. {
                emit(tile, moved);
            }
        }
    }
}

// Group rows sharing the same displacement: a still plant is a single quad.
fn reed_bands(height: usize, bend: f32, mut emit: impl FnMut(usize, usize, i32)) {
    if bend.abs() < 0.5 {
        emit(0, height, 0);
        return;
    }
    let offset =
        |row: usize| (bend * (1. - row as f32 / (height - 1) as f32).powf(1.7)).round() as i32;
    let (mut first, mut dx) = (0, offset(0));
    for row in 1..height {
        let next = offset(row);
        if next != dx {
            emit(first, row - first, dx);
            first = row;
            dx = next;
        }
    }
    emit(first, height - first, dx);
}

// Seconds of calm after a gust, length of its sway, strength. Variation never
// consumes the hippo's own random sequence or advances while the app is hidden.
const GUSTS: [(f32, f32, f32); 5] = [
    (16.8, 2.05, 1.0),
    (22.4, 1.87, 0.90),
    (12.3, 2.22, 1.12),
    (23.8, 2.12, 0.98),
    (14.7, 1.98, 1.05),
];
const LAG: f32 = 0.24;

struct Breeze {
    time: f32,
    cycle: usize,
}

impl Default for Breeze {
    fn default() -> Self {
        Self {
            time: -1.2,
            cycle: 0,
        }
    }
}

impl Breeze {
    fn settle(&mut self) {
        if self.time >= 0.0 {
            self.time = -GUSTS[self.cycle].0;
            self.cycle = (self.cycle + 1) % GUSTS.len();
        }
    }
    fn advance(&mut self, dt: f32, enabled: bool) -> [f32; 2] {
        if !enabled {
            self.settle();
            return [0.; 2];
        }
        self.time += dt;
        let (_, duration, strength) = GUSTS[self.cycle];
        if self.time >= duration + LAG {
            self.settle();
        }
        if self.time <= 0.0 {
            return [0.; 2];
        }
        let sway = |t: f32| {
            let t = t / duration;
            let (fraction, amplitude) = if !(0.0..1.0).contains(&t) {
                return 0.;
            } else if t < 0.62 {
                (t / 0.62, 1.)
            } else {
                ((t - 0.62) / 0.38, -0.32)
            };
            amplitude * (std::f32::consts::PI * fraction).sin().powi(2)
        };
        [
            3. * strength * sway(self.time),
            4.2 * strength * sway(self.time - LAG),
        ]
    }
}

#[derive(Default)]
pub(super) struct Riverbank {
    cached: Option<CachedBank>,
    outgoing: Option<(CachedBank, f32)>,
    breeze: Breeze,
}

struct CachedBank {
    scene: Scene,
    texture: TextureHandle,
    still: (Rect, Arc<Mesh>),
}

impl CachedBank {
    fn new(scene: Scene, lane: Rect, painter: &Painter) -> Self {
        let texture =
            painter
                .ctx()
                .load_texture("hippo-riverbank", scene.pixels(), TextureOptions::NEAREST);
        let still = (lane, Arc::new(scene.mesh(texture.id(), lane, [0.; 2])));
        Self {
            scene,
            texture,
            still,
        }
    }
    fn pose(&mut self, lane: Rect, bends: [f32; 2]) -> Arc<Mesh> {
        if bends.iter().any(|bend| bend.abs() >= 0.5) {
            return Arc::new(self.scene.mesh(self.texture.id(), lane, bends));
        }
        if self.still.0 != lane {
            self.still = (
                lane,
                Arc::new(self.scene.mesh(self.texture.id(), lane, [0.; 2])),
            );
        }
        Arc::clone(&self.still.1)
    }
}

impl Riverbank {
    pub(super) fn settle(&mut self) {
        self.breeze.settle();
        self.outgoing = None;
    }
    pub(super) fn paint(
        &mut self,
        painter: &Painter,
        lane: Rect,
        dark: bool,
        dt: f32,
        motion: bool,
    ) {
        if !lane.is_finite() || !lane.is_positive() {
            return;
        }
        let limit = painter.ctx().input(|i| i.max_texture_side);
        if limit < HEIGHT + BULRUSH.len() {
            return;
        }
        let width = ((lane.width() / PIXEL).round() as usize).clamp(1, limit);
        let scene = Scene { width, dark };
        if self.cached.as_ref().is_some_and(|bank| bank.scene != scene) {
            self.outgoing = self
                .cached
                .take()
                .filter(|old| motion && old.scene.width == width)
                .map(|old| (old, 0.));
        }
        let bank = self
            .cached
            .get_or_insert_with(|| CachedBank::new(scene, lane, painter));
        if let Some((old, seconds)) = &mut self.outgoing {
            *seconds += dt;
            if motion && *seconds < FALL_SECONDS {
                self.breeze.settle();
                painter.add(egui::Shape::mesh(old.pose(lane, [0.; 2])));
                let incoming = scene.frame(bank.texture.id(), lane, [0.; 2], Some(*seconds));
                if !incoming.indices.is_empty() {
                    painter.add(egui::Shape::mesh(incoming));
                }
                return;
            }
            self.outgoing = None;
        }
        let bends = self.breeze.advance(dt, motion);
        painter.add(egui::Shape::mesh(bank.pose(lane, bends)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Composite the real mesh's nearest-neighbour quads in logical pixels.
    fn raster(scene: Scene, bends: [f32; 2]) -> ColorImage {
        let mut out = ColorImage::filled([scene.width, HEIGHT], Color32::TRANSPARENT);
        composite(&mut out, scene, bends, None);
        out
    }

    fn composite(out: &mut ColorImage, scene: Scene, bends: [f32; 2], fall: Option<f32>) {
        let atlas = scene.pixels();
        let bounds = Rect::from_min_size(egui::Pos2::ZERO, vec2(scene.width as f32, HEIGHT as f32));
        let mesh = scene.frame(TextureId::Managed(1), bounds, bends, fall);
        assert!(mesh.is_valid());
        let (quads, remainder) = mesh.vertices.as_chunks::<4>();
        assert!(remainder.is_empty());
        for q in quads {
            let [aw, ah] = atlas.size;
            let sx = (q[0].uv.x * aw as f32).round() as usize;
            let sy = (q[0].uv.y * ah as f32).round() as usize;
            let x = q[0].pos.x.round() as i32;
            let y = q[0].pos.y.round() as i32;
            let w = (q[3].pos.x - q[0].pos.x).round() as usize;
            let h = (q[3].pos.y - q[0].pos.y).round() as usize;
            assert_eq!(sx + w, (q[3].uv.x * aw as f32).round() as usize);
            assert_eq!(sy + h, (q[3].uv.y * ah as f32).round() as usize);
            for dy in 0..h {
                for dx in 0..w {
                    let px = x + dx as i32;
                    let colour = atlas[(sx + dx, sy + dy)];
                    let py = y + dy as i32;
                    if (0..scene.width as i32).contains(&px) && py >= 0 && colour.a() != 0 {
                        out[(px as usize, py as usize)] = colour;
                    }
                }
            }
        }
    }

    #[test]
    fn pixel_fall_covers_every_tile_in_both_directions() {
        for width in [1, 95, 320, 737] {
            for dark in [true, false] {
                let target = Scene { width, dark };
                let before = raster(Scene { width, dark: !dark }, [0.; 2]);
                let after = raster(target, [0.; 2]);
                for time in [0., 1., FALL_SECONDS] {
                    let mut pixels = before.clone();
                    composite(&mut pixels, target, [0.; 2], Some(time));
                    assert_eq!(pixels == before, time == 0.);
                    assert_eq!(pixels == after, time == FALL_SECONDS);
                }
            }
        }
    }

    #[test]
    fn pixel_fall_reuses_textures_and_is_cancelled_by_sleep_resize_or_reduced_motion() {
        let ctx = egui::Context::default();
        let mut bank = Riverbank::default();
        let pass = |bank: &mut Riverbank, dark, width, motion| {
            let out = ctx.run_ui(Default::default(), |ui| {
                let lane = Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 72.));
                bank.paint(ui.painter(), lane, dark, 0.1, motion);
            });
            let uploaded = out
                .textures_delta
                .set
                .iter()
                .any(|(k, _)| *k == bank.cached.as_ref().unwrap().texture.id());
            out.drop_without_applying_deltas();
            (bank.outgoing.is_some(), uploaded)
        };
        assert_eq!(pass(&mut bank, false, 640., true), (false, true));
        assert_eq!(pass(&mut bank, true, 640., true), (true, true));
        assert_eq!(pass(&mut bank, true, 640., true), (true, false));
        bank.settle();
        assert_eq!(pass(&mut bank, true, 640., true), (false, false));
        assert_eq!(pass(&mut bank, false, 640., true), (true, true));
        assert_eq!(pass(&mut bank, false, 640., false), (false, false));
        assert_eq!(pass(&mut bank, true, 640., true), (true, true));
        assert_eq!(pass(&mut bank, true, 850., true), (false, true));
    }

    #[test]
    fn both_themes_keep_their_sky_reflections_and_planted_reed_roots() {
        for width in [160, 320, 736] {
            for dark in [false, true] {
                let scene = Scene { width, dark };
                let c = if dark { &NIGHT } else { &DAY };
                let light = (width as f32 * if dark { 0.68 } else { 0.72 }).round() as usize;
                let rest = raster(scene, [0.; 2]);
                assert!(rest.pixels.iter().all(|p| p.a() == 255));
                assert_eq!(
                    rest[(light - 1, if dark { 2 } else { 3 })],
                    if dark { ink(0xd3e4ef) } else { ink(0xffdf87) }
                );
                if dark {
                    assert_eq!(rest[(light + 2, 5)], rest[(light + 7, 5)], "open crescent");
                    assert_eq!(
                        rest[((width as f32 * 0.09).round() as usize, 3)],
                        ink(0x667a99)
                    );
                }
                assert_eq!(rest[(light, 21)], c.glints[0]);
                let flexed = raster(scene, [3., 4.2]);
                let mut changes = [0, 0];
                for y in 0..HEIGHT {
                    for x in 0..width {
                        if rest[(x, y)] != flexed[(x, y)] {
                            assert!(
                                y < 30 && (x < 40 || x + 48 >= width),
                                "moved outside reeds: {x},{y}"
                            );
                            changes[usize::from(x >= 40)] += 1;
                        }
                    }
                }
                assert!(changes.into_iter().all(|count| count > 20));
                let texture = TextureId::Managed(1);
                let lane = Rect::from_min_size(pos2(3., 9.), vec2(2. * width as f32, 72.));
                assert_eq!(scene.mesh(texture, lane, [0.; 2]).indices.len(), 3 * 6);
                assert!(scene.mesh(texture, lane, [3., 4.2]).indices.len() <= 12 * 6);
            }
        }
        for width in [1, 25, 95, 96] {
            assert!(
                raster(Scene { width, dark: true }, [3., 4.2])
                    .pixels
                    .iter()
                    .all(|p| p.a() == 255)
            );
        }
    }

    #[test]
    fn breezes_travel_to_the_plumes_recoil_and_settle_between_gusts() {
        let mut wind = Breeze::default();
        assert_eq!(wind.advance(1.1, true), [0.; 2]);
        let [left, right] = wind.advance(0.3, true);
        assert!(left > 0.5 && right == 0.);
        let [left, right] = wind.advance(0.65, true);
        assert!(left > 2. && right > 3.);
        let [left, right] = wind.advance(0.99, true);
        assert!(left < 0. && right < 0.);
        assert_eq!(wind.advance(0.6, true), [0.; 2]);
        assert!((12.0..=24.0).contains(&-wind.time));
        assert_eq!(wind.advance(12.0, true), [0.; 2]);
        assert!(wind.advance(5.4, true)[0] > 1.);
        assert_eq!(wind.advance(0.1, false), [0.; 2]);
        let calm = wind.time;
        assert_eq!(wind.advance(5000., false), [0.; 2]);
        assert_eq!(wind.time, calm);
        assert_eq!(
            wind.advance(0.1, true),
            [0.; 2],
            "do not replay a hidden or reduced-motion gust"
        );
    }

    #[test]
    fn frames_reuse_the_texture_and_still_mesh_but_follow_theme_width_and_lane_position() {
        let ctx = egui::Context::default();
        let mut bank = Riverbank::default();
        let mut pass = |dark: bool, width: f32, y: f32, dt: f32, enabled: bool| {
            let output = ctx.run_ui(Default::default(), |ui| {
                let lane = Rect::from_min_size(pos2(0., y), vec2(width, 72.));
                bank.paint(ui.painter(), lane, dark, dt, enabled);
            });
            let cached = bank.cached.as_ref().unwrap();
            let id = cached.texture.id();
            let uploaded = output.textures_delta.set.iter().any(|(k, _)| *k == id);
            let mesh = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Mesh(mesh) if mesh.texture_id == id => Some(Arc::clone(mesh)),
                    _ => None,
                })
                .unwrap();
            output.drop_without_applying_deltas();
            (mesh, uploaded)
        };
        let (calm, upload) = pass(false, 640., 0., 0., true);
        assert!(upload);
        let (same, upload) = pass(false, 640., 0., 0.1, true);
        assert!(!upload && Arc::ptr_eq(&calm, &same));
        let (gust, upload) = pass(false, 640., 0., 1.75, true);
        assert!(!upload && gust.vertices.len() > calm.vertices.len());
        let (stopped, upload) = pass(false, 640., 0., 0.1, false);
        assert!(!upload && Arc::ptr_eq(&stopped, &calm));
        let (moved, upload) = pass(false, 640., 30., 0., false);
        assert!(!upload && moved.vertices[0].pos.y == 30.);
        let (night, upload) = pass(true, 640., 30., 0., false);
        assert!(upload && night.texture_id != moved.texture_id);
        let (wider, upload) = pass(true, 900., 30., 0., false);
        assert!(upload && wider.texture_id != night.texture_id);
    }

    #[test]
    #[ignore = "writes frames for a local sunrise and sunset preview"]
    fn render_pixel_fall_preview() {
        std::fs::create_dir_all(".build/pixel-fall").unwrap();
        for n in 0..64 {
            let dark = n < 32;
            let mut frame = raster(
                Scene {
                    width: 320,
                    dark: !dark,
                },
                [0.; 2],
            );
            composite(
                &mut frame,
                Scene { width: 320, dark },
                [0.; 2],
                Some((n % 32) as f32 / 10.),
            );
            let pixels = image::RgbaImage::from_fn(640, 72, |x, y| {
                image::Rgba(frame[((x / 2) as usize, (y / 2) as usize)].to_array())
            });
            pixels
                .save(format!(".build/pixel-fall/{n:02}.png"))
                .unwrap();
        }
    }

    #[test]
    #[ignore = "writes a local contact sheet for visual review"]
    fn render_riverbank_preview() {
        const WIDTH: usize = 320;
        let mut sheet = image::RgbaImage::new((WIDTH * 2) as u32, (HEIGHT * 8) as u32);
        for (n, (dark, bends)) in [
            (false, [0.; 2]),
            (false, [3., 4.2]),
            (true, [0.; 2]),
            (true, [3., 4.2]),
        ]
        .into_iter()
        .enumerate()
        {
            let scene = raster(Scene { width: WIDTH, dark }, bends);
            let ctx = egui::Context::default();
            let out = ctx.run_ui(Default::default(), |ui| {
                super::super::draw_scene(
                    ui.painter(),
                    pos2(238., 20.),
                    true,
                    false,
                    super::super::Mood::Content,
                    None,
                    crate::theme::Palette::new(dark),
                );
            });
            for y in 0..HEIGHT * 2 {
                for x in 0..WIDTH * 2 {
                    sheet.put_pixel(
                        x as u32,
                        (n * HEIGHT * 2 + y) as u32,
                        image::Rgba(scene[(x / 2, y / 2)].to_array()),
                    );
                }
            }
            for shape in &out.shapes {
                if let egui::Shape::Rect(p) = &shape.shape {
                    for y in p.rect.top() as usize..(p.rect.bottom() as usize).min(HEIGHT * 2) {
                        for x in p.rect.left() as usize..(p.rect.right() as usize).min(WIDTH * 2) {
                            sheet.put_pixel(
                                x as u32,
                                (n * HEIGHT * 2 + y) as u32,
                                image::Rgba(p.fill.to_array()),
                            );
                        }
                    }
                }
            }
            out.drop_without_applying_deltas();
        }
        std::fs::create_dir_all(".build").unwrap();
        sheet.save(".build/riverbank-review.png").unwrap();
    }
}
