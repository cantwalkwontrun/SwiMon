//! A tiny code-drawn footer hippo. No assets, threads or background timers.
mod riverbank;
mod sun;

use crate::hippo_antics::{Antic, Antics, Playing};
use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use std::time::{Duration, Instant};

const FRAME_INTERVAL: Duration = Duration::from_millis(100);
const SCALE: f32 = 2.0;
const SPRITE_HEIGHT: f32 = 26.0;
pub(crate) const FOOTER_LANE_HEIGHT: u32 = riverbank::HEIGHT as u32 * SCALE as u32;
const SPRITE_WIDTH: f32 = 38.0;
const SPRITE_SIZE: Vec2 = Vec2::new(SPRITE_WIDTH * SCALE, SPRITE_HEIGHT * SCALE);
const HIPPO_OUTLINE: Color32 = Color32::from_rgb(60, 60, 86);
const MOUTH_INTERIOR: Color32 = Color32::from_rgb(93, 44, 61);
const IVORY: Color32 = Color32::from_rgb(255, 237, 182);
const GRASS: Color32 = Color32::from_rgb(82, 153, 73);
pub(crate) const HIPPO_BODY: Color32 = Color32::from_rgb(155, 162, 187);
const HAT_OUTLINE: Color32 = Color32::from_rgb(24, 29, 43);
const HAT_CROWN: Color32 = Color32::from_rgb(57, 64, 85);
const HAT_HIGHLIGHT: Color32 = Color32::from_rgb(128, 142, 165);
const HAT_BAND: Color32 = Color32::from_rgb(173, 91, 110);
const MONOCLE_GOLD: Color32 = Color32::from_rgb(255, 218, 128);
const REACTION_DURATION: Duration = Duration::from_millis(2500);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mood {
    #[default]
    Content,
    Curious,
    Thinking,
    Happy,
    Worried,
    Surprised,
}

#[derive(Default)]
pub struct Runner {
    phase: f32,
    last_time: Option<f64>,
    sleeping: bool,
    reaction: Option<(Mood, Instant)>,
    antics: Antics,
    riverbank: riverbank::Riverbank,
    sun: sun::Sun,
    preview_until: Option<Instant>,
}

impl Runner {
    pub fn reference_city(&self) -> Option<(&'static str, crate::model::RiverLocation)> {
        self.sun.zone
    }

    pub fn preview_cycle(&mut self) {
        self.preview_until = Some(Instant::now() + Duration::from_secs(4));
    }

    pub fn pause_for_display_sleep(&mut self) {
        self.preview_until = None;
        self.sleeping = true;
        self.last_time = None;
        self.antics.cancel();
        self.riverbank.settle();
    }

    pub fn react(&mut self, mood: Mood) {
        self.reaction = Some((mood, Instant::now() + REACTION_DURATION));
    }

    fn mood_at(&mut self, context: Mood, now: Instant) -> Mood {
        self.reaction = self.reaction.filter(|(_, deadline)| now < *deadline);
        if self.sleeping {
            Mood::Surprised
        } else if context != Mood::Content {
            context
        } else {
            self.reaction.map_or(Mood::Content, |(mood, _)| mood)
        }
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        context: Mood,
        location: Option<crate::model::RiverLocation>,
    ) {
        let (time, visible, input) = ui.input(|input| {
            (
                input.time,
                input.viewport().visible() != Some(false),
                input.events.iter().any(|event| {
                    matches!(
                        event,
                        egui::Event::PointerMoved(_)
                            | egui::Event::PointerButton { pressed: true, .. }
                            | egui::Event::Key { pressed: true, .. }
                            | egui::Event::MouseWheel { .. }
                    )
                }),
            )
        });
        if input {
            self.sleeping = false;
        }
        let mood = self.mood_at(context, Instant::now());
        let (lane, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), FOOTER_LANE_HEIGHT as f32),
            egui::Sense::hover(),
        );
        // Keep text padding, but let the hippo reach the actual footer edges.
        let lane = Rect::from_min_max(
            Pos2::new((lane.left() - 16.0).max(ui.clip_rect().left()), lane.top()),
            Pos2::new(
                (lane.right() + 16.0).min(ui.clip_rect().right()),
                lane.bottom(),
            ),
        );
        if !visible || !ui.is_rect_visible(lane) {
            self.preview_until = None;
            self.last_time = None;
            self.riverbank.settle();
            return;
        }
        // Some backends skip UI passes entirely for an obscured window. Don't
        // resume an old gust halfway through after restoring it.
        if self.last_time.is_some_and(|last| time - last > 1.0) {
            self.riverbank.settle();
        }
        let elapsed = self
            .last_time
            .map_or(0.0, |last| (time - last).clamp(0.0, 0.2) as f32);
        self.last_time = Some(time);
        let travel = (lane.width() - SPRITE_SIZE.x).max(0.0);
        let old_direction = self.phase < 1.0;
        if !matches!(mood, Mood::Surprised | Mood::Thinking | Mood::Worried)
            && self.antics.moving()
            && travel > 0.0
        {
            let speed = if self
                .antics
                .playing
                .is_some_and(|active| matches!(active.kind, Antic::Fire | Antic::SmokeFire))
            {
                56.0
            } else {
                32.0
            };
            self.phase = (self.phase + elapsed * speed / travel).rem_euclid(2.0);
        }
        let facing_right = self.phase < 1.0;
        self.antics.advance(
            elapsed,
            mood == Mood::Content,
            old_direction != facing_right,
        );
        let fraction = if facing_right {
            self.phase
        } else {
            2.0 - self.phase
        };
        let origin = egui::pos2(
            lane.left() + fraction * travel,
            lane.bottom() - SPRITE_SIZE.y,
        );
        let palette = crate::theme::Palette::new(ui.visuals().dark_mode);
        let painter = ui.painter().with_clip_rect(lane.intersect(ui.clip_rect()));
        if ui.input(|i| i.events.contains(&egui::Event::WindowFocused(true))) {
            // Also pick up changes if the native notification-area window is unavailable.
            crate::theme::refresh_client_animations();
        }
        let animating = !self.sleeping && mood != Mood::Surprised;
        self.preview_until = self.preview_until.filter(|end| Instant::now() < *end);
        let night = self.sun.night(location) ^ self.preview_until.is_some();
        self.riverbank.paint(
            &painter,
            lane,
            night,
            elapsed,
            animating
                && ui.style().animation_time > 0.0
                && crate::theme::client_animations_enabled(),
        );
        let stride = ((time * 8.0) as u64).is_multiple_of(2);
        draw_scene(
            &painter,
            origin,
            facing_right,
            stride,
            mood,
            self.antics.playing,
            palette,
        );
        if animating {
            // egui subtracts the predicted rendering time from delayed repaints.
            let render_time = ui.input(|input| input.predicted_dt.max(0.0));
            ui.ctx()
                .request_repaint_after(FRAME_INTERVAL + Duration::from_secs_f32(render_time));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mouth {
    Closed,
    Chewing(u8),
    Yawning(u8),
}

fn draw_scene(
    painter: &egui::Painter,
    mut origin: Pos2,
    mut facing_right: bool,
    mut stride: bool,
    mut mood: Mood,
    playing: Option<Playing>,
    palette: crate::theme::Palette,
) {
    let mut mouth = Mouth::Closed;
    if let Some(active) = playing {
        let progress = active.progress();
        match active.kind {
            Antic::Jump => {
                origin.y -= SCALE * 8.0 * 4.0 * progress * (1.0 - progress);
                mood = Mood::Happy;
            }
            Antic::Graze => {
                if let Some(opening) = grazing_opening(active.elapsed) {
                    mouth = Mouth::Chewing(opening);
                }
                stride = false;
            }
            Antic::Bump => {
                facing_right = !facing_right;
                origin.x += (active.elapsed * 30.0).sin();
                mood = Mood::Surprised;
            }
            Antic::Fire | Antic::SmokeFire => mood = Mood::Surprised,
            Antic::Dapper => {
                mood = Mood::Happy;
                stride = false;
            }
            Antic::Smoke | Antic::Poop => stride = false,
            Antic::Yawn => {
                let opening = yawn_opening(progress);
                if opening > 0 {
                    mouth = Mouth::Yawning(opening);
                }
                mood = Mood::Curious;
                stride = false;
            }
        }
    }
    origin = origin.round();
    if mouth == Mouth::Closed {
        draw_hippo(painter, origin, facing_right, stride, mood, palette);
    } else {
        draw_hippo_with_mouth(painter, origin, facing_right, stride, mood, palette, mouth);
    }
    if let Some(active) = playing {
        draw_props(painter, origin, facing_right, active, palette);
    }
}

fn yawn_opening(progress: f32) -> u8 {
    let open = (progress / 0.32).min((1.0 - progress) / 0.30);
    (open.clamp(0.0, 1.0) * 9.0).round() as u8
}

fn grazing_opening(elapsed: f32) -> Option<u8> {
    const CHEW: [Option<u8>; 6] = [None, Some(2), Some(3), Some(2), None, None];
    CHEW[(elapsed * 10.0) as usize % CHEW.len()]
}

fn draw_props(
    painter: &egui::Painter,
    origin: Pos2,
    facing_right: bool,
    active: Playing,
    palette: crate::theme::Palette,
) {
    let pixel = |x: f32, y: f32, width: f32, height: f32, colour: Color32| {
        let x = if facing_right {
            x
        } else {
            SPRITE_WIDTH - x - width
        };
        painter.rect_filled(
            Rect::from_min_size(
                origin + Vec2::new(x * SCALE, y * SCALE),
                Vec2::new(width * SCALE, height * SCALE),
            ),
            0.0,
            colour,
        );
    };
    let beat = (active.elapsed * 10.0) as u32;
    match active.kind {
        Antic::Yawn => {} // The yawn is part of the hippo pose.
        Antic::Jump => {
            for x in [6.0, 22.0] {
                pixel(
                    x,
                    24.0 + 8.0 * 4.0 * active.progress() * (1.0 - active.progress()),
                    3.0,
                    1.0,
                    palette.muted,
                );
            }
        }
        Antic::Graze => {
            for x in [31.0, 34.0, 37.0] {
                pixel(x, 21.0, 1.0, 3.0, GRASS);
                pixel(x - 1.0, 20.0, 1.0, 1.0, GRASS);
            }
            let bite_height =
                grazing_opening(active.elapsed).map_or(15.0, |jaw| 14.0 + f32::from(jaw));
            pixel(35.0, bite_height, 3.0, 1.0, GRASS);
            pixel(37.0, bite_height - 1.0, 1.0, 1.0, GRASS);
        }
        Antic::Smoke => {
            pixel(34.0, 15.0, 4.0, 1.0, Color32::from_gray(224));
            pixel(38.0, 15.0, 1.0, 1.0, Color32::from_rgb(236, 111, 57));
            for index in 0..3 {
                let rise = ((beat + index * 3) % 10) as f32;
                pixel(36.0 - index as f32, 12.0 - rise, 2.0, 2.0, palette.muted);
            }
        }
        Antic::Dapper => {
            // A tiny hat-tip twice during the pose; all parts mirror with the hippo.
            let tip =
                if (1.2..1.8).contains(&active.elapsed) || (4.0..4.6).contains(&active.elapsed) {
                    1.0
                } else {
                    0.0
                };
            pixel(23.0 + tip, -6.0 - tip, 8.0, 8.0, HAT_OUTLINE);
            pixel(24.0 + tip, -5.0 - tip, 6.0, 6.0, HAT_CROWN);
            pixel(24.0 + tip, -5.0 - tip, 1.0, 5.0, HAT_HIGHLIGHT);
            pixel(24.0 + tip, 0.0 - tip, 6.0, 1.0, HAT_BAND);
            pixel(21.0 + tip, 2.0 - tip, 12.0, 2.0, HAT_OUTLINE);
            pixel(22.0 + tip, 2.0 - tip, 10.0, 1.0, HAT_HIGHLIGHT);
            // A gold ring around the eye, with a short chain to the cheek.
            pixel(25.0, 5.0, 3.0, 1.0, MONOCLE_GOLD);
            pixel(24.0, 6.0, 1.0, 4.0, MONOCLE_GOLD);
            pixel(28.0, 6.0, 1.0, 4.0, MONOCLE_GOLD);
            pixel(25.0, 10.0, 3.0, 1.0, MONOCLE_GOLD);
            pixel(24.0, 10.0, 1.0, 1.0, MONOCLE_GOLD);
            pixel(23.0, 11.0, 1.0, 2.0, MONOCLE_GOLD);
            pixel(24.0, 13.0, 1.0, 1.0, MONOCLE_GOLD);
        }
        Antic::Bump => {
            let colours = [
                palette.warning,
                palette.accent,
                Color32::from_rgb(223, 129, 190),
            ];
            for (index, colour) in colours.into_iter().enumerate() {
                let x = 12.0 + ((beat + index as u32 * 7) % 16) as f32;
                pixel(x, if index % 2 == 0 { 0.0 } else { -3.0 }, 2.0, 1.0, colour);
                pixel(
                    x + 1.0,
                    if index % 2 == 0 { -1.0 } else { -4.0 },
                    1.0,
                    3.0,
                    colour,
                );
            }
        }
        Antic::Fire | Antic::SmokeFire => {
            for index in 0..5 {
                let height = 5.0 + ((beat + index * 2) % 6) as f32;
                let x = 5.0 + index as f32 * 4.0;
                pixel(
                    x,
                    12.0 - height,
                    3.0,
                    height,
                    Color32::from_rgb(241, 114, 39),
                );
                pixel(
                    x + 1.0,
                    12.0 - height / 2.0,
                    1.0,
                    height / 2.0,
                    Color32::from_rgb(255, 219, 87),
                );
            }
        }
        Antic::Poop => {
            for index in 0..5 {
                let t = (active.progress() * 1.7 - index as f32 * 0.12).clamp(0.0, 1.0);
                if t > 0.0 && t < 1.0 {
                    pixel(
                        -2.0 - 17.0 * t,
                        15.0 - 18.0 * t * (1.0 - t) + 8.0 * t,
                        2.0,
                        2.0,
                        Color32::from_rgb(133, 91, 59),
                    );
                }
            }
        }
    }
}

fn draw_hippo(
    painter: &egui::Painter,
    origin: Pos2,
    facing_right: bool,
    stride: bool,
    mood: Mood,
    palette: crate::theme::Palette,
) {
    draw_hippo_with_mouth(
        painter,
        origin,
        facing_right,
        stride,
        mood,
        palette,
        Mouth::Closed,
    );
}

fn draw_hippo_with_mouth(
    painter: &egui::Painter,
    origin: Pos2,
    facing_right: bool,
    stride: bool,
    mood: Mood,
    palette: crate::theme::Palette,
    mouth: Mouth,
) {
    let pixel = |x: f32, y: f32, width: f32, height: f32, colour: Color32| {
        let x = if facing_right {
            x
        } else {
            SPRITE_WIDTH - x - width
        };
        painter.rect_filled(
            Rect::from_min_size(
                origin + Vec2::new(x * SCALE, y * SCALE),
                Vec2::new(width * SCALE, height * SCALE),
            ),
            0.0,
            colour,
        );
    };
    let shade = Color32::from_rgb(126, 133, 160);
    let highlight = Color32::from_rgb(177, 185, 203);
    let muzzle = Color32::from_rgb(191, 176, 194);
    let pink = Color32::from_rgb(207, 147, 163);
    let standing = matches!(mouth, Mouth::Yawning(_))
        || matches!(mood, Mood::Thinking | Mood::Worried | Mood::Surprised);
    let swing = if standing {
        0.0
    } else if stride {
        1.0
    } else {
        -1.0
    };

    // The far legs go behind the silhouette, so the belly naturally hides
    // their upper ends. The near pair is painted over the belly below.
    for x in [4.0 + swing, 21.0 - swing] {
        pixel(x, 17.0, 4.0, 7.0, HIPPO_OUTLINE);
        pixel(x + 1.0, 17.0, 2.0, 6.0, HIPPO_BODY);
    }
    for (x, y, w, h) in [
        (1.0, 12.0, 4.0, 2.0),
        (1.0, 13.0, 2.0, 3.0), // short tail
        (3.0, 11.0, 4.0, 7.0),
        (4.0, 9.0, 5.0, 11.0),
        (6.0, 7.0, 16.0, 14.0),
        (9.0, 6.0, 10.0, 16.0),
        (18.0, 8.0, 8.0, 13.0),
        (22.0, 7.0, 7.0, 13.0), // neck
        (24.0, 5.0, 9.0, 11.0),
        (26.0, 3.0, 3.0, 4.0), // rounded ear
        (30.0, 4.0, 2.0, 3.0),
    ] {
        pixel(x, y, w, h, HIPPO_OUTLINE);
    }
    for (x, y, w, h) in [
        (4.0, 12.0, 3.0, 5.0),
        (5.0, 10.0, 4.0, 9.0),
        (7.0, 8.0, 14.0, 12.0),
        (10.0, 7.0, 8.0, 14.0),
        (19.0, 9.0, 6.0, 11.0),
        (23.0, 8.0, 5.0, 11.0),
        (25.0, 6.0, 7.0, 9.0),
        (27.0, 4.0, 1.0, 2.0),
    ] {
        pixel(x, y, w, h, HIPPO_BODY);
    }
    pixel(7.0, 18.0, 2.0, 2.0, shade);
    pixel(9.0, 19.0, 14.0, 1.0, shade);
    pixel(11.0, 8.0, 6.0, 1.0, highlight);
    pixel(27.0, 4.0, 1.0, 1.0, pink);

    for (x, joint, sides) in [(9.0 + swing, 18.0, 21.0), (26.0 - swing, 17.0, 20.0)] {
        // Start the outline below the joint. Extend the uninterrupted fill
        // upwards through the belly contour so there's no crosswise seam.
        pixel(x, sides, 4.0, 25.0 - sides, HIPPO_OUTLINE);
        pixel(x + 1.0, joint, 2.0, 24.0 - joint, HIPPO_BODY);
    }

    if let Mouth::Yawning(jaw) = mouth {
        let top = 13.0 - f32::from(jaw);
        let tongue = Color32::from_rgb(193, 102, 125);
        pixel(27.0, top + 3.0, 10.0, 17.0 - top, HIPPO_OUTLINE);
        pixel(28.0, top + 4.0, 8.0, 15.0 - top, MOUTH_INTERIOR);
        pixel(30.0, 16.0, 5.0, 2.0, tongue);
        pixel(29.0, 18.0, 8.0, 3.0, HIPPO_OUTLINE);
        pixel(30.0, 19.0, 6.0, 1.0, muzzle);
        pixel(28.0, top, 8.0, 5.0, HIPPO_OUTLINE);
        pixel(29.0, top + 1.0, 6.0, 3.0, muzzle);
        pixel(33.0, top + 2.0, 1.0, 1.0, HIPPO_OUTLINE);
        pixel(29.0, top + 4.0, 2.0, 2.0, IVORY);
        pixel(33.0, top + 4.0, 2.0, 2.0, IVORY);
        pixel(30.0, 15.0, 2.0, 3.0, IVORY);
        pixel(34.0, 14.0, 2.0, 4.0, IVORY);
        pixel(25.0, 8.0, 2.0, 1.0, HIPPO_OUTLINE);
        return;
    }

    // Distinct blunt muzzle and cheek, extending beyond the forehead.
    pixel(29.0, 9.0, 8.0, 8.0, HIPPO_OUTLINE);
    pixel(27.0, 11.0, 9.0, 7.0, HIPPO_OUTLINE);
    pixel(36.0, 10.0, 2.0, 5.0, HIPPO_OUTLINE);
    pixel(30.0, 10.0, 6.0, 6.0, muzzle);
    pixel(28.0, 12.0, 7.0, 5.0, muzzle);
    pixel(36.0, 11.0, 1.0, 3.0, muzzle);
    pixel(33.0, 11.0, 1.0, 1.0, HIPPO_OUTLINE);
    pixel(35.0, 12.0, 1.0, 1.0, HIPPO_OUTLINE);
    pixel(29.0, 12.0, 1.0, 2.0, pink);
    match mood {
        Mood::Surprised => {
            pixel(26.0, 7.0, 3.0, 3.0, highlight);
            pixel(27.0, 8.0, 1.0, 2.0, HIPPO_OUTLINE);
            pixel(31.0, 14.0, 3.0, 2.0, HIPPO_OUTLINE);
            pixel(35.0, 1.0, 1.0, 4.0, palette.warning);
            pixel(35.0, 6.0, 1.0, 1.0, palette.warning);
        }
        Mood::Happy => {
            pixel(26.0, 7.0, 3.0, 1.0, HIPPO_OUTLINE);
            pixel(26.0, 8.0, 1.0, 1.0, HIPPO_OUTLINE);
            pixel(28.0, 8.0, 1.0, 1.0, HIPPO_OUTLINE);
            pixel(30.0, 14.0, 5.0, 1.0, HIPPO_OUTLINE);
            pixel(31.0, 15.0, 3.0, 1.0, pink);
        }
        Mood::Worried => {
            pixel(26.0, 6.0, 1.0, 1.0, HIPPO_OUTLINE);
            pixel(27.0, 7.0, 2.0, 1.0, HIPPO_OUTLINE);
            pixel(27.0, 9.0, 1.0, 1.0, HIPPO_OUTLINE);
            pixel(31.0, 14.0, 3.0, 1.0, HIPPO_OUTLINE);
            pixel(30.0, 15.0, 1.0, 1.0, HIPPO_OUTLINE);
        }
        Mood::Thinking => {
            pixel(26.0, 8.0, 3.0, 1.0, HIPPO_OUTLINE);
            pixel(32.0, 15.0, 3.0, 1.0, HIPPO_OUTLINE);
            for (x, y) in [(32.0, 5.0), (34.0, 3.0), (36.0, 1.0)] {
                pixel(x, y, 1.0, 1.0, palette.accent);
            }
        }
        Mood::Content | Mood::Curious => {
            pixel(27.0, 7.0, 1.0, 2.0, HIPPO_OUTLINE);
            if mood == Mood::Curious {
                pixel(26.0, 6.0, 2.0, 1.0, HIPPO_OUTLINE);
            } else {
                pixel(29.0, 14.0, 1.0, 1.0, HIPPO_OUTLINE);
            }
            pixel(30.0, 15.0, 6.0, 1.0, HIPPO_OUTLINE);
        }
    }
    if let Mouth::Chewing(opening) = mouth {
        let gap = f32::from(opening);
        pixel(29.0, 14.0, 9.0, gap + 3.0, HIPPO_OUTLINE);
        pixel(30.0, 15.0, 7.0, gap, MOUTH_INTERIOR);
        pixel(31.0, 15.0, 2.0, 1.0, IVORY);
        pixel(34.0, 15.0, 2.0, 1.0, IVORY);
        pixel(31.0, 15.0 + gap, 6.0, 1.0, muzzle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(runner: &mut Runner, time: f64, hidden: bool, surprised: bool) -> egui::FullOutput {
        let ctx = egui::Context::default();
        let mut input = egui::RawInput {
            time: Some(time),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(480.0, 80.0))),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .occluded = Some(hidden);
        ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                runner.show(
                    ui,
                    if surprised {
                        Mood::Surprised
                    } else {
                        Mood::Content
                    },
                    Default::default(),
                );
            });
        })
    }

    #[test]
    fn runner_moves_only_while_visible_and_freezes_for_the_sleep_countdown() {
        let mut runner = Runner::default();
        draw(&mut runner, 0.0, false, false).drop_without_applying_deltas();
        draw(&mut runner, 0.1, false, false).drop_without_applying_deltas();
        assert!(runner.phase > 0.0);
        let before = runner.phase;
        draw(&mut runner, 0.2, true, false).drop_without_applying_deltas();
        assert_eq!(runner.phase, before);
        draw(&mut runner, 0.3, false, true).drop_without_applying_deltas();
        assert_eq!(runner.phase, before);
        runner.pause_for_display_sleep();
        draw(&mut runner, 1.0, false, false).drop_without_applying_deltas();
        draw(&mut runner, 2.0, false, false).drop_without_applying_deltas();
        assert_eq!(runner.phase, before);
        assert!(runner.sleeping);
    }

    #[test]
    fn animation_wakes_are_bounded_and_stop_until_real_input_after_sleep() {
        fn pass(
            runner: &mut Runner,
            ctx: &egui::Context,
            time: f64,
            hidden: bool,
            surprised: bool,
            events: Vec<egui::Event>,
        ) -> Duration {
            let mut input = egui::RawInput {
                time: Some(time),
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(480.0, 80.0))),
                events,
                ..Default::default()
            };
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .occluded = Some(hidden);
            let output = ctx.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    runner.show(
                        ui,
                        if surprised {
                            Mood::Surprised
                        } else {
                            Mood::Content
                        },
                        Default::default(),
                    );
                });
            });
            let delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
            output.drop_without_applying_deltas();
            delay
        }
        let mut runner = Runner::default();
        let ctx = egui::Context::default();
        for index in 0..6 {
            let delay = pass(&mut runner, &ctx, index as f64 * 0.1, false, false, vec![]);
            if index >= 3 {
                assert!(delay >= Duration::from_millis(99) && delay <= Duration::from_millis(101));
            }
        }
        for (hidden, surprised) in [(true, false), (false, true)] {
            for index in 0..4 {
                let delay = pass(
                    &mut runner,
                    &ctx,
                    1.0 + index as f64 * 0.1,
                    hidden,
                    surprised,
                    vec![],
                );
                if index >= 2 {
                    assert_eq!(delay, Duration::MAX);
                }
            }
        }
        runner.pause_for_display_sleep();
        for index in 0..4 {
            let delay = pass(
                &mut runner,
                &ctx,
                2.0 + index as f64 * 0.1,
                false,
                false,
                vec![],
            );
            if index >= 2 {
                assert_eq!(delay, Duration::MAX);
            }
        }
        assert!(runner.sleeping);
        pass(
            &mut runner,
            &ctx,
            3.0,
            false,
            false,
            vec![egui::Event::PointerMoved(Pos2::new(100.0, 50.0))],
        );
        assert!(!runner.sleeping);
    }

    #[test]
    fn grazing_repeats_a_toothy_open_and_closed_bite_in_both_directions() {
        assert_eq!(
            [0.05, 0.15, 0.25, 0.35, 0.45, 0.55, 0.65, 0.75].map(grazing_opening),
            [None, Some(2), Some(3), Some(2), None, None, None, Some(2)]
        );
        for facing_right in [false, true] {
            for (elapsed, opening) in [(0.05, 0.0), (0.25, 3.0), (0.45, 0.0), (0.75, 2.0)] {
                let ctx = egui::Context::default();
                let output = ctx.run_ui(Default::default(), |ui| {
                    draw_scene(
                        ui.painter(),
                        Pos2::ZERO,
                        facing_right,
                        true,
                        Mood::Content,
                        Some(Playing {
                            kind: Antic::Graze,
                            elapsed,
                        }),
                        crate::theme::Palette::new(true),
                    );
                });
                let rects = |colour| {
                    output
                        .shapes
                        .iter()
                        .filter_map(move |shape| match &shape.shape {
                            egui::epaint::Shape::Rect(rect) if rect.fill == colour => {
                                Some(rect.rect)
                            }
                            _ => None,
                        })
                };
                assert_eq!(rects(IVORY).count(), if opening == 0.0 { 0 } else { 2 });
                let mouth = rects(MOUTH_INTERIOR).next();
                if opening == 0.0 {
                    assert!(mouth.is_none());
                } else {
                    let mouth = mouth.unwrap();
                    assert_eq!(mouth.height(), opening * SCALE);
                    assert!(rects(IVORY).all(|tooth| mouth.contains_rect(tooth)));
                }
                assert!(rects(GRASS).any(|grass| grass.top() == 21.0 * SCALE));
                output.drop_without_applying_deltas();
            }
        }
    }

    #[test]
    fn yawn_opens_holds_and_closes_a_toothy_mouth_in_both_directions() {
        assert_eq!(
            [0.0, 0.16, 0.40, 0.60, 0.85, 1.0].map(yawn_opening),
            [0, 5, 9, 9, 4, 0]
        );
        for facing in [false, true] {
            for progress in [0.0, 0.5, 1.0] {
                let ctx = egui::Context::default();
                let output = ctx.run_ui(Default::default(), |ui| {
                    draw_scene(
                        ui.painter(),
                        Pos2::ZERO,
                        facing,
                        true,
                        Mood::Content,
                        Some(Playing {
                            kind: Antic::Yawn,
                            elapsed: progress * Antic::Yawn.duration(),
                        }),
                        crate::theme::Palette::new(true),
                    );
                });
                let rectangles = output
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        egui::epaint::Shape::Rect(rectangle) => Some(rectangle),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                let teeth = rectangles
                    .iter()
                    .filter(|rect| rect.fill == Color32::from_rgb(255, 237, 182))
                    .count();
                assert_eq!(teeth, if progress == 0.5 { 4 } else { 0 });
                if progress == 0.5 {
                    assert!(
                        rectangles
                            .iter()
                            .any(|rect| rect.fill == Color32::from_rgb(93, 44, 61)
                                && rect.rect.height() >= 9.0)
                    );
                }
                output.drop_without_applying_deltas();
            }
        }
    }

    #[test]
    fn top_hat_and_monocle_tip_and_mirror_without_leaving_the_lane() {
        for dark in [false, true] {
            let mut faces = Vec::new();
            for facing_right in [true, false] {
                let mut poses = Vec::new();
                for elapsed in [0.5, 1.5, 2.5, 4.3, 5.5] {
                    let ctx = egui::Context::default();
                    let origin = Pos2::new(40.0, 20.0);
                    let output = ctx.run_ui(Default::default(), |ui| {
                        draw_props(
                            ui.painter(),
                            origin,
                            facing_right,
                            Playing {
                                kind: Antic::Dapper,
                                elapsed,
                            },
                            crate::theme::Palette::new(dark),
                        );
                    });
                    let props: Vec<_> = output
                        .shapes
                        .iter()
                        .filter_map(|shape| {
                            if let egui::epaint::Shape::Rect(rect) = &shape.shape {
                                Some((rect.rect, rect.fill))
                            } else {
                                None
                            }
                        })
                        .collect();
                    assert_eq!(props.len(), 13);
                    for (rect, _) in &props {
                        assert!(rect.top() >= 0.0 && rect.bottom() <= FOOTER_LANE_HEIGHT as f32);
                        assert!(
                            rect.left() >= origin.x && rect.right() <= origin.x + SPRITE_SIZE.x
                        );
                    }
                    let hat = props
                        .iter()
                        .find(|(_, colour)| *colour == HAT_OUTLINE)
                        .unwrap()
                        .0;
                    let ring = props
                        .iter()
                        .find(|(_, colour)| *colour == MONOCLE_GOLD)
                        .unwrap()
                        .0;
                    assert!(hat.top() < origin.y);
                    assert!(ring.top() >= origin.y && ring.bottom() < origin.y + SPRITE_SIZE.y);
                    poses.push((hat, ring));
                    output.drop_without_applying_deltas();
                }
                assert_eq!(poses[0], poses[2]);
                assert_eq!(poses[0], poses[4]);
                assert_eq!(poses[1], poses[3]);
                assert_eq!(poses[1].0.top(), poses[0].0.top() - SCALE);
                assert_eq!(poses[1].1, poses[0].1);
                faces.push(poses);
            }
            for (right, left) in faces[0].iter().zip(&faces[1]) {
                for (a, b) in [(right.0, left.0), (right.1, left.1)] {
                    assert_eq!(a.left() + b.right(), 80.0 + SPRITE_SIZE.x);
                    assert_eq!(a.top(), b.top());
                }
            }
        }
    }

    #[test]
    #[ignore = "writes a local preview image for visual review"]
    fn render_hippo_preview() {
        let palette = crate::theme::Palette::new(true);
        let mut preview =
            image::RgbaImage::from_pixel(480, 72, image::Rgba(palette.background.to_array()));
        let ctx = egui::Context::default();
        let output = ctx.run_ui(Default::default(), |ui| {
            for (index, playing) in [
                None,
                Some(Playing {
                    kind: Antic::Yawn,
                    elapsed: 1.3,
                }),
                Some(Playing {
                    kind: Antic::Dapper,
                    elapsed: 0.6,
                }),
                Some(Playing {
                    kind: Antic::Dapper,
                    elapsed: 1.5,
                }),
                Some(Playing {
                    kind: Antic::Dapper,
                    elapsed: 2.0,
                }),
            ]
            .into_iter()
            .enumerate()
            {
                draw_scene(
                    ui.painter(),
                    Pos2::new(9.0 + 94.0 * index as f32, 14.0),
                    index != 4,
                    true,
                    Mood::Content,
                    playing,
                    palette,
                );
            }
        });
        for shape in &output.shapes {
            if let egui::epaint::Shape::Rect(pixel) = &shape.shape {
                for y in pixel.rect.top() as u32..pixel.rect.bottom() as u32 {
                    for x in pixel.rect.left() as u32..pixel.rect.right() as u32 {
                        preview.put_pixel(x, y, image::Rgba(pixel.fill.to_array()));
                    }
                }
            }
        }
        output.drop_without_applying_deltas();
        preview.save(".build/dapper-hippo-preview.png").unwrap();
        image::imageops::resize(&preview, 1920, 288, image::imageops::FilterType::Nearest)
            .save(".build/dapper-hippo-preview-4x.png")
            .unwrap();
    }

    #[test]
    fn four_separate_feet_remain_visible_in_both_directions_and_strides() {
        for facing in [false, true] {
            for stride in [false, true] {
                for mood in [Mood::Content, Mood::Surprised] {
                    let ctx = egui::Context::default();
                    let output = ctx.run_ui(Default::default(), |ui| {
                        draw_hippo(
                            ui.painter(),
                            Pos2::ZERO,
                            facing,
                            stride,
                            mood,
                            crate::theme::Palette::new(true),
                        );
                    });
                    let mut feet: Vec<_> = output
                        .shapes
                        .iter()
                        .filter_map(|shape| match &shape.shape {
                            egui::epaint::Shape::Rect(pixel)
                                if pixel.fill == HIPPO_OUTLINE
                                    && pixel.rect.top() < 23.5 * SCALE
                                    && pixel.rect.bottom() > 23.5 * SCALE =>
                            {
                                Some(pixel.rect)
                            }
                            _ => None,
                        })
                        .collect();
                    feet.sort_by(|a, b| a.left().total_cmp(&b.left()));
                    assert_eq!(feet.len(), 4);
                    assert!(feet.windows(2).all(|pair| pair[0].right() < pair[1].left()));
                    let pair_gap = feet[2].left() - feet[1].right();
                    assert!(pair_gap >= 6.0 * SCALE);
                    assert!(feet[1].right() < SPRITE_SIZE.x / 2.0);
                    assert!(feet[2].left() > SPRITE_SIZE.x / 2.0);
                    for foot in feet {
                        assert!(output.shapes.iter().any(|shape| {
                            matches!(&shape.shape, egui::epaint::Shape::Rect(pixel)
                                if pixel.fill == HIPPO_BODY
                                    && pixel.rect.bottom() == foot.bottom() - SCALE
                                    && pixel.rect.left() > foot.left()
                                    && pixel.rect.right() < foot.right())
                        }));
                        if foot.bottom() == 25.0 * SCALE {
                            let points = [19.5, 20.5, 21.5, 22.5];
                            for y in points {
                                let point = Pos2::new(foot.center().x, y * SCALE);
                                let colour = output.shapes.iter().rev().find_map(|shape| {
                                    match &shape.shape {
                                        egui::epaint::Shape::Rect(pixel)
                                            if pixel.rect.contains(point) =>
                                        {
                                            Some(pixel.fill)
                                        }
                                        _ => None,
                                    }
                                });
                                assert_eq!(
                                    colour,
                                    Some(HIPPO_BODY),
                                    "Seam at the near-leg joint: {point:?}"
                                );
                            }
                        }
                    }
                    output.drop_without_applying_deltas();
                }
            }
        }
    }

    #[test]
    fn hippo_pixels_fit_the_footer_in_each_mood_direction_and_theme() {
        for dark in [true, false] {
            for mood in [
                Mood::Content,
                Mood::Curious,
                Mood::Thinking,
                Mood::Happy,
                Mood::Worried,
                Mood::Surprised,
            ] {
                for facing_right in [true, false] {
                    for stride in [true, false] {
                        let ctx = egui::Context::default();
                        let origin = Pos2::new(20.0, 20.0);
                        let bounds = Rect::from_min_size(origin, SPRITE_SIZE);
                        let output = ctx.run_ui(Default::default(), |ui| {
                            draw_hippo(
                                ui.painter(),
                                origin,
                                facing_right,
                                stride,
                                mood,
                                crate::theme::Palette::new(dark),
                            );
                        });
                        let mut rectangles = 0;
                        for shape in &output.shapes {
                            if let egui::epaint::Shape::Rect(shape) = &shape.shape {
                                rectangles += 1;
                                assert!(bounds.contains_rect(shape.rect));
                            }
                        }
                        assert!(rectangles >= 10);
                        output.drop_without_applying_deltas();
                    }
                }
            }
        }
    }

    #[test]
    fn reactions_expire_and_never_override_sleep_errors_or_ongoing_operations() {
        let mut runner = Runner::default();
        runner.react(Mood::Happy);
        let deadline = runner.reaction.unwrap().1;
        let before = deadline - Duration::from_millis(1);
        assert_eq!(runner.mood_at(Mood::Content, before), Mood::Happy);
        assert_eq!(runner.mood_at(Mood::Worried, before), Mood::Worried);
        assert_eq!(runner.mood_at(Mood::Thinking, before), Mood::Thinking);
        assert_eq!(runner.mood_at(Mood::Surprised, before), Mood::Surprised);
        assert_eq!(runner.mood_at(Mood::Content, deadline), Mood::Content);
        assert!(runner.reaction.is_none());
        runner.pause_for_display_sleep();
        runner.react(Mood::Curious);
        assert_eq!(runner.mood_at(Mood::Worried, before), Mood::Surprised);
    }

    #[test]
    fn every_antic_is_clipped_to_the_footer_at_both_edges_in_both_themes() {
        for dark in [true, false] {
            for facing_right in [true, false] {
                for kind in [
                    Antic::Jump,
                    Antic::Graze,
                    Antic::Yawn,
                    Antic::Bump,
                    Antic::Smoke,
                    Antic::Dapper,
                    Antic::Fire,
                    Antic::SmokeFire,
                    Antic::Poop,
                ] {
                    for progress in [0.0, 0.25, 0.5, 0.75, 0.99] {
                        for x in [0.0, 200.0 - SPRITE_SIZE.x] {
                            let ctx = egui::Context::default();
                            let lane = Rect::from_min_size(
                                Pos2::ZERO,
                                Vec2::new(200.0, FOOTER_LANE_HEIGHT as f32),
                            );
                            let output = ctx.run_ui(
                                egui::RawInput {
                                    screen_rect: Some(lane),
                                    ..Default::default()
                                },
                                |ui| {
                                    let painter = ui.painter().with_clip_rect(lane);
                                    draw_scene(
                                        &painter,
                                        Pos2::new(x, FOOTER_LANE_HEIGHT as f32 - SPRITE_SIZE.y),
                                        facing_right,
                                        true,
                                        Mood::Content,
                                        Some(Playing {
                                            kind,
                                            elapsed: progress * kind.duration(),
                                        }),
                                        crate::theme::Palette::new(dark),
                                    );
                                },
                            );
                            let mut rectangles = 0;
                            for shape in &output.shapes {
                                if let egui::epaint::Shape::Rect(rectangle) = &shape.shape {
                                    rectangles += 1;
                                    assert!(rectangle.rect.is_finite());
                                    assert!(lane.contains_rect(shape.clip_rect));
                                }
                            }
                            assert!(rectangles >= 10, "Missing hippo: {kind:?}");
                            output.drop_without_applying_deltas();
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn hiding_or_sleeping_does_not_advance_idle_antics_and_reactions_cancel_them() {
        let mut runner = Runner::default();
        runner.antics.playing = Some(Playing {
            kind: Antic::Jump,
            elapsed: 0.25,
        });
        draw(&mut runner, 1.0, true, false).drop_without_applying_deltas();
        draw(&mut runner, 1000.0, true, false).drop_without_applying_deltas();
        assert_eq!(runner.antics.playing.unwrap().elapsed, 0.25);
        draw(&mut runner, 1001.0, false, true).drop_without_applying_deltas();
        assert!(runner.antics.playing.is_none());
        runner.antics.playing = Some(Playing {
            kind: Antic::Fire,
            elapsed: 0.0,
        });
        runner.pause_for_display_sleep();
        assert!(runner.antics.playing.is_none());
    }

    #[test]
    fn each_hippo_emotion_has_a_distinct_expression() {
        let mut poses = Vec::new();
        for mood in [
            Mood::Content,
            Mood::Curious,
            Mood::Thinking,
            Mood::Happy,
            Mood::Worried,
            Mood::Surprised,
        ] {
            let ctx = egui::Context::default();
            let output = ctx.run_ui(Default::default(), |ui| {
                draw_hippo(
                    ui.painter(),
                    Pos2::ZERO,
                    true,
                    true,
                    mood,
                    crate::theme::Palette::new(true),
                );
            });
            let rectangles: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|shape| {
                    if let egui::epaint::Shape::Rect(shape) = &shape.shape {
                        Some((shape.rect, shape.fill))
                    } else {
                        None
                    }
                })
                .collect();
            assert!(!rectangles.is_empty());
            assert!(
                !poses.contains(&rectangles),
                "Duplicate hippo expression: {mood:?}"
            );
            poses.push(rectangles);
            output.drop_without_applying_deltas();
        }
    }
}
