//! The Intelligence page's Activity tab: which programs are connected
//! to AI services and the coding agents' sessions, as the host last read them
//! (`commands::dev_ai_activity`). The row selected opens a pane.

use super::ai_load::Program;
use super::desk::{DeskCell, DeskColumn, DeskGroup, DeskPane, DeskRow};
use super::*;
use crate::dev_page::{DevAiActivity, DevAiSession, DevAiTalk};
use crate::frontend::logos;
use haskone_core::ai_programs::{self, Kind};
use haskone_core::model_names;

/// What a program is called: the stack's router goes by the product's name.
pub(super) fn called(known: ai_programs::Known) -> String {
    if known.id == haskone_core::freellmapi::ID {
        haskone_core::catalog::ai_router_name()
    } else {
        known.name.to_owned()
    }
}

/// The connections of a program to a service added up, whichever of its
/// processes hold them.
fn joined(talks: &[DevAiTalk], program: impl Fn(u32) -> String) -> Vec<(String, DevAiTalk)> {
    let mut found: Vec<(String, DevAiTalk)> = Vec::new();
    for talk in talks {
        let name = program(talk.pid);
        match found
            .iter_mut()
            .find(|(known, first)| *known == name && first.service == talk.service)
        {
            Some((_, first)) => first.connections += talk.connections,
            None => found.push((name, talk.clone())),
        }
    }
    found.sort_by(|a, b| (&a.0, &a.1.service).cmp(&(&b.0, &b.1.service)));
    found
}

pub(super) fn described(known: ai_programs::Known) -> String {
    let maker = known.maker;
    // The stack's own router, which runs its local models too (ai_programs::running).
    if known.id == haskone_core::freellmapi::ID {
        return tr!("stack.ai.tab.routerKind", maker = maker);
    }
    match known.kind {
        Kind::Agent => tr!("stack.ai.toolCli", maker = maker),
        Kind::App => tr!("stack.ai.toolApp", maker = maker),
        Kind::Editor => tr!("stack.ai.tab.editor", maker = maker),
        Kind::Runner => tr!("stack.ai.tab.runner", maker = maker),
    }
}

/// The coding agent a session is of, and its logo.
fn agent(session: &DevAiSession) -> (&str, Option<&'static str>) {
    match session.agent.as_str() {
        "claude-code" => ("Claude Code", Some("claude")),
        "codex" => ("Codex CLI", None),
        other => (other, None),
    }
}

fn column(name: String, width: Option<f32>, figures: bool, least: f32) -> DeskColumn {
    DeskColumn {
        name,
        width,
        figures,
        least,
    }
}

pub(super) fn program_key(program: &Program) -> String {
    format!("program:{}", program.known.id)
}

fn session_key(session: &DevAiSession) -> String {
    format!(
        "session:{}:{}:{}",
        session.agent, session.project, session.started
    )
}

impl Desktop {
    /// Connections and sessions, each a group.
    pub(super) fn ai_activity_table(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let activity = self.held.ai_activity.get().cloned();
        let groups = vec![
            self.ai_talks_group(activity.as_ref(), cx),
            self.ai_sessions_group(activity.as_ref()),
        ];
        let selected = self.desk("ai").selected.clone();
        let pane = activity.as_ref().zip(selected).and_then(|(activity, key)| {
            let mut sessions = activity.sessions.iter();
            let session = sessions.find(|s| session_key(s) == key)?;
            Some(self.ai_session_pane(session))
        });
        let columns = vec![
            column(label("performance.disk.page.details"), None, false, 560.),
            column(label("stack.ai.tab.tokenColumn"), Some(90.), true, 420.),
            column(label("common.status"), Some(200.), true, 0.),
        ];
        let tiles = self.ai_activity_tiles(activity.as_ref());
        let above = self.desk_tiles("ai", tiles, window).into_iter().collect();
        self.desk_table("ai", above, columns, groups, pane, window, cx)
    }

    /// What the sessions and the router used, added up.
    fn ai_activity_tiles(&self, activity: Option<&DevAiActivity>) -> Vec<AnyElement> {
        let missing = label("format.missing");
        let week = label("stack.ai.tab.sevenDays");
        let figure = |value: Option<u64>| value.map_or_else(|| missing.clone(), short_count);
        let connections = activity.map(|a| a.talks.iter().map(|t| t.connections as u64).sum());
        let mut services: Vec<&str> = activity
            .iter()
            .flat_map(|a| a.talks.iter().map(|t| t.service.as_str()))
            .collect();
        services.sort_unstable();
        services.dedup();
        // Sessions still being read are not in the sums yet.
        let tokens = activity.and_then(|a| {
            a.sessions
                .iter()
                .filter_map(|s| s.tokens_lately)
                .reduce(|x, y| crate::dev_page::DevAiTokens {
                    input: x.input + y.input,
                    output: x.output + y.output,
                    cached: x.cached + y.cached,
                    answers: x.answers + y.answers,
                })
        });
        let usage = activity.and_then(|a| a.usage.as_ref());
        let requests = usage.map(|u| u.iter().map(|m| m.requests).sum());
        let used = usage.map(|u| u.iter().map(|m| m.input_tokens + m.output_tokens).sum());
        [
            (
                "stack.ai.tab.talks",
                figure(connections),
                services.join(", "),
            ),
            (
                "stack.ai.tab.sessions",
                figure(activity.map(|a| a.sessions.len() as u64)),
                week.clone(),
            ),
            (
                "stack.ai.tab.tokensIn",
                figure(tokens.map(|t| t.input)),
                tokens.map_or_else(String::new, |t| {
                    format!(
                        "{}: {}",
                        label("stack.ai.tab.tokensCached"),
                        short_count(t.cached)
                    )
                }),
            ),
            (
                "stack.ai.tab.tokensOut",
                figure(tokens.map(|t| t.output)),
                tokens.map_or_else(String::new, |t| {
                    format!(
                        "{}: {}",
                        label("stack.ai.tab.answers"),
                        short_count(t.answers)
                    )
                }),
            ),
            (
                "stack.ai.tab.requests",
                figure(requests),
                used.map_or(week, |used| {
                    format!(
                        "{}: {}",
                        label("stack.ai.tab.tokenColumn"),
                        short_count(used)
                    )
                }),
            ),
        ]
        .into_iter()
        .map(|(name, value, note)| {
            self.dash_tile(label(name), value, note, None)
                .into_any_element()
        })
        .collect()
    }

    /// The product's logo, or its executable's own icon.
    pub(super) fn ai_program_icon(
        &self,
        known: Option<ai_programs::Known>,
        pid: u32,
        cx: &App,
    ) -> AnyElement {
        if let Some(logo) = known
            .and_then(|k| k.logo)
            .and_then(|name| logos::logo(name, &self.nav.palette))
        {
            return logo.into_any_element();
        }
        // The stack's servers run in a shared runtime, whose icon says nothing.
        if known.is_some_and(|k| k.kind == Kind::Runner) {
            return self.brand_mark();
        }
        let process = self
            .snapshot
            .as_ref()
            .and_then(|s| s.processes.iter().find(|p| p.pid == pid));
        self.process_icon(process, 18., cx)
    }

    fn ai_talks_group(&self, activity: Option<&DevAiActivity>, cx: &App) -> DeskGroup {
        let owners = &self.nav.ai_load.owners;
        let processes = self.snapshot.as_ref().map(|s| &s.processes);
        let name = |pid: u32| match owners.get(&pid) {
            Some(known) => called(*known),
            None => processes
                .and_then(|list| list.iter().find(|p| p.pid == pid))
                .map_or_else(|| format!("PID {pid}"), |p| p.name.to_string()),
        };
        let rows = joined(activity.map_or(&[], |a| &a.talks), name)
            .into_iter()
            .map(|(program, talk)| DeskRow {
                nested: false,
                key: format!("talk:{program}:{}", talk.service),
                icon: self.ai_program_icon(owners.get(&talk.pid).copied(), talk.pid, cx),
                name: program,
                terms: vec![talk.service.clone()],
                cells: vec![
                    DeskCell::text(talk.service),
                    DeskCell::none(),
                    DeskCell::counted(
                        tr!(
                            "stack.ai.tab.connections",
                            value = theme::count(talk.connections as f64)
                        ),
                        talk.connections as f64,
                    ),
                ],
                button: None,
            })
            .collect();
        DeskGroup {
            title: label("stack.ai.tab.talks"),
            rows,
            controls: Vec::new(),
            empty: label(if activity.is_some() {
                "stack.ai.tab.noTalks"
            } else {
                "stack.ai.looking"
            }),
        }
    }

    fn ai_sessions_group(&self, activity: Option<&DevAiActivity>) -> DeskGroup {
        let sessions = activity.map_or(&[][..], |a| &a.sessions);
        let rows = sessions
            .iter()
            .map(|session| {
                let (agent, logo) = agent(session);
                let mut facts = vec![agent.to_owned()];
                facts.extend(
                    session
                        .model
                        .as_deref()
                        .map(|model| model_names::friendly(model).title),
                );
                facts.push(super::history::duration_label(
                    (session.last - session.started).max(0),
                ));
                let tokens = session.tokens;
                let facts = facts.join(" · ");
                DeskRow {
                    nested: false,
                    key: session_key(session),
                    icon: self.stack_logo(logo, "CodeIcon"),
                    name: session.project.clone(),
                    terms: vec![facts.clone()],
                    cells: vec![
                        DeskCell::text(facts),
                        match tokens {
                            Some(t) => DeskCell::counted(
                                short_count(t.input + t.output),
                                (t.input + t.output) as f64,
                            ),
                            // Its files are still being read.
                            None => DeskCell::pending("…"),
                        },
                        DeskCell::counted(
                            tr!(
                                "stack.ai.tab.lastActive",
                                time = super::settings::short_time(session.last)
                            ),
                            session.last as f64,
                        ),
                    ],
                    button: None,
                }
            })
            .collect();
        DeskGroup {
            title: label("stack.ai.tab.sessions"),
            rows,
            controls: Vec::new(),
            empty: label(if activity.is_some() {
                "stack.ai.tab.noSessions"
            } else {
                "stack.ai.looking"
            }),
        }
    }

    fn ai_session_pane(&self, session: &DevAiSession) -> DeskPane {
        let (agent, logo) = agent(session);
        let mut facts = Vec::new();
        facts.extend(session.model.as_deref().map(|model| {
            (
                label("stack.ai.tab.models"),
                model_names::friendly(model).title,
            )
        }));
        facts.push((
            label("details.started"),
            super::settings::short_time(session.started),
        ));
        facts.push((
            label("stack.dash.upTime"),
            super::history::duration_label((session.last - session.started).max(0)),
        ));
        let whole = |value: u64| theme::count(value as f64);
        match session.tokens {
            Some(t) => facts.extend([
                (label("stack.ai.tab.answers"), whole(t.answers)),
                (label("stack.ai.tab.tokensIn"), whole(t.input)),
                (label("stack.ai.tab.tokensOut"), whole(t.output)),
                (label("stack.ai.tab.tokensCached"), whole(t.cached)),
            ]),
            None => facts.push((label("stack.ai.tab.tokenColumn"), label("stack.checking"))),
        }
        DeskPane {
            icon: self.stack_logo(logo, "CodeIcon"),
            name: session.project.clone(),
            about: agent.to_owned(),
            facts,
            more: vec![self.ai_pane_note(label("stack.ai.tab.sessionsDesc"))],
        }
    }

    pub(super) fn ai_pane_note(&self, text: String) -> AnyElement {
        div()
            .text_size(theme::font(12.))
            .text_color(self.nav.palette.muted)
            .child(text)
            .into_any_element()
    }
}

/// A count as short as it stays clear: 940, 12.4K, 3.1M, 1.2B.
pub(super) fn short_count(value: u64) -> String {
    let value = value as f64;
    let (scaled, unit) = match value {
        v if v >= 1e9 => (v / 1e9, "B"),
        v if v >= 1e6 => (v / 1e6, "M"),
        v if v >= 1e4 => (v / 1e3, "K"),
        v => return theme::count(v),
    };
    format!("{}{unit}", crate::regional::number!("{:.1}", scaled))
}

#[cfg(test)]
mod tests {
    use super::{DevAiTalk, joined, short_count};

    #[test]
    fn long_counts_are_shortened() {
        assert_eq!(short_count(940), "940");
        assert!(short_count(12_400).ends_with('K'));
        assert!(short_count(3_026_505).ends_with('M'));
        assert!(short_count(2_000_000_000).ends_with('B'));
    }

    #[test]
    fn a_programs_connections_to_a_service_are_one_row() {
        let talk = |pid, service: &str, connections| DevAiTalk {
            pid,
            service: service.into(),
            logo: None,
            connections,
        };
        let talks = [
            talk(7, "Contoso AI", 2),
            talk(8, "Contoso AI", 1),
            talk(8, "Fabrikam AI", 1),
            talk(9, "Contoso AI", 4),
        ];
        let name = |pid: u32| if pid == 9 { "a" } else { "b" }.to_owned();
        let rows = joined(&talks, name);
        let told: Vec<_> = rows
            .iter()
            .map(|(p, t)| (p.as_str(), t.service.as_str(), t.connections))
            .collect();
        assert_eq!(
            told,
            [
                ("a", "Contoso AI", 4),
                ("b", "Contoso AI", 3),
                ("b", "Fabrikam AI", 1)
            ]
        );
    }
}
