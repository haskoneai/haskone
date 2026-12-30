//! The Intelligence page's Usage tab: what went through the AI router over
//! a span (`haskone_core::ai_usage::report`), as tiles, two bar charts and
//! a table by app, provider and model. Counts only: the router is not asked
//! for any prompt or answer.

use super::ai_activity::short_count;
use super::desk::{DeskCell, DeskColumn, DeskGroup, DeskRow};
use super::*;
use crate::dev_page::{UsageReport, UsageShare};
use crate::frontend::{logos, widgets};
use argus_app::automation::format;
use argus_view_logic::usage_bars::{self, Point};
use haskone_core::ai_usage::RANGES;
use haskone_core::model_names;

const CHART_HEIGHT: f32 = 92.;
/// Below this window height the charts are left out for the table.
const CHARTS_LEAST: f32 = 720.;

fn range_name(range: &str) -> &'static str {
    match range {
        "24h" => "stack.ai.usage.day",
        "7d" => "stack.ai.usage.week",
        "30d" => "stack.ai.usage.month",
        "90d" => "stack.ai.usage.quarter",
        _ => "stack.ai.usage.all",
    }
}

fn duration(ms: f64) -> String {
    if ms >= 1000. {
        format!("{} s", crate::regional::number!("{:.1}", ms / 1000.))
    } else {
        format!("{} ms", theme::count(ms.round()))
    }
}

fn rate(percent: f64) -> String {
    format!("{}%", crate::regional::number!("{:.1}", percent))
}

/// The apps the router names by their program, as people know them.
fn app_name(id: &str) -> Option<&'static str> {
    Some(match id {
        "claude-code" => "Claude Code",
        "codex" | "codex-cli" => "Codex CLI",
        "opencode" => "OpenCode",
        "aider" => "Aider",
        "cursor" => "Cursor",
        "cline" => "Cline",
        "continue" => "Continue",
        _ => return None,
    })
}

/// A bar's share of the chart's height; one with anything in it is seen.
fn height(value: u64, most: u64) -> f32 {
    if value == 0 || most == 0 {
        return 0.;
    }
    (value as f32 / most as f32).max(0.03)
}

impl Desktop {
    pub(super) fn ai_usage_table(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let range = self.nav.ai_router.range;
        let missing = self.ai_router_missing();
        let told = self.held.ai_router.get();
        let report = told
            .and_then(|r| r.usage.as_ref())
            .filter(|usage| usage.range == range);
        let choices = RANGES
            .into_iter()
            .map(|range| (range, label(range_name(range))))
            .collect();
        let mut above = vec![
            div()
                .flex()
                .child(self.desk_choice(
                    "ai-range",
                    choices,
                    &range,
                    |this, range, window, cx| {
                        this.nav.ai_router.range = range;
                        this.poll_ai_router(window, cx);
                    },
                    cx,
                ))
                .into_any_element(),
        ];
        above.extend(self.desk_tiles("ai", self.ai_usage_tiles(report), window));
        if let Some(report) = report
            && report.requests > 0
            && f32::from(window.viewport_size().height) >= CHARTS_LEAST
        {
            above.push(self.ai_usage_charts(report));
        }
        let empty = match report {
            Some(_) => label("stack.ai.tab.noUsage"),
            None if told.is_some_and(|r| r.look.is_some()) => label("stack.checking"),
            None => missing,
        };
        let shares =
            |pick: fn(&UsageReport) -> &Vec<UsageShare>| report.map_or(&[][..], |r| pick(r));
        let groups = vec![
            DeskGroup {
                title: label("stack.ai.usage.apps"),
                rows: self.ai_share_rows("app", shares(|r| &r.apps)),
                controls: Vec::new(),
                empty: empty.clone(),
            },
            DeskGroup {
                title: label("stack.ai.usage.providers"),
                rows: self.ai_share_rows("from", shares(|r| &r.providers)),
                controls: Vec::new(),
                empty: empty.clone(),
            },
            DeskGroup {
                title: label("stack.ai.usage.models"),
                rows: self.ai_share_rows("used", shares(|r| &r.models)),
                controls: Vec::new(),
                empty,
            },
        ];
        let figure = |name: &str, width, least| DeskColumn {
            name: label(name),
            width: Some(width),
            figures: true,
            least,
        };
        let columns = vec![
            figure("stack.ai.tab.requests", 110., 0.),
            figure("stack.ai.tab.tokensIn", 110., 640.),
            figure("stack.ai.tab.tokensOut", 110., 760.),
            figure("stack.ai.usage.success", 110., 520.),
            figure("stack.ai.usage.latency", 130., 880.),
        ];
        self.desk_table("ai", above, columns, groups, None, window, cx)
    }

    fn ai_usage_tiles(&self, report: Option<&UsageReport>) -> Vec<AnyElement> {
        let missing = label("format.missing");
        let used = report.filter(|r| r.requests > 0);
        let figure = |read: &dyn Fn(&UsageReport) -> Option<String>| {
            used.and_then(read).unwrap_or_else(|| missing.clone())
        };
        let slow = used.and_then(|r| r.slow_ms).map_or_else(String::new, |ms| {
            tr!("stack.ai.usage.slow", value = duration(ms))
        });
        let requests = report.map_or_else(|| missing.clone(), |r| short_count(r.requests));
        [
            ("stack.ai.tab.requests", requests, String::new()),
            (
                "stack.ai.usage.success",
                figure(&|r| Some(rate(r.success_rate))),
                String::new(),
            ),
            (
                "stack.ai.tab.tokensIn",
                figure(&|r| Some(short_count(r.input_tokens))),
                String::new(),
            ),
            (
                "stack.ai.tab.tokensOut",
                figure(&|r| Some(short_count(r.output_tokens))),
                String::new(),
            ),
            (
                "stack.ai.usage.latency",
                figure(&|r| Some(duration(r.latency_ms))),
                slow,
            ),
            (
                "stack.ai.usage.firstWord",
                figure(&|r| r.first_word_ms.map(duration)),
                String::new(),
            ),
            (
                "stack.ai.usage.saved",
                figure(&|r| Some(format!("${}", crate::regional::number!("{:.2}", r.saved)))),
                label("stack.ai.usage.savedNote"),
            ),
        ]
        .into_iter()
        .map(|(name, value, note)| {
            self.dash_tile(label(name), value, note, None)
                .into_any_element()
        })
        .collect()
    }

    fn ai_usage_charts(&self, report: &UsageReport) -> AnyElement {
        let points: Vec<Point> = report
            .timeline
            .iter()
            .map(|p| Point {
                at: p.at.clone(),
                requests: p.requests,
                failed: p.failed,
                tokens: p.tokens,
            })
            .collect();
        let now = format::now_ms();
        let local = now / 1000 + i64::from(format::local_offset(now));
        let bars = usage_bars::bars(&points, &report.range, local);
        let requests: Vec<(String, u64, u64)> = bars
            .iter()
            .map(|b| (b.at.clone(), b.requests, b.failed))
            .collect();
        let tokens: Vec<(String, u64, u64)> =
            bars.iter().map(|b| (b.at.clone(), b.tokens, 0)).collect();
        div()
            .flex()
            .gap(px(12.))
            .child(self.bar_panel("ai-requests", label("stack.ai.tab.requests"), &requests))
            .child(self.bar_panel("ai-tokens", label("stack.ai.tab.tokenColumn"), &tokens))
            .into_any_element()
    }

    /// A bar per hour or day; what failed is the part on top.
    pub(super) fn bar_panel(
        &self,
        id: &'static str,
        name: String,
        bars: &[(String, u64, u64)],
    ) -> AnyElement {
        let p = self.nav.palette;
        let most = bars.iter().map(|(_, value, _)| *value).max().unwrap_or(0);
        // `2026-12-25T14:00:00` by its hour, a day by its month and day.
        let short = |at: &str| {
            at.get(11..16)
                .or_else(|| at.get(5..10))
                .unwrap_or(at)
                .to_owned()
        };
        let edge = |at: Option<&(String, u64, u64)>| at.map(|(at, _, _)| short(at));
        let columns = bars.iter().enumerate().map(|(at, (when, value, failed))| {
            let mut tip = format!(
                "{}\n{name}: {}",
                when.replace('T', " "),
                theme::count(*value as f64)
            );
            if *failed > 0 {
                let text = tr!(
                    "stack.ai.usage.failed",
                    value = theme::count(*failed as f64)
                );
                tip = format!("{tip}\n{text}");
            }
            let tall = height(*value, most);
            let bad = if *value > 0 {
                (*failed as f32 / *value as f32).min(1.)
            } else {
                0.
            };
            div()
                .id(SharedString::from(format!("bar-{id}-{at}")))
                .flex_1()
                .h_full()
                .flex()
                .flex_col()
                .justify_end()
                .hover(move |s| s.bg(p.hover))
                .tooltip(move |window, cx| {
                    widgets::wrapping_tooltip(tip.clone().into(), px(240.), window, cx)
                })
                .child(
                    div()
                        .w_full()
                        .h(relative(tall))
                        .rounded_t(px(2.))
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .child(div().w_full().h(relative(bad)).bg(p.danger))
                        .child(div().w_full().flex_1().bg(p.accent)),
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
                    .flex()
                    .justify_between()
                    .text_size(theme::font(12.))
                    .text_color(p.muted)
                    .child(name.clone())
                    .child(short_count(most)),
            )
            .child(
                div()
                    .h(px(CHART_HEIGHT))
                    .flex()
                    .items_end()
                    .gap(px(if bars.len() > 40 { 1. } else { 3. }))
                    .border_b_1()
                    .border_color(p.stroke)
                    .children(columns),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_size(theme::font(12.))
                    .text_color(p.faint)
                    .children(edge(bars.first()))
                    .children(edge(bars.last())),
            )
            .into_any_element()
    }

    fn ai_share_rows(&self, what: &'static str, shares: &[UsageShare]) -> Vec<DeskRow> {
        shares
            .iter()
            .enumerate()
            .map(|(at, share)| {
                let (name, icon) = match what {
                    "used" => {
                        let known = model_names::friendly(&share.name);
                        (share.name.clone(), self.stack_logo(known.logo, "ChipIcon"))
                    }
                    "app" => {
                        let name = app_name(&share.name).map(str::to_owned);
                        let name = name.unwrap_or_else(|| match share.name.as_str() {
                            "" | "unknown" => label("stack.ai.usage.otherApps"),
                            other => other.to_owned(),
                        });
                        let logo = logos::for_ai(&name);
                        (name, self.stack_logo(logo, "AppIcon"))
                    }
                    _ => {
                        let name = self.ai_provider_name(&share.name);
                        let logo = logos::for_ai(&name);
                        (name, self.stack_logo(logo, "GlobeIcon"))
                    }
                };
                let count = |value: u64| DeskCell::counted(short_count(value), value as f64);
                DeskRow {
                    nested: false,
                    key: format!("{what}:{at}:{}", share.name),
                    icon,
                    name,
                    terms: vec![share.provider.clone()],
                    cells: vec![
                        count(share.requests),
                        count(share.input_tokens),
                        count(share.output_tokens),
                        DeskCell::counted(rate(share.success_rate), share.success_rate),
                        DeskCell::counted(duration(share.latency_ms), share.latency_ms),
                    ],
                    button: None,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::height;

    #[test]
    fn a_small_count_beside_a_large_one_is_still_seen() {
        assert_eq!(height(0, 1000), 0.);
        assert_eq!(height(0, 0), 0.);
        assert!(height(1, 100_000) >= 0.03);
        assert_eq!(height(1000, 1000), 1.);
    }
}
