//! The two panels under the Overview's tiles on the Localhost page: today's
//! requests by the hour, and how the servers share the stack's memory. They
//! show while the window is tall enough for them and the table.

use super::stack_pool::Unit;
use super::*;
use crate::commands::DevStackView;
use argus_app::automation::format;

/// The window height the panels need, below the tiles and over the table.
const PANELS_LEAST: f32 = 860.;
/// The page width that fits them beside each other.
const BESIDE: f32 = 760.;
/// The servers listed by memory; the rest are small.
const MOST: usize = 5;

/// Today's 24 hours as bars: when, how many requests, how many failed. The
/// hours to come are empty, so the day keeps its width.
fn day(date: &str, hours: &[u64], failures: &[u64]) -> Vec<(String, u64, u64)> {
    (0..24)
        .map(|hour| {
            let at = |list: &[u64]| list.get(hour).copied().unwrap_or(0);
            (format!("{date}T{hour:02}:00"), at(hours), at(failures))
        })
        .collect()
}

/// The running servers from the one with the most memory, each with its
/// share of the largest.
fn shares(mut loads: Vec<(usize, u64)>) -> Vec<(usize, u64, f32)> {
    loads.sort_by_key(|&(_, memory)| std::cmp::Reverse(memory));
    loads.truncate(MOST);
    let most = loads.first().map_or(1, |l| l.1.max(1));
    loads
        .into_iter()
        .map(|(at, memory)| (at, memory, (memory as f32 / most as f32).max(0.01)))
        .collect()
}

impl Desktop {
    pub(super) fn stack_panels(
        &self,
        units: &[Unit],
        view: &DevStackView,
        window: &Window,
    ) -> Option<AnyElement> {
        if f32::from(window.viewport_size().height) < PANELS_LEAST
            || self.desk_width("stack", window) < BESIDE
        {
            return None;
        }
        let figures = view.figures.as_ref()?;
        let now = format::now_ms();
        let local = now / 1000 + i64::from(format::local_offset(now));
        let date = time::OffsetDateTime::from_unix_timestamp(local)
            .ok()?
            .date()
            .to_string();
        let bars = day(&date, &figures.hours, &figures.failures);
        let loads = units
            .iter()
            .enumerate()
            .filter_map(|(at, unit)| Some((at, self.stack_server_load(&unit.server)?.memory)))
            .collect();
        Some(
            div()
                .flex()
                .gap(px(10.))
                .child(self.bar_panel("stack-requests", label("stack.dash.requests"), &bars))
                .child(self.stack_memory_panel(units, shares(loads), view))
                .into_any_element(),
        )
    }

    fn stack_memory_panel(
        &self,
        units: &[Unit],
        shares: Vec<(usize, u64, f32)>,
        view: &DevStackView,
    ) -> AnyElement {
        let p = self.nav.palette;
        let empty = shares.is_empty();
        let rows = shares.into_iter().map(|(at, memory, share)| {
            let server = &units[at].server;
            let name = view
                .software_of(&server.name)
                .map_or_else(|| server.name.clone(), |(name, _)| name);
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .w(px(20.))
                        .flex_shrink_0()
                        .flex()
                        .justify_center()
                        .child(self.stack_server_icon(&server.name, view)),
                )
                .child(div().w(px(130.)).flex_shrink_0().truncate().child(name))
                .child(
                    div()
                        .flex_1()
                        .h(px(6.))
                        .rounded_full()
                        .bg(p.layer_strong)
                        .child(
                            div()
                                .h_full()
                                .w(relative(share))
                                .rounded_full()
                                .bg(p.memory),
                        ),
                )
                .child(
                    div()
                        .w(px(76.))
                        .flex_shrink_0()
                        .text_right()
                        .child(theme::bytes(memory as f64, false)),
                )
        });
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .px(px(14.))
            .py(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer)
            .child(
                div()
                    .text_size(theme::font(12.))
                    .text_color(p.muted)
                    .child(label("stack.dash.memoryByServer")),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .justify_around()
                    .children(rows)
                    .when(empty, |d| {
                        d.child(
                            div()
                                .text_color(p.muted)
                                .child(label("stack.state.stopped")),
                        )
                    }),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{day, shares};

    #[test]
    fn a_day_has_all_its_hours_and_older_figures_no_failures() {
        let bars = day("2026-12-30", &[1, 5], &[]);
        assert_eq!(bars.len(), 24);
        assert_eq!(bars[1], ("2026-12-30T01:00".to_owned(), 5, 0));
        assert_eq!(bars[23].1, 0);
    }

    #[test]
    fn the_largest_server_leads_and_fills_its_bar() {
        let rows = shares(vec![(0, 10), (1, 100), (2, 0)]);
        assert_eq!(rows[0], (1, 100, 1.));
        assert_eq!(rows[1].0, 0);
        assert!(rows[2].2 > 0.);
        assert!(shares(Vec::new()).is_empty());
    }
}
