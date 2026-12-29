//! hask's face: haskone's mark, the swept tile with its h
//! (`scripts/lib/mark.mjs`), come alive. Two eyes look toward the pointer,
//! blink and change mood now and then; while an answer is written, three
//! dots type where the mouth was.
//!
//! It plays three roles. On the hask tab it is the face. On the About page
//! and the welcome screen it first tells what haskone is: three bars rise
//! like live readings, the middle one falls while the arch joins the other
//! two into the h, and the h turns into the face. In the title bar it is
//! the still mark, and turns into the face and blinks while pointed at.
//!
//! It is a view of its own, drawn some thirty times a second only while it
//! moves and shows in the active window; with reduced motion, and in tests,
//! it is still. Its colours are the brand's gradient
//! (`haskone_brand::LOGO_TILE_TOP` and `LOGO_TILE_FOOT`) by day, warmer at
//! dawn and dusk and deeper at night, a little lighter in dark mode.

use std::f32::consts::{PI, TAU};

use gpui::{LineCap, LineJoin, PathStyle, StrokeOptions, linear_color_stop, linear_gradient};

use super::*;

/// Between two pictures.
const STEP: Duration = Duration::from_millis(33);

/// Set by the test control `faceLive`: faces made still for tests move,
/// so step files can capture the intro part of the way through.
pub(in crate::frontend) static LIVE_IN_TESTS: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// How the face looks; every part eases to the next mood's. Lengths are on
/// the mark's 100 × 100 grid.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    /// Where the eyes look, from the middle.
    x: f32,
    y: f32,
    /// The eyes' radii, left and right.
    left: f32,
    right: f32,
    /// 0: round eyes; 1: the arcs of a smile.
    glad: f32,
    /// How far the mouth curves down at its middle; below zero, a pout.
    smile: f32,
    /// How wide the mouth is, from its middle.
    mouth: f32,
    /// 0: a mouth; 1: three dots typing in its place.
    typing: f32,
}

const CALM: Look = Look {
    x: 0.,
    y: 0.,
    left: 7.,
    right: 7.,
    glad: 0.,
    smile: 4.,
    mouth: 7.,
    typing: 0.,
};
const HAPPY: Look = Look {
    glad: 1.,
    smile: 10.,
    mouth: 10.,
    ..CALM
};
const CURIOUS: Look = Look {
    x: 3.,
    y: -2.,
    left: 8.,
    right: 5.5,
    smile: -1.,
    mouth: 3.,
    ..CALM
};
const WRITING: Look = Look {
    x: 4.,
    y: -4.,
    left: 6.,
    right: 6.,
    typing: 1.,
    ..CALM
};
/// The moods in turn, with their seconds.
const MOODS: [(Look, f32); 4] = [(CALM, 6.8), (HAPPY, 3.2), (CALM, 7.4), (CURIOUS, 3.6)];

/// What the face is for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Role {
    /// The hask tab: the face from the start.
    Chat,
    /// About and the welcome screen: bars, then the h, then the face.
    Intro,
    /// The title bar: the mark, the face while pointed at.
    Glance,
}

/// How much of each part of the mark shows, each from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Parts {
    /// The tile, growing in.
    tile: f32,
    /// The three bars, risen.
    bars: f32,
    /// The middle bar fallen and the arch drawn: the h.
    bend: f32,
    /// The h given way to the face.
    face: f32,
}

const MARK: Parts = Parts {
    tile: 1.,
    bars: 1.,
    bend: 1.,
    face: 0.,
};
const WHOLE_FACE: Parts = Parts { face: 1., ..MARK };

/// When the intro's parts start and end, in seconds; the face lives after.
const TILE_IN: (f32, f32) = (0., 0.35);
const BARS_UP: (f32, f32) = (0.2, 1.);
const BEND: (f32, f32) = (1.05, 1.7);
const FACE_IN: (f32, f32) = (2.2, 2.7);

/// The intro's parts at `time` seconds.
fn intro(time: f32) -> Parts {
    let part = |(from, to): (f32, f32)| ease(((time - from) / (to - from)).clamp(0., 1.));
    Parts {
        tile: part(TILE_IN),
        bars: part(BARS_UP),
        bend: part(BEND),
        face: part(FACE_IN),
    }
}

/// Fast at first, slowing to rest.
fn ease(t: f32) -> f32 {
    1. - (1. - t).powi(3)
}

pub(in crate::frontend) struct Face {
    role: Role,
    size: f32,
    /// An answer is being written.
    busy: bool,
    still: bool,
    look: Look,
    born: Instant,
    drawn: Instant,
    ticking: bool,
    /// In the title bar: pointed at, since when, and how far the mark has
    /// turned into the face.
    pointed: Option<Instant>,
    turned: f32,
    /// The hour of the day as last read, and when.
    hour: (f32, Instant),
    /// The opening of the page it was last shown on.
    epoch: Option<u64>,
}

impl Face {
    fn with(role: Role, still: bool) -> Self {
        Self {
            role,
            size: 0.,
            busy: false,
            still,
            look: CALM,
            born: Instant::now(),
            drawn: Instant::now(),
            ticking: false,
            pointed: None,
            turned: 0.,
            hour: (local_hour(), Instant::now()),
            epoch: None,
        }
    }

    /// The face of the hask tab.
    pub(in crate::frontend) fn new(still: bool) -> Self {
        Self::with(Role::Chat, still)
    }

    /// The About page's and the welcome screen's: it tells what haskone is
    /// before it becomes the face.
    pub(in crate::frontend) fn intro(still: bool) -> Self {
        Self::with(Role::Intro, still)
    }

    /// The title bar's: the mark, the face while pointed at.
    pub(in crate::frontend) fn glance(still: bool) -> Self {
        Self::with(Role::Glance, still)
    }

    /// Its size, and whether an answer is being written, from the next
    /// picture on.
    pub(in crate::frontend) fn show(&mut self, size: f32, busy: bool) {
        (self.size, self.busy) = (size, busy);
    }

    /// The page that shows it opened again (`Desktop::page_epoch`): the
    /// intro plays from the start.
    pub(in crate::frontend) fn opened(&mut self, epoch: u64, cx: &mut Context<Self>) {
        if self.epoch != Some(epoch) {
            self.epoch = Some(epoch);
            self.replay(cx);
        }
    }

    /// Plays the intro again.
    pub(in crate::frontend) fn replay(&mut self, cx: &mut Context<Self>) {
        self.born = Instant::now();
        cx.notify();
    }

    /// Pointed at, or no longer.
    pub(in crate::frontend) fn point(&mut self, on: bool, cx: &mut Context<Self>) {
        if on != self.pointed.is_some() {
            self.pointed = on.then(Instant::now);
            cx.notify();
        }
    }

    /// The next picture, as long as this one was drawn.
    fn tick(&mut self, cx: &mut Context<Self>) {
        if self.ticking {
            return;
        }
        self.ticking = true;
        cx.spawn(async move |face, cx| {
            cx.background_executor().timer(STEP).await;
            let _ = face.update(cx, |face, cx| {
                face.ticking = false;
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for Face {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let still = self.still && !LIVE_IN_TESTS.load(std::sync::atomic::Ordering::Relaxed);
        let live = !still && !cx.reduce_motion();
        // The hour, read again once a minute.
        if now - self.hour.1 > Duration::from_secs(60) {
            self.hour = (local_hour(), now);
        }
        let colors = tint(self.hour.0, Palette::current(cx).dark);
        // The time since the last picture, short after a pause.
        let step = (now - self.drawn).as_secs_f32().min(0.1);
        self.drawn = now;
        let mut time = (now - self.born).as_secs_f32();
        let mut lid = 1.;
        let mut breath = 0.;
        let mut moving = live;
        let parts = match self.role {
            Role::Chat => WHOLE_FACE,
            Role::Intro if live => {
                let parts = intro(time);
                // The face's own clock starts once it shows.
                time -= FACE_IN.1;
                parts
            }
            Role::Intro => WHOLE_FACE,
            Role::Glance => {
                let to = if self.pointed.is_some() { 1. } else { 0. };
                if live {
                    self.turned += (to - self.turned) * (1. - (-step * 14.).exp());
                    if (to - self.turned).abs() < 0.01 {
                        self.turned = to;
                    }
                } else {
                    self.turned = to;
                }
                // Still once settled on the mark; while pointed at it
                // blinks once, then rests.
                let since = self.pointed.map(|at| (now - at).as_secs_f32());
                moving = live && (self.turned != to || since.is_some_and(|since| since < 1.));
                if let Some(since) = since {
                    lid = shut((since - 0.35) / 0.16);
                }
                Parts {
                    face: self.turned,
                    ..MARK
                }
            }
        };
        if live && self.role != Role::Glance {
            let mut to = if self.busy {
                WRITING
            } else {
                mood(time.max(0.))
            };
            let wander = |period: f32, seed: f32| (time / period * TAU + seed).sin();
            to.x += wander(11.3, 0.4) * 1.5;
            to.y += wander(9.1, 1.3) * 1.;
            self.look = eased(self.look, to, 1. - (-step * 8.).exp());
            if parts.face > 0.5 {
                lid = blink(time.max(0.));
            }
            breath = wander(3.4, 0.) * parts.face;
        } else if self.role != Role::Glance {
            self.look = if self.busy { WRITING } else { CALM };
        } else {
            self.look = CALM;
        }
        // Pointed at, it turns even in a window in the background: the
        // pointer is on it, and the turn is short.
        if moving && (window.is_window_active() || self.pointed.is_some()) {
            self.tick(cx);
        }
        let look = self.look;
        let gaze = live && self.role != Role::Glance;
        let typing_time = if live { time } else { 0. };
        div().size(px(self.size)).flex_shrink_0().child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let look = if gaze {
                        toward(look, bounds, window)
                    } else {
                        look
                    };
                    let drawing = Drawing {
                        look,
                        parts,
                        lid,
                        breath,
                        time: typing_time,
                        colors,
                    };
                    paint(bounds, drawing, window);
                },
            )
            .size_full(),
        )
    }
}

/// One picture.
struct Drawing {
    look: Look,
    parts: Parts,
    lid: f32,
    breath: f32,
    time: f32,
    /// The gradient, top left to foot right.
    colors: (Hsla, Hsla),
}

/// A quadratic curve: start, control point and end.
type Bend = ((f32, f32), (f32, f32), (f32, f32));

/// The arch of the h, from the stem's middle over to the leg's top.
const ARCH: [Bend; 2] = [
    ((36., 52.), (36., 36.), (52., 36.)),
    ((52., 36.), (66., 36.), (66., 52.)),
];

/// `share` of the arch, as points along it.
fn arch_points(share: f32) -> Vec<(f32, f32)> {
    const EACH: usize = 10;
    let quad = |(a, c, b): ((f32, f32), (f32, f32), (f32, f32)), t: f32| {
        let u = 1. - t;
        (
            u * u * a.0 + 2. * u * t * c.0 + t * t * b.0,
            u * u * a.1 + 2. * u * t * c.1 + t * t * b.1,
        )
    };
    let steps = (share.clamp(0., 1.) * (EACH * 2) as f32).ceil() as usize;
    let mut points = vec![ARCH[0].0];
    for step in 1..=steps {
        let along = (step as f32 / (EACH * 2) as f32).min(share);
        let (half, t) = if along <= 0.5 {
            (ARCH[0], along * 2.)
        } else {
            (ARCH[1], along * 2. - 1.)
        };
        points.push(quad(half, t));
    }
    points
}

fn paint(bounds: Bounds<Pixels>, drawing: Drawing, window: &mut Window) {
    let Drawing {
        look,
        parts,
        lid,
        breath,
        time,
        colors: (top, foot),
    } = drawing;
    let unit = f32::from(bounds.size.width) / 100.;
    // The tile grows in from its middle and breathes from its foot.
    let grow = 0.7 + 0.3 * parts.tile;
    let tall = 1. + breath * 0.012;
    let at = |x: f32, y: f32| {
        let y = 94. - (94. - y) * tall;
        let (x, y) = (50. + (x - 50.) * grow, 50. + (y - 50.) * grow);
        point(
            bounds.origin.x + px(x * unit),
            bounds.origin.y + px(y * unit),
        )
    };
    let white = gpui::white();

    let body = tile_path(&at);
    if parts.tile > 0.001
        && let Ok(path) = body.build()
    {
        let fill = linear_gradient(
            135.,
            linear_color_stop(top.opacity(parts.tile), 0.),
            linear_color_stop(foot.opacity(parts.tile), 1.),
        );
        window.paint_path(path, fill);
    }

    let stroke = |width: f32| {
        PathBuilder::fill().with_style(PathStyle::Stroke(StrokeOptions {
            line_width: width * unit * grow,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..StrokeOptions::default()
        }))
    };

    // The bars and the h, until the face takes their place.
    let mark = 1. - parts.face;
    if mark > 0.01 && parts.bars > 0.001 {
        let ink = white.opacity(mark);
        // Stem and leg: the outer bars, rising one after the other.
        let rise = |delay: f32| ((parts.bars - delay) / (1. - delay)).clamp(0., 1.);
        let middle = 44. + (74. - 44.) * (1. - rise(0.15)) + (74. - 44.) * parts.bend;
        for (x, top_y, share) in [
            (36., 24., rise(0.)),
            (51., middle.min(74.), 1.),
            (66., 52., rise(0.3)),
        ] {
            let y = 74. - (74. - top_y) * share;
            if 74. - y > 0.5 {
                let mut bar = stroke(10.);
                bar.move_to(at(x, 74.));
                bar.line_to(at(x, y));
                if let Ok(path) = bar.build() {
                    window.paint_path(path, ink);
                }
            }
        }
        if parts.bend > 0.01 {
            let mut arch = stroke(10.);
            let points = arch_points(parts.bend);
            arch.move_to(at(points[0].0, points[0].1));
            for (x, y) in &points[1..] {
                arch.line_to(at(*x, *y));
            }
            if let Ok(path) = arch.build() {
                window.paint_path(path, ink);
            }
        }
    }
    if parts.face < 0.01 {
        return;
    }

    let shown = parts.face;
    let (ex, ey) = (look.x, look.y);
    // The eyes: round, squashed into a dash by a blink, or the arcs of a
    // smile.
    for (cx, r) in [(37. + ex, look.left), (63. + ex, look.right)] {
        let cy = 44. + ey;
        let round = 1. - look.glad;
        if round > 0.02 {
            let w = r * 2. * round.max(0.35);
            let h = (r * 2. * round * (0.08 + 0.92 * lid)).max(1.6);
            let corner = px(w.min(h) / 2. * unit * grow);
            let origin = at(cx - w / 2., cy - h / 2.);
            let size = size(px(w * unit * grow), px(h * unit * tall * grow));
            window.paint_quad(
                fill(Bounds { origin, size }, white.opacity(shown)).corner_radii(corner),
            );
        }
        if look.glad > 0.02 {
            let mut arc = stroke(4.5 * look.glad.max(0.4));
            let lift = 6. * look.glad;
            arc.move_to(at(cx - 7., cy + 2.));
            arc.curve_to(at(cx + 7., cy + 2.), at(cx, cy + 2. - lift * 1.6));
            if let Ok(path) = arc.build() {
                window.paint_path(path, white.opacity(look.glad.min(1.) * shown));
            }
        }
    }
    // The mouth, or three dots typing in its place.
    let my = 60. + ey * 0.5;
    if look.typing < 0.98 {
        let mut mouth = stroke(4.);
        let (from, to) = (50. + ex * 0.5 - look.mouth, 50. + ex * 0.5 + look.mouth);
        mouth.move_to(at(from, my));
        mouth.curve_to(at(to, my), at(50. + ex * 0.5, my + look.smile));
        if let Ok(path) = mouth.build() {
            window.paint_path(path, white.opacity((1. - look.typing) * shown));
        }
    }
    if look.typing > 0.02 {
        for dot in 0..3 {
            let phase = (time * 1.6 - dot as f32 * 0.18).rem_euclid(1.);
            let hop = if phase < 0.35 {
                (phase / 0.35 * PI).sin()
            } else {
                0.
            };
            let (x, y, r) = (38. + dot as f32 * 12., my + 1. - hop * 3.5, 3.6);
            let origin = at(x - r, y - r);
            let side = px(r * 2. * unit * grow);
            let shade = look.typing * (0.55 + 0.45 * hop) * shown;
            window.paint_quad(
                fill(
                    Bounds {
                        origin,
                        size: size(side, side),
                    },
                    white.opacity(shade),
                )
                .corner_radii(px(r * unit * grow)),
            );
        }
    }
}

/// The swept tile (`mark.mjs` TILE): one big round corner at the top
/// right, small ones elsewhere, through `at` from the 100 × 100 grid.
fn tile_path(at: &dyn Fn(f32, f32) -> Point<Pixels>) -> PathBuilder {
    // A quarter circle is a cubic with its handles at this share of the
    // radius.
    const K: f32 = 0.5523;
    let (small, big) = (11., 35.);
    let mut body = PathBuilder::fill();
    body.move_to(at(6. + small, 6.));
    body.line_to(at(94. - big, 6.));
    body.cubic_bezier_to(
        at(94., 6. + big),
        at(94. - big + big * K, 6.),
        at(94., 6. + big - big * K),
    );
    body.line_to(at(94., 94. - small));
    body.cubic_bezier_to(
        at(94. - small, 94.),
        at(94., 94. - small + small * K),
        at(94. - small + small * K, 94.),
    );
    body.line_to(at(6. + small, 94.));
    body.cubic_bezier_to(
        at(6., 94. - small),
        at(6. + small - small * K, 94.),
        at(6., 94. - small + small * K),
    );
    body.line_to(at(6., 6. + small));
    body.cubic_bezier_to(
        at(6. + small, 6.),
        at(6., 6. + small - small * K),
        at(6. + small - small * K, 6.),
    );
    body.close();
    body
}

/// The tile alone, in the gradient of the time of day, for other marks on
/// it (`studio_mark`).
pub(in crate::frontend) fn paint_tile(
    at: &dyn Fn(f32, f32) -> Point<Pixels>,
    dark: bool,
    window: &mut Window,
) {
    let (top, foot) = colors_now(dark);
    if let Ok(path) = tile_path(at).build() {
        let fill = linear_gradient(
            135.,
            linear_color_stop(Hsla::from(gpui::rgb(top)), 0.),
            linear_color_stop(Hsla::from(gpui::rgb(foot)), 1.),
        );
        window.paint_path(path, fill);
    }
}

/// The hour of the day here, with its minutes as a fraction.
fn local_hour() -> f32 {
    let now = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    now.hour() as f32 + now.minute() as f32 / 60.
}

/// The mark's gradient now, as 0xRRGGBB, for the still marks drawn from the
/// brand's SVG (`widgets::logo`), so they match the moving one. The hour is
/// read at most once a minute and rounded down to the quarter, so those
/// rasters are made again at most every 15 minutes.
pub(in crate::frontend) fn colors_now(dark: bool) -> (u32, u32) {
    thread_local! {
        static HOUR: std::cell::Cell<Option<(f32, Instant)>> = const { std::cell::Cell::new(None) };
    }
    let hour = HOUR.with(|cell| match cell.get() {
        Some((hour, at)) if at.elapsed() < Duration::from_secs(60) => hour,
        _ => {
            let hour = (local_hour() * 4.).floor() / 4.;
            cell.set(Some((hour, Instant::now())));
            hour
        }
    });
    let (top, foot) = tint(hour, dark);
    let hex = |color: Hsla| u32::from(gpui::Rgba::from(color)) >> 8;
    (hex(top), hex(foot))
}

/// The gradient at `hour`: the brand's by day, and its dawn, dusk and night
/// gradients (`brand.json` "logoColors"), with an hour or two of blending between; a
/// little lighter in dark mode.
fn tint(hour: f32, dark: bool) -> (Hsla, Hsla) {
    use haskone_brand as brand;
    let day = (brand::LOGO_TILE_TOP, brand::LOGO_TILE_FOOT);
    const DAWN: (u32, u32) = (brand::LOGO_DAWN_TOP, brand::LOGO_DAWN_FOOT);
    const DUSK: (u32, u32) = (brand::LOGO_DUSK_TOP, brand::LOGO_DUSK_FOOT);
    const NIGHT: (u32, u32) = (brand::LOGO_NIGHT_TOP, brand::LOGO_NIGHT_FOOT);
    // The hours each colour is reached at, around the clock.
    let keys = [
        (0., NIGHT),
        (5., NIGHT),
        (7., DAWN),
        (9., day),
        (17., day),
        (19., DUSK),
        (21., NIGHT),
        (24., NIGHT),
    ];
    let hour = hour.rem_euclid(24.);
    let (mut from, mut to, mut share) = (NIGHT, NIGHT, 0.);
    for pair in keys.windows(2) {
        let ((a, ca), (b, cb)) = (pair[0], pair[1]);
        if hour >= a && hour <= b {
            (from, to, share) = (ca, cb, (hour - a) / (b - a));
            break;
        }
    }
    let lift = if dark { 0.08 } else { 0. };
    let color = |a: u32, b: u32| {
        let channel = |shift: u32| {
            let (x, y) = (((a >> shift) & 0xff) as f32, ((b >> shift) & 0xff) as f32);
            let v = (x + (y - x) * share) / 255.;
            v + (1. - v) * lift
        };
        Hsla::from(gpui::Rgba {
            r: channel(16),
            g: channel(8),
            b: channel(0),
            a: 1.,
        })
    };
    (color(from.0, to.0), color(from.1, to.1))
}

/// The mood at `time` seconds.
fn mood(time: f32) -> Look {
    let mut left = time % MOODS.iter().map(|(_, seconds)| seconds).sum::<f32>();
    for (look, seconds) in MOODS {
        if left < seconds {
            return look;
        }
        left -= seconds;
    }
    CALM
}

fn eased(from: Look, to: Look, part: f32) -> Look {
    let mix = |a: f32, b: f32| a + (b - a) * part;
    Look {
        x: mix(from.x, to.x),
        y: mix(from.y, to.y),
        left: mix(from.left, to.left),
        right: mix(from.right, to.right),
        glad: mix(from.glad, to.glad),
        smile: mix(from.smile, to.smile),
        mouth: mix(from.mouth, to.mouth),
        typing: mix(from.typing, to.typing),
    }
}

/// Looking toward the pointer, while it is over the window.
fn toward(look: Look, bounds: Bounds<Pixels>, window: &Window) -> Look {
    let (view, mouse) = (window.viewport_size(), window.mouse_position());
    let within =
        mouse.x > px(0.) && mouse.y > px(0.) && mouse.x < view.width && mouse.y < view.height;
    if !within || look.typing > 0.5 {
        return look;
    }
    let part = |at: Pixels, middle: Pixels, whole: Pixels| {
        (f32::from(at - middle) / (f32::from(whole) / 2.).max(1.)).clamp(-1., 1.)
    };
    let center = bounds.center();
    Look {
        x: part(mouse.x, center.x, view.width) * 5.,
        y: part(mouse.y, center.y, view.height) * 4.,
        ..look
    }
}

/// How far the lids are open `part` of the way through a blink: shut fast,
/// open a little slower; open outside it.
fn shut(part: f32) -> f32 {
    if !(0. ..=1.).contains(&part) {
        1.
    } else if part < 0.45 {
        1. - part / 0.45
    } else {
        (part - 0.45) / 0.55
    }
}

/// How far the lids are open: a blink every few seconds, never evenly.
fn blink(time: f32) -> f32 {
    const EVERY: f32 = 3.4;
    const LASTS: f32 = 0.16;
    let turn = (time / EVERY).floor();
    let start = turn * EVERY + 1.2 + (turn * 12.9898).sin().abs() * 1.8;
    shut((time - start) / LASTS)
}

#[cfg(test)]
mod tests {
    use super::{
        BEND, CALM, CURIOUS, FACE_IN, HAPPY, Look, MARK, WHOLE_FACE, WRITING, arch_points, blink,
        eased, intro, mood, tint,
    };

    #[test]
    fn the_face_stays_inside_the_tile() {
        // The tile runs from 6 to 94 each way; its corners curve in, so the
        // face keeps well inside.
        for look in [CALM, HAPPY, CURIOUS, WRITING] {
            for (x, y) in [(-5., -4.), (5., 4.), (5., -4.)] {
                let look = Look { x, y, ..look };
                let left = 37. + look.x - look.left.max(7.);
                let right = 63. + look.x + look.right.max(7.);
                let mouth = 60. + look.y * 0.5 + look.smile.max(3.5);
                assert!(
                    left > 18. && right < 82. && 44. + look.y - 8. > 18.,
                    "{look:?}"
                );
                assert!(mouth < 78., "{look:?}");
            }
        }
    }

    #[test]
    fn it_blinks_eases_and_its_moods_come_round() {
        let shut = (0..3000)
            .filter(|at| blink(*at as f32 / 100.) < 0.3)
            .count();
        assert!((20..400).contains(&shut), "{shut}");
        assert_eq!(mood(0.), CALM);
        assert_eq!(mood(7.), HAPPY);
        assert_eq!(mood(21.5), mood(0.5));
        assert_eq!(eased(CALM, HAPPY, 1.), HAPPY);
        assert_eq!(eased(CALM, HAPPY, 0.), CALM);
    }

    #[test]
    fn the_intro_goes_from_bars_to_the_h_to_the_face() {
        let start = intro(0.);
        assert!(start.tile < 0.01 && start.bars < 0.01);
        // Between the bars and the bend: the readings, not yet the h.
        let bars = intro(BEND.0 - 0.01);
        assert!(bars.bars > 0.99 && bars.bend < 0.01 && bars.face < 0.01);
        assert_eq!(intro(FACE_IN.0 - 0.01), MARK);
        assert_eq!(intro(FACE_IN.1 + 1.), WHOLE_FACE);
    }

    #[test]
    fn the_arch_runs_from_the_stem_to_the_leg() {
        assert_eq!(arch_points(0.), vec![(36., 52.)]);
        let whole = arch_points(1.);
        let end = *whole.last().unwrap();
        assert!((end.0 - 66.).abs() < 0.01 && (end.1 - 52.).abs() < 0.01);
        assert!(arch_points(0.5).len() < whole.len());
    }

    #[test]
    fn the_colours_follow_the_day() {
        let at = |hour: f32| tint(hour, false);
        // By day the brand's own; dawn, dusk and night differ from it and
        // from each other, and midnight comes round the same.
        assert_eq!(at(12.), at(15.));
        assert_ne!(at(7.), at(12.));
        assert_ne!(at(19.), at(12.));
        assert_ne!(at(23.), at(12.));
        assert_ne!(at(7.), at(19.));
        assert_eq!(at(0.), at(24.));
        assert_ne!(tint(12., true), at(12.));
    }
}
