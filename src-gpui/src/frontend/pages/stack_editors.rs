//! The Open in… button on a project's row: its folder in a code editor, the
//! one picked last (`siteEditor`) when it is still installed, else the first
//! found, with a menu beside it: every editor with its own icon, a terminal,
//! the folder and the browser. The host
//! lists the editors (`DevStackView::editors`, from
//! `haskone_core::editors`) and the command line opens them.

use super::*;
use crate::commands::{DevEditor, DevSite, DevStackTarget};
use crate::frontend::layout::{Side, anchor_probe};
use crate::frontend::logos;
use crate::frontend::studio_mark;
use crate::frontend::widgets::Tone;
use crate::frontend::{FrontendAction, MenuItem, MenuLogo};

/// The preference that keeps the editor picked last.
const LAST_EDITOR: &str = "siteEditor";
use haskone_core::editors::{STUDIO, TERMINAL};

/// The menu's entries besides the editors; neither is remembered.
const FOLDER: &str = "folder";
pub(super) const BROWSER: &str = "browser";
/// Opens haskone Studio's page, where it can be downloaded; shown while
/// Studio is not installed.
const GET_STUDIO: &str = "get-studio";

/// The editor the button opens: the one picked last when it is still
/// installed, else the first found; when none is, the page where haskone
/// Studio can be downloaded.
fn editor_for(editors: &[DevEditor], last: Option<&str>) -> DevEditor {
    last.and_then(|id| editors.iter().find(|e| e.id == id))
        .or_else(|| editors.iter().find(|e| e.id != TERMINAL))
        .cloned()
        .unwrap_or_else(|| DevEditor {
            id: GET_STUDIO.into(),
            name: String::new(),
        })
}

/// The page that says how to get haskone Studio: its docs on the product's
/// website, else Gui's project page.
fn studio_page() -> String {
    haskone_brand::HOMEPAGE.map_or_else(
        || haskone_core::gui::PROJECT_PAGE.to_owned(),
        |home| format!("{}/docs/studio/", home.trim_end_matches('/')),
    )
}

/// An editor's own icon, decoded once it is read (`editor_icons`).
fn editor_image(id: &str) -> Option<std::sync::Arc<Image>> {
    use std::{cell::RefCell, collections::HashMap, sync::Arc};
    type Decoded = HashMap<String, (Arc<[u8]>, Arc<Image>)>;
    thread_local! {
        static DECODED: RefCell<Decoded> = RefCell::default();
    }
    let png = crate::editor_icons::png(id)?;
    Some(DECODED.with_borrow_mut(|decoded| {
        if let Some((known, image)) = decoded.get(id)
            && Arc::ptr_eq(known, &png)
        {
            return image.clone();
        }
        let image = Arc::new(Image::from_bytes(ImageFormat::Png, png.to_vec()));
        decoded.insert(id.to_owned(), (png, image.clone()));
        image
    }))
}

/// An editor's logo: haskone Studio's own mark, else the icon of
/// the editor's program, else its mark or picture from `logos`, else the
/// interface's code icon.
fn editor_logo(id: &str) -> MenuLogo {
    if id == STUDIO || id == GET_STUDIO {
        return MenuLogo::Studio;
    }
    if id == TERMINAL {
        return MenuLogo::Glyph("RunTaskIcon");
    }
    if let Some(image) = editor_image(id) {
        return MenuLogo::Image(image);
    }
    if let Some(mark) = logos::for_editor(id) {
        return MenuLogo::Mark(mark);
    }
    logos::picture_for_editor(id).map_or(MenuLogo::Glyph("CodeIcon"), MenuLogo::Picture)
}

impl Desktop {
    /// An editor's name as the page shows it.
    pub(super) fn editor_name(editor: &DevEditor) -> String {
        if editor.id == STUDIO {
            tr!("stack.studio")
        } else {
            editor.name.clone()
        }
    }

    /// The editor a site's button opens now (`editor_for`).
    pub(super) fn preferred_editor(&self, editors: &[DevEditor]) -> DevEditor {
        editor_for(editors, self.last_editor().as_deref())
    }

    fn last_editor(&self) -> Option<String> {
        self.prefs
            .get(LAST_EDITOR, Value::Null)
            .as_str()
            .map(str::to_owned)
    }

    /// Opens `site` in `editor` and remembers the choice for every site.
    pub(in crate::frontend) fn open_site_in(
        &mut self,
        site: String,
        editor: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if editor == FOLDER {
            self.stack_open(DevStackTarget::Folder(Some(site)), window, cx);
            return;
        }
        if editor == BROWSER {
            let sites = self.held.dev_stack.get().map(super::stack_table::addressed);
            let address = sites
                .into_iter()
                .flatten()
                .find(|s| s.name == site)
                .map(|s| s.address);
            if let Some(address) = address {
                self.stack_open(DevStackTarget::Address(address), window, cx);
            }
            return;
        }
        if editor == GET_STUDIO {
            self.stack_open(DevStackTarget::Address(studio_page()), window, cx);
            return;
        }
        self.prefs.set(LAST_EDITOR, editor.clone());
        self.stack_open(DevStackTarget::Editor { site, editor }, window, cx);
        cx.notify();
    }

    /// The editor's logo on row `index`'s button; haskone Studio's moves
    /// while the button is pointed at.
    fn editor_mark(&self, id: &str, index: usize) -> AnyElement {
        match editor_logo(id) {
            MenuLogo::Studio => match &self.nav.studio_mark {
                Some((row, mark)) if *row == index => mark.clone().into_any_element(),
                _ => studio_mark::still(16.).into_any_element(),
            },
            MenuLogo::Image(image) => img(image).size(px(16.)).flex_shrink_0().into_any_element(),
            MenuLogo::Picture(name) => logos::picture(name).map_or_else(
                || self.glyph("CodeIcon"),
                |image| img(image).size(px(16.)).flex_shrink_0().into_any_element(),
            ),
            MenuLogo::Mark(name) => logos::logo(name, &self.nav.palette).map_or_else(
                || self.glyph("CodeIcon"),
                |mark| mark.size(px(16.)).into_any_element(),
            ),
            MenuLogo::Glyph(name) => icon(name, self.nav.palette.ink)
                .size(px(16.))
                .into_any_element(),
        }
    }

    /// The button, with the editor's icon, and the menu beside it: the
    /// editors found, a terminal, the folder and the browser.
    pub(super) fn stack_site_open_in(
        &self,
        index: usize,
        site: &DevSite,
        editors: &[DevEditor],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let editor = editor_for(editors, self.last_editor().as_deref());
        let name = site.name.clone();
        let chosen = editor.id.clone();
        let studio = editor.id == STUDIO || editor.id == GET_STUDIO;
        let still = self.options.fixture.is_some();
        let text = if editor.id == GET_STUDIO {
            tr!("stack.getStudio")
        } else {
            tr!("stack.openIn", name = Self::editor_name(&editor))
        };
        let main = self
            .btn_small(
                SharedString::from(format!("stack-site-editor-{index}")),
                SharedString::default(),
                None,
                Tone::Plain,
            )
            .accessibility_label(text.clone())
            .child(self.editor_mark(&editor.id, index))
            .child(text)
            .when(studio, |button| {
                button.on_hover(cx.listener(move |this, on: &bool, _, cx| {
                    if *on {
                        let mark = cx.new(|_| studio_mark::StudioMark::new(16., still));
                        this.nav.studio_mark = Some((index, mark));
                    } else if this
                        .nav
                        .studio_mark
                        .as_ref()
                        .is_some_and(|(row, _)| *row == index)
                    {
                        // Back to the still mark.
                        this.nav.studio_mark = None;
                    }
                    cx.notify();
                }))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_site_in(name.clone(), chosen.clone(), window, cx);
            }));
        let row = div()
            .flex()
            .items_center()
            .gap(px(2.))
            .flex_shrink_0()
            .child(main);
        let anchor: SharedString = format!("stack-site-editors-{index}").into();
        let item = |text: String, id: &str, logo| {
            MenuItem::new(
                text,
                FrontendAction::OpenSiteIn {
                    site: site.name.clone(),
                    editor: id.to_owned(),
                },
            )
            .logo(logo)
        };
        let mut items: Vec<MenuItem> = editors
            .iter()
            .map(|other| {
                item(Self::editor_name(other), &other.id, editor_logo(&other.id))
                    .checked(other.id == editor.id)
            })
            .collect();
        if !editors.iter().any(|e| e.id == STUDIO) {
            items.push(item(tr!("stack.getStudio"), GET_STUDIO, MenuLogo::Studio));
        }
        items.push(item(
            label("stack.folder"),
            FOLDER,
            MenuLogo::Glyph("FolderOpenIcon"),
        ));
        items.push(item(
            label("stack.openLocalhost"),
            BROWSER,
            MenuLogo::Glyph("GlobeIcon"),
        ));
        let menu_anchor = anchor.clone();
        let more = self
            .btn_small_glyph(
                anchor.clone(),
                SharedString::default(),
                "ChevronDown",
                14.,
                Tone::Plain,
            )
            .accessibility_label(label("stack.chooseEditor"))
            .child(anchor_probe(anchor, self.nav.anchors.clone()))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_anchored(items.clone(), &menu_anchor, Side::Below, window, cx);
            }));
        row.child(more).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{GET_STUDIO, STUDIO, TERMINAL, editor_for};
    use crate::commands::DevEditor;

    fn editor(id: &str) -> DevEditor {
        DevEditor {
            id: id.into(),
            name: id.into(),
        }
    }

    #[test]
    fn the_button_opens_the_last_editor_while_it_is_installed() {
        let found = [editor(STUDIO), editor("vscode"), editor("phpstorm")];
        assert_eq!(editor_for(&found, Some("phpstorm")).id, "phpstorm");
        assert_eq!(editor_for(&found, None).id, STUDIO);
        // Uninstalled since: the first found.
        assert_eq!(editor_for(&found, Some("zed")).id, STUDIO);
        assert_eq!(editor_for(&found[1..], Some("zed")).id, "vscode");
        // None found: the page where haskone Studio can be downloaded.
        assert_eq!(editor_for(&[], Some("vscode")).id, GET_STUDIO);
        // A terminal is never the default.
        assert_eq!(editor_for(&[editor(TERMINAL)], None).id, GET_STUDIO);
    }

    #[test]
    fn the_studio_page_is_on_the_website() {
        let page = super::studio_page();
        assert!(page.starts_with("https://"));
    }
}
