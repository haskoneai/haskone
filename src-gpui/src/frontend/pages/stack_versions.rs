//! The Versions section of the Localhost page: a card per catalog server
//! (PHP, Apache, Nginx, MariaDB) with the version it runs and one wrapping
//! row of its versions, each a compact control: the one in use as a pill,
//! one installed as "Use …" with a remove button beside it, one in the
//! catalog as "Install …". The command line does each;
//! an install runs in the background and the card follows its progress
//! (`commands::dev_versions`).

use std::time::{Duration, Instant};

use super::*;
use crate::app_command::{AppCommand, RequestMeta};
use crate::commands::{
    DevAction, DevInstall, DevService, DevSite, DevStackView, DevVersion, DevVersionAction,
};
use crate::frontend::widgets::{ButtonExt, Tone};
use haskone_core::part::Part;

/// How long the card says an install is starting before the command line
/// has written its first progress: past it, a launch that never came to
/// anything no longer holds the buttons back.
pub(super) const START_GRACE: Duration = Duration::from_secs(15);

impl Desktop {
    /// One card per server the catalog has, with the words the section
    /// search finds it by.
    pub(super) fn stack_versions(
        &mut self,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> Vec<(AnyElement, Vec<String>)> {
        // Forget a requested install once its progress shows, or when it
        // never started.
        if let Some((service, since)) = &self.nav.stack_installing {
            let shown = view
                .services
                .iter()
                .any(|s| &s.id == service && s.installing.is_some());
            if shown || since.elapsed() > START_GRACE {
                self.nav.stack_installing = None;
            }
        }
        view.services
            .iter()
            .map(|service| {
                let mut terms = vec![service.name.clone(), service.id.clone()];
                terms.extend(service.versions.iter().map(|v| v.name.clone()));
                let running = match Part::of_service(&service.id) {
                    Part::Web => view.running,
                    Part::Ai => view.ai_running,
                };
                (self.stack_service(service, running, cx), terms)
            })
            .collect()
    }

    fn stack_service(
        &self,
        service: &DevService,
        running: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let requested = self
            .nav
            .stack_installing
            .as_ref()
            .is_some_and(|(id, _)| id == &service.id);
        let installing = service
            .installing
            .as_ref()
            .filter(|install| install.error.is_none());
        let busy = requested || installing.is_some();
        let in_use = service.versions.iter().find(|v| v.state == "inUse");
        let desc = if !service.enabled {
            label("stack.versions.off")
        } else if !service.elsewhere.is_empty() {
            tr!(
                "stack.versions.runsFrom",
                folder = service.elsewhere.clone()
            )
        } else if let Some(version) = in_use {
            tr!("stack.versions.uses", version = version.name.clone())
        } else {
            label("stack.versions.none")
        };
        let mut controls = Vec::new();
        if busy {
            controls.push(self.state_pill(install_state(installing), "busy"));
        }
        let error = service
            .installing
            .as_ref()
            .and_then(|install| install.error.clone())
            .map(|reason| tr!("stack.versions.failed", reason = reason).into_any_element());
        let chips: Vec<AnyElement> = service
            .versions
            .iter()
            .filter(|version| version.state != "notForThisSystem")
            .map(|version| self.stack_version_row(service, version, busy, running, cx))
            .collect();
        // Tests scroll to a server's versions by this anchor (`reveal`).
        let mut body = div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(crate::frontend::layout::anchor_probe(
                format!("stack-versions-{}", service.id),
                self.nav.anchors.clone(),
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.))
                    .children(chips),
            );
        if running && service.versions.iter().any(|v| v.state == "installed") {
            body = body.child(
                div()
                    .text_color(p.muted)
                    .child(label("stack.versions.stopToRemove")),
            );
        }
        self.setting_card(
            &format!("stack-versions-{}", service.id),
            self.stack_logo(Some(logos::for_service(&service.id)), "DownloadIcon"),
            service.name.clone(),
            Some(desc.into_any_element()),
            error,
            controls,
            Some(body.into_any_element()),
        )
    }

    /// A problem's "install it" action: the newest version the catalog has
    /// for this system, with an Install button that does what the Versions
    /// card's does; "Installing…" while one is under way.
    pub(super) fn stack_install_action(
        &self,
        index: usize,
        action: &DevAction,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let service = view.services.iter().find(|s| s.id == action.service);
        let newest = service.and_then(|s| s.versions.iter().find(|v| v.state == "available"));
        let busy = self
            .nav
            .stack_installing
            .as_ref()
            .is_some_and(|(id, _)| id == &action.service)
            || service
                .and_then(|s| s.installing.as_ref())
                .is_some_and(|install| install.error.is_none());
        let text = match (service, newest) {
            (Some(service), Some(version)) => tr!(
                "stack.installNewest",
                name = service.name.clone(),
                version = version.name.clone()
            ),
            _ => action.text.clone(),
        };
        let mut row = div().flex().items_center().gap(px(8.)).child(
            div()
                .flex_1()
                .min_w_0()
                .child(format!("{}. {text}", action.number)),
        );
        if busy {
            row = row.child(
                div()
                    .text_color(p.muted)
                    .child(label("stack.versions.installing")),
            );
        } else if let Some(version) = newest {
            let (id, name) = (action.service.clone(), version.name.clone());
            row = row.child(
                self.btn_small(
                    SharedString::from(format!("stack-install-{index}-{}", action.number)),
                    label("stack.versions.install"),
                    Some("DownloadIcon"),
                    Tone::Plain,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.stack_version_do(
                        DevVersionAction::Install,
                        id.clone(),
                        name.clone(),
                        window,
                        cx,
                    )
                })),
            );
        }
        row.into_any_element()
    }

    /// A version as one compact control: a pill for the one that runs;
    /// "Use …" and a remove button for one installed (tools, which always
    /// use the newest, have no Use); "Install …" for one in the catalog.
    fn stack_version_row(
        &self,
        service: &DevService,
        version: &DevVersion,
        busy: bool,
        running: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = format!("{}-{}", service.id, version.name);
        let send = |what: DevVersionAction| {
            let (service, name) = (service.id.clone(), version.name.clone());
            cx.listener(move |this: &mut Self, _: &gpui::ClickEvent, window, cx| {
                this.stack_version_do(what, service.clone(), name.clone(), window, cx)
            })
        };
        match version.state.as_str() {
            "inUse" => self.state_pill(
                format!("{} · {}", version.name, label("stack.versions.inUse")),
                "ok",
            ),
            "installed" => {
                let remove_text = tr!(
                    "stack.versions.removeVersion",
                    version = version.name.clone()
                );
                let tip = remove_text.clone();
                let remove = self
                    .btn_small_glyph(
                        SharedString::from(format!("stack-remove-{key}")),
                        "",
                        "TrashIcon",
                        12.,
                        Tone::Danger,
                    )
                    .accessibility_label(remove_text)
                    .tooltip(move |window, cx| {
                        crate::frontend::widgets::tooltip(tip.clone(), window, cx)
                    })
                    .inert_dimmed(running)
                    .on_click(send(DevVersionAction::Remove))
                    .into_any_element();
                let mut chip = div().flex().items_center().gap(px(2.));
                chip = if is_tool(&service.id) {
                    chip.child(self.state_pill(version.name.clone(), "off"))
                } else {
                    chip.child(
                        self.btn_small(
                            SharedString::from(format!("stack-use-{key}")),
                            tr!("stack.versions.useVersion", version = version.name.clone()),
                            Some("CheckIcon"),
                            Tone::Plain,
                        )
                        .on_click(send(DevVersionAction::Use)),
                    )
                };
                chip.child(remove).into_any_element()
            }
            _ => {
                let installing_this = service
                    .installing
                    .as_ref()
                    .is_some_and(|i| i.error.is_none() && i.version == version.name);
                if installing_this {
                    return self.state_pill(
                        format!(
                            "{} · {}",
                            version.name,
                            label("stack.versions.installingThis")
                        ),
                        "busy",
                    );
                }
                self.btn_small(
                    SharedString::from(format!("stack-install-{key}")),
                    tr!(
                        "stack.versions.installVersion",
                        version = version.name.clone()
                    ),
                    Some("DownloadIcon"),
                    Tone::Plain,
                )
                .inert_dimmed(busy)
                .on_click(send(DevVersionAction::Install))
                .into_any_element()
            }
        }
    }

    /// Install starts at once (the card shows its progress); Use says it in
    /// a notice; Remove asks first, as it deletes the version's folder.
    pub(super) fn stack_version_do(
        &mut self,
        action: DevVersionAction,
        service: String,
        version: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The confirmation names the server as the page shows it.
        let name = self
            .held
            .dev_stack
            .get()
            .and_then(|view| view.services.iter().find(|s| s.id == service))
            .map_or_else(|| service.clone(), |s| s.name.clone());
        let title = tr!(
            "stack.versions.removeTitle",
            name = name,
            version = version.clone()
        );
        let send = move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            if action == DevVersionAction::Install {
                this.nav.stack_installing = Some((service.clone(), Instant::now()));
            }
            this.request(
                AppCommand::DevStackVersion {
                    action,
                    service: service.clone(),
                    version: version.clone(),
                },
                None,
                RequestMeta::default(),
                window,
                cx,
            );
        };
        if action == DevVersionAction::Remove {
            self.ask(
                title,
                label("stack.versions.removeDesc"),
                label("stack.versions.remove"),
                true,
                send,
                window,
                cx,
            );
        } else {
            send(self, window, cx);
        }
    }
}

/// Whether a catalog entry is a tool rather than a server.
fn is_tool(id: &str) -> bool {
    matches!(
        id,
        haskone_core::tools::PHPMYADMIN
            | haskone_core::tools::COMPOSER
            | haskone_core::freellmapi::ID
    )
}

/// The install pill: how far the download is, then unpacking.
pub(super) fn install_state(install: Option<&DevInstall>) -> String {
    match install {
        Some(DevInstall {
            done,
            total: Some(total),
            ..
        }) if *total > 0 && done >= total => label("stack.versions.unpacking"),
        Some(DevInstall {
            done,
            total: Some(total),
            ..
        }) if *total > 0 => tr!(
            "stack.versions.downloading",
            percent = (done * 100 / total).min(99)
        ),
        _ => label("stack.versions.installing"),
    }
}

/// What a site's PHP drop-down offers: the stack's own PHP (`None`) first,
/// then each version installed in `bin/php/`, newest first; and which of
/// them the site runs. A site asking for one not among them (not
/// installed, or a folder elsewhere) gets that request as a last choice,
/// picked, so the box says what it asks for. No drop-down when PHP is off
/// or nothing is installed.
fn php_choices(
    php: Option<&DevService>,
    site: &DevSite,
) -> Option<(Vec<Option<String>>, Option<usize>)> {
    let php = php.filter(|php| php.enabled)?;
    let installed: Vec<&DevVersion> = php
        .versions
        .iter()
        .filter(|v| matches!(v.state.as_str(), "inUse" | "installed"))
        .collect();
    if installed.is_empty() {
        return None;
    }
    let mut choices = vec![None];
    choices.extend(installed.iter().map(|v| Some(v.name.clone())));
    if site.php.is_empty() {
        return Some((choices, Some(0)));
    }
    let found = choices
        .iter()
        .position(|c| c.as_deref() == Some(site.php_version.as_str()));
    let selected = found.unwrap_or_else(|| {
        choices.push(Some(site.php.clone()));
        choices.len() - 1
    });
    Some((choices, Some(selected)))
}

impl Desktop {
    /// The drop-down on a site's card that picks its PHP, or none. The
    /// command line writes the choice to `haskone.toml`; a running stack
    /// takes it at its next start, as the notice says.
    pub(super) fn stack_site_php(
        &self,
        index: usize,
        php: Option<&DevService>,
        site: &DevSite,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (choices, selected) = php_choices(php, site)?;
        let in_use = php
            .and_then(|php| php.versions.iter().find(|v| v.state == "inUse"))
            .map(|v| v.name.clone());
        // The request that matches no installed version is the last choice.
        let asked =
            (site.php_version.is_empty() && !site.php.is_empty()).then(|| choices.len() - 1);
        let options = choices
            .iter()
            .enumerate()
            .map(|(at, choice)| match (choice, &in_use) {
                (Some(version), _) if Some(at) == asked && site.php_missing => {
                    tr!("stack.phpMissing", version = version.clone())
                }
                (Some(version), _) => tr!("stack.phpOption", version = version.clone()),
                (None, Some(version)) => tr!("stack.phpDefault", version = version.clone()),
                (None, None) => tr!("stack.phpDefaultPlain"),
            })
            .collect();
        let name = site.name.clone();
        Some(self.select(
            SharedString::from(format!("stack-site-php-{index}")),
            label("stack.sitePhp"),
            options,
            selected,
            false,
            move |this, picked, window, cx| {
                if Some(picked) == selected {
                    return;
                }
                let Some(version) = choices.get(picked).cloned() else {
                    return;
                };
                this.request(
                    AppCommand::DevSitePhp {
                        site: name.clone(),
                        version,
                    },
                    None,
                    RequestMeta::default(),
                    window,
                    cx,
                );
            },
            cx,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{install_state, php_choices};
    use crate::commands::{DevInstall, DevService, DevSite, DevVersion};

    fn php(enabled: bool, versions: &[(&str, &str)]) -> DevService {
        DevService {
            id: "php".into(),
            name: "PHP".into(),
            enabled,
            versions: versions
                .iter()
                .map(|(name, state)| DevVersion {
                    name: (*name).into(),
                    state: (*state).into(),
                })
                .collect(),
            ..DevService::default()
        }
    }

    fn site(php: &str, php_version: &str) -> DevSite {
        DevSite {
            name: "shop".into(),
            php: php.into(),
            php_version: php_version.into(),
            ..DevSite::default()
        }
    }

    #[test]
    fn a_site_picks_from_the_stacks_php_and_the_installed_versions() {
        let service = php(
            true,
            &[
                ("8.5.1", "available"),
                ("8.4.29", "inUse"),
                ("8.3.30", "installed"),
            ],
        );
        let (choices, selected) = php_choices(Some(&service), &site("", "")).unwrap();
        assert_eq!(
            choices,
            [None, Some("8.4.29".into()), Some("8.3.30".into())]
        );
        assert_eq!(selected, Some(0));
        let (_, selected) = php_choices(Some(&service), &site("8.3", "8.3.30")).unwrap();
        assert_eq!(selected, Some(2));
        // It asks for one that is not installed: that request is the last
        // choice, and picked.
        let (choices, selected) = php_choices(Some(&service), &site("7.4", "")).unwrap();
        assert_eq!(choices.last(), Some(&Some("7.4".into())));
        assert_eq!(selected, Some(3));
    }

    #[test]
    fn no_php_picker_without_an_installed_php_that_runs() {
        let off = php(false, &[("8.4.29", "inUse")]);
        assert!(php_choices(Some(&off), &site("", "")).is_none());
        let none = php(true, &[("8.4.29", "available")]);
        assert!(php_choices(Some(&none), &site("", "")).is_none());
        assert!(php_choices(None, &site("", "")).is_none());
    }

    #[test]
    fn the_pill_follows_the_download_then_unpacking() {
        let at = |done, total| DevInstall {
            version: "8.4.29".into(),
            done,
            total,
            error: None,
        };
        // Texts are not asserted (tests run in any language): only that the
        // three phases differ.
        let starting = install_state(None);
        let halfway = install_state(Some(&at(50, Some(100))));
        let unpacking = install_state(Some(&at(100, Some(100))));
        let unknown = install_state(Some(&at(10, None)));
        assert_ne!(starting, halfway);
        assert_ne!(halfway, unpacking);
        assert_eq!(starting, unknown);
    }
}
