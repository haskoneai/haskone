//! Localhost in the settings: starting the server with the app, and the way
//! to the page's Config tab, which holds what belongs to the server itself.
use super::super::section_rail::SectionCard;
use super::*;
use crate::frontend::layout::anchor_probe;
use haskone_core::part::Part;

impl Desktop {
    pub(super) fn localhost_cards(
        &mut self,
        cards: &mut Vec<SectionCard>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let missing = self.held.dev_stack.get().is_some_and(|v| !v.cli_found);
        let (autostart, terms) = self.stack_autostart_card(Part::Web, missing, window, cx);
        cards.push(SectionCard::new(autostart, terms));
        let open = div()
            .relative()
            .child(
                self.btn(
                    "settings-open-localhost",
                    label("settings.localhost.open"),
                    None,
                    Tone::Plain,
                )
                .on_click(cx.listener(|this, _, window, cx| this.open_stack_config(window, cx))),
            )
            .child(anchor_probe(
                "settings-open-localhost",
                self.nav.anchors.clone(),
            ))
            .into_any_element();
        cards.push(self.setting_text(
            "localhostConfig",
            "SettingsIcon",
            "settings.localhost.title",
            "settings.localhost.desc",
            vec![open],
        ));
    }
}
