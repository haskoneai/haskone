//! Intelligence in the settings: starting the AI servers with the app, the
//! switch of System insights, whose details
//! and client setup are a tab of the Intelligence page, and the pause of all
//! AI.
use super::super::section_rail::SectionCard;
use super::*;
use crate::frontend::layout::anchor_probe;
use haskone_core::part::Part;

impl Desktop {
    pub(super) fn ai_cards(
        &mut self,
        cards: &mut Vec<SectionCard>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let open = div()
            .relative()
            .child(
                self.btn(
                    "ai-open-access",
                    label("settings.ai.open"),
                    None,
                    Tone::Plain,
                )
                .on_click(cx.listener(|this, _, window, cx| this.open_ai_access(window, cx))),
            )
            .child(anchor_probe("ai-open-access", self.nav.anchors.clone()))
            .into_any_element();
        let title = label("stack.ai.tab.access");
        let switch = self.setting_toggle(
            "aiAccess",
            "stack.ai.tab.access",
            self.held.settings.ai_access,
            |enabled| crate::app_command::AppCommand::SetAiAccess { enabled },
            window,
            cx,
        );
        let brief = label("settings.ai.brief");
        cards.push(SectionCard::new(
            self.setting(
                "aiAccess",
                self.glyph("ComputerIcon"),
                title.clone(),
                Some(brief.clone().into_any_element()),
                None,
                vec![open, switch],
            ),
            [title, brief, label("settings.ai.title"), "MCP".to_owned()],
        ));
        let missing = self.held.dev_stack.get().is_some_and(|v| !v.has_ai());
        let (autostart, terms) = self.stack_autostart_card(Part::Ai, missing, window, cx);
        cards.push(SectionCard::new(autostart, terms));
        // Nothing to pause without a local server.
        let view = self.held.dev_stack.get().cloned();
        let pause = self.ai_actions(view.as_ref(), cx);
        if pause.is_empty() {
            return;
        }
        let title = label("stack.ai.tab.pause");
        let desc = tr!(
            "settings.ai.pauseDesc",
            router = haskone_core::catalog::ai_router_name()
        );
        cards.push(SectionCard::new(
            self.setting(
                "aiPause",
                self.glyph("PauseIcon"),
                title.clone(),
                Some(desc.clone().into_any_element()),
                None,
                pause,
            ),
            [title, desc],
        ));
    }
}
