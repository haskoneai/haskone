//! haskone Studio's mark, as the website draws it
//! (`website/src/components/landing/StudioMark.tsx`): hask's swept tile and
//! its time-of-day gradient (`face`), with code in place of the face. At
//! rest it is "</>". Pointed at, the slash gives way to three lines of code
//! typed between the brackets, which part a little, then the slash comes
//! back; this repeats while the pointer stays on it.
//!
//! The still mark is an element (`still`); the moving one a view of its own
//! (`StudioMark`), made only while pointed at, so the page around it is not
//! drawn again for each picture. With reduced motion, and in tests, it stays
//! still. Lengths are on the mark's 100 × 100 grid.

use gpui::{LineCap, LineJoin, PathStyle, StrokeOptions};

use super::*;

/// Between two pictures.
const STEP: Duration = Duration::from_millis(33);
/// One round, in seconds, as on the website.
const ROUND: f32 = 8.;
/// Where a round starts when pointed at: the slash already drawn, so the
/// lines of code begin to type within a second.
const LEAD: f32 = 0.3 * ROUND;

/// How much of each part of the code shows, each from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Code {
    /// The slash, drawn from its top, and how opaque it is.
    slash: f32,
    slash_shown: f32,
    /// Each line of code, typed from its left, and how opaque they are.
    lines: [f32; 3],
    lines_shown: f32,
    /// How far the brackets have parted.
    spread: f32,
}

/// "</>": the mark at rest.
const REST: Code = Code {
    slash: 1.,
    slash_shown: 1.,
    lines: [0.; 3],
    lines_shown: 1.,
    spread: 0.,
};

/// From 0 to 1 as `f` goes from `from` to `to`, eased in and out.
fn between(f: f32, from: f32, to: f32) -> f32 {
    let t = ((f - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// The code `time` seconds into the rounds: the website's keyframes
/// (`pages.css`, `studio-*`) as shares of a round.
fn code_at(time: f32) -> Code {
    let f = time.rem_euclid(ROUND) / ROUND;
    let typed = |from: f32, to: f32| ((f - from) / (to - from)).clamp(0., 1.);
    Code {
        slash: between(f, 0., 0.12),
        slash_shown: 1. - between(f, 0.38, 0.44),
        lines: [typed(0.46, 0.54), typed(0.54, 0.62), typed(0.62, 0.68)],
        lines_shown: 1. - between(f, 0.86, 0.92),
        spread: between(f, 0.4, 0.46) - between(f, 0.86, 0.92),
    }
}

/// The still mark, `size` px square.
pub(in crate::frontend) fn still(size: f32) -> impl IntoElement {
    div().size(px(size)).flex_shrink_0().child(
        canvas(
            |_, _, _| {},
            |bounds, _, window, cx| paint(bounds, REST, Palette::current(cx).dark, window),
        )
        .size_full(),
    )
}

/// The moving mark, made when pointed at.
pub(in crate::frontend) struct StudioMark {
    size: f32,
    still: bool,
    born: Instant,
    ticking: bool,
}

impl StudioMark {
    pub(in crate::frontend) fn new(size: f32, still: bool) -> Self {
        Self {
            size,
            still,
            born: Instant::now(),
            ticking: false,
        }
    }

    /// The next picture, as long as this one was drawn.
    fn tick(&mut self, cx: &mut Context<Self>) {
        if self.ticking {
            return;
        }
        self.ticking = true;
        cx.spawn(async move |mark, cx| {
            cx.background_executor().timer(STEP).await;
            let _ = mark.update(cx, |mark, cx| {
                mark.ticking = false;
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for StudioMark {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tests_move = super::face::LIVE_IN_TESTS.load(std::sync::atomic::Ordering::Relaxed);
        let live = (!self.still || tests_move) && !cx.reduce_motion();
        let code = if live {
            // Pointed at: it moves even in a window in the background.
            self.tick(cx);
            code_at(self.born.elapsed().as_secs_f32() + LEAD)
        } else {
            REST
        };
        div().size(px(self.size)).flex_shrink_0().child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, cx| {
                    paint(bounds, code, Palette::current(cx).dark, window);
                },
            )
            .size_full(),
        )
    }
}

fn paint(bounds: Bounds<Pixels>, code: Code, dark: bool, window: &mut Window) {
    let side = f32::from(bounds.size.width);
    let unit = side / 100.;
    let at = |x: f32, y: f32| {
        point(
            bounds.origin.x + px(x * unit),
            bounds.origin.y + px(y * unit),
        )
    };
    super::face::paint_tile(&at, dark, window);
    // Thicker when small, so the code still reads at menu size.
    let bold = (24. / side).clamp(1., 1.45);
    let stroke = |width: f32| {
        PathBuilder::fill().with_style(PathStyle::Stroke(StrokeOptions {
            line_width: width * bold * unit,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..StrokeOptions::default()
        }))
    };
    let white = gpui::white();
    let line = |window: &mut Window, width: f32, from: (f32, f32), to: (f32, f32), alpha: f32| {
        if alpha < 0.01 {
            return;
        }
        let mut path = stroke(width);
        path.move_to(at(from.0, from.1));
        path.line_to(at(to.0, to.1));
        if let Ok(path) = path.build() {
            window.paint_path(path, white.opacity(alpha));
        }
    };
    // The brackets, parting a little while the code is typed.
    let part = 4. * code.spread;
    for (tip, wing) in [(18. - part, 31. - part), (82. + part, 69. + part)] {
        let mut bracket = stroke(7.);
        bracket.move_to(at(wing, 37.));
        bracket.line_to(at(tip, 50.));
        bracket.line_to(at(wing, 63.));
        if let Ok(path) = bracket.build() {
            window.paint_path(path, white);
        }
    }
    if code.slash > 0.01 {
        let (top, foot) = ((56., 34.), (44., 66.));
        let end = (
            top.0 + (foot.0 - top.0) * code.slash,
            top.1 + (foot.1 - top.1) * code.slash,
        );
        line(window, 7., top, end, code.slash_shown);
    }
    for (typed, (from, to, y)) in
        code.lines
            .into_iter()
            .zip([(39., 58., 41.), (44., 61., 50.), (39., 52., 59.)])
    {
        if typed > 0.01 {
            let x = from + (to - from) * typed;
            line(window, 4.5, (from, y), (x, y), code.lines_shown);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LEAD, REST, ROUND, code_at};

    #[test]
    fn a_round_types_the_code_and_returns_to_rest() {
        // The round starts with the slash drawing in and ends at rest.
        assert!(code_at(0.).slash < 0.01);
        assert_eq!(code_at(ROUND * 0.2), REST);
        assert_eq!(code_at(ROUND * 0.95).lines_shown, 0.);
        assert_eq!(code_at(ROUND * 0.95).spread, 0.);
        // Typing: the slash gone, the lines one after the other.
        let typing = code_at(ROUND * 0.58);
        assert_eq!(typing.slash_shown, 0.);
        assert_eq!(typing.lines[0], 1.);
        assert!(typing.lines[1] > 0. && typing.lines[1] < 1.);
        assert_eq!(typing.lines[2], 0.);
        assert_eq!(code_at(ROUND * 0.7).spread, 1.);
        // Rounds repeat, and pointing at it starts with the slash shown.
        assert_eq!(code_at(1.5), code_at(ROUND + 1.5));
        assert_eq!(code_at(LEAD), REST);
    }
}
