//! The Board (docs/project/board.md): cards that agents, people, devices
//! and the app post for the owner. A card either waits for an answer
//! ("Needs you") or is news ("No rush"). The store is a JSON file in the
//! stack's data folder (`data/board/`); what the cards say never goes into
//! the logs.
//!
//! Nothing here acts on an answer: an answer is text that goes back to
//! whoever asked.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// A card's title is cut to this many characters.
pub const TITLE_MAX: usize = 200;
/// A card's text is cut to this many characters.
pub const TEXT_MAX: usize = 4_000;
/// At most this many choices, each cut to `CHOICE_MAX` characters.
pub const CHOICES_MAX: usize = 6;
pub const CHOICE_MAX: usize = 40;
/// Cards one poster may post in an hour.
pub const POSTS_PER_HOUR: usize = 60;
/// How long closed questions and read news are kept, in seconds (30 days).
pub const KEEP_SECS: u64 = 30 * 24 * 60 * 60;

const HOUR: u64 = 60 * 60;

/// The folder of the store, in the stack's data folder.
pub fn folder(data: &Path) -> PathBuf {
    data.join("board")
}

fn file(data: &Path) -> PathBuf {
    folder(data).join("board.json")
}

/// Whether a card waits for an answer or is news.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Lane {
    NeedsYou,
    NoRush,
}

/// What kind of member posted a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Agent,
    Person,
    Device,
    App,
}

/// Who posted a card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Poster {
    pub name: String,
    pub kind: Kind,
}

/// How a question was closed: answered by someone, or ended unanswered
/// (`by` and `answer` empty).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Closed {
    pub at: u64,
    pub by: Option<String>,
    pub answer: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub id: String,
    pub lane: Lane,
    pub from: Poster,
    pub title: String,
    #[serde(default)]
    pub text: String,
    /// The answers offered; empty means any text.
    #[serde(default)]
    pub choices: Vec<String>,
    /// Unix seconds.
    pub posted: u64,
    /// When an unanswered question stops waiting.
    #[serde(default)]
    pub ends: Option<u64>,
    #[serde(default)]
    pub closed: Option<Closed>,
    /// News the owner has seen.
    #[serde(default)]
    pub read: bool,
}

impl Card {
    /// A question still waiting for its answer.
    pub fn open(&self) -> bool {
        self.lane == Lane::NeedsYou && self.closed.is_none()
    }

    /// Whether the store may forget it at `now`.
    fn spent(&self, now: u64) -> bool {
        let done = match self.lane {
            Lane::NeedsYou => self.closed.as_ref().map(|c| c.at),
            Lane::NoRush => self.read.then_some(self.posted),
        };
        done.is_some_and(|at| now.saturating_sub(at) > KEEP_SECS)
    }
}

/// What a poster asks to post.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewCard {
    pub lane: Lane,
    pub from: Poster,
    pub title: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub choices: Vec<String>,
    /// How long a question waits, in seconds; none waits until answered.
    #[serde(default)]
    pub wait_secs: Option<u64>,
}

/// Why a post or an answer is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NoTitle,
    NoName,
    TooMany,
    Unknown,
    NotOpen,
    NotAChoice,
    Empty,
}

impl Refusal {
    /// Plain words for the one who asked.
    pub fn message(self) -> &'static str {
        match self {
            Self::NoTitle => "A card needs a title.",
            Self::NoName => "A card needs the poster's name.",
            Self::TooMany => "This poster has posted too many cards in the last hour.",
            Self::Unknown => "There is no such card.",
            Self::NotOpen => "This card is not waiting for an answer.",
            Self::NotAChoice => "That answer is not one of the card's choices.",
            Self::Empty => "The answer is empty.",
        }
    }
}

/// Everything the store keeps.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Store {
    pub cards: Vec<Card>,
    /// The number the next card's id takes.
    pub next: u64,
}

/// `text` without surrounding space, cut to `max` characters, with line
/// breaks kept only where `lines` allows.
fn tidy(text: &str, max: usize, lines: bool) -> String {
    let text = text.trim();
    let text: String = if lines {
        text.to_owned()
    } else {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    text.chars().take(max).collect()
}

impl Store {
    pub fn load(data: &Path) -> Self {
        fs::read_to_string(file(data))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, data: &Path) -> Result<(), String> {
        let folder = folder(data);
        fs::create_dir_all(&folder)
            .map_err(|e| format!("cannot create the Board's folder: {e}"))?;
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let temp = folder.join("board.json.tmp");
        fs::write(&temp, text).map_err(|e| format!("cannot save the Board: {e}"))?;
        fs::rename(&temp, file(data)).map_err(|e| format!("cannot save the Board: {e}"))
    }

    pub fn find(&self, id: &str) -> Option<&Card> {
        self.cards.iter().find(|card| card.id == id)
    }

    /// Posts a card, tidied and cut to the limits.
    pub fn post(&mut self, asked: &NewCard, now: u64) -> Result<&Card, Refusal> {
        let title = tidy(&asked.title, TITLE_MAX, false);
        if title.is_empty() {
            return Err(Refusal::NoTitle);
        }
        let name = tidy(&asked.from.name, TITLE_MAX, false);
        if name.is_empty() {
            return Err(Refusal::NoName);
        }
        let recent = self
            .cards
            .iter()
            .filter(|card| card.from.name == name && now.saturating_sub(card.posted) < HOUR)
            .count();
        if recent >= POSTS_PER_HOUR {
            return Err(Refusal::TooMany);
        }
        let question = asked.lane == Lane::NeedsYou;
        let mut choices: Vec<String> = Vec::new();
        if question {
            for choice in &asked.choices {
                let choice = tidy(choice, CHOICE_MAX, false);
                if !choice.is_empty() && !choices.contains(&choice) && choices.len() < CHOICES_MAX {
                    choices.push(choice);
                }
            }
        }
        self.next += 1;
        self.cards.push(Card {
            id: format!("c{}", self.next),
            lane: asked.lane,
            from: Poster {
                name,
                kind: asked.from.kind,
            },
            title,
            text: tidy(&asked.text, TEXT_MAX, true),
            choices,
            posted: now,
            ends: asked
                .wait_secs
                .filter(|_| question)
                .map(|secs| now.saturating_add(secs)),
            closed: None,
            read: false,
        });
        Ok(self.cards.last().expect("just pushed"))
    }

    /// Answers an open question. With choices, the answer must be one of
    /// them (case ignored; the card's own spelling is kept).
    pub fn answer(&mut self, id: &str, by: &str, answer: &str, now: u64) -> Result<&Card, Refusal> {
        let card = self
            .cards
            .iter_mut()
            .find(|card| card.id == id)
            .ok_or(Refusal::Unknown)?;
        if !card.open() {
            return Err(Refusal::NotOpen);
        }
        let answer = tidy(answer, TEXT_MAX, true);
        if answer.is_empty() {
            return Err(Refusal::Empty);
        }
        let answer = if card.choices.is_empty() {
            answer
        } else {
            card.choices
                .iter()
                .find(|choice| choice.eq_ignore_ascii_case(&answer))
                .cloned()
                .ok_or(Refusal::NotAChoice)?
        };
        let by = tidy(by, TITLE_MAX, false);
        card.closed = Some(Closed {
            at: now,
            by: (!by.is_empty()).then_some(by),
            answer: Some(answer),
        });
        Ok(card)
    }

    /// Marks news as seen; false for no such card.
    pub fn mark_read(&mut self, id: &str) -> bool {
        match self.cards.iter_mut().find(|card| card.id == id) {
            Some(card) => {
                card.read = true;
                true
            }
            None => false,
        }
    }

    /// Closes questions whose wait has ended and forgets what is spent.
    /// True when anything changed.
    pub fn tick(&mut self, now: u64) -> bool {
        let mut changed = false;
        for card in &mut self.cards {
            if card.open() && card.ends.is_some_and(|ends| now >= ends) {
                card.closed = Some(Closed {
                    at: now,
                    by: None,
                    answer: None,
                });
                changed = true;
            }
        }
        let before = self.cards.len();
        self.cards.retain(|card| !card.spent(now));
        changed || self.cards.len() != before
    }

    /// Open questions, oldest first.
    pub fn needs_you(&self) -> Vec<&Card> {
        let mut cards: Vec<&Card> = self.cards.iter().filter(|card| card.open()).collect();
        cards.sort_by_key(|card| card.posted);
        cards
    }

    /// News not yet seen, newest first.
    pub fn no_rush(&self) -> Vec<&Card> {
        let mut cards: Vec<&Card> = self
            .cards
            .iter()
            .filter(|card| card.lane == Lane::NoRush && !card.read)
            .collect();
        cards.sort_by_key(|card| std::cmp::Reverse(card.posted));
        cards
    }

    /// Every card, newest first.
    pub fn feed(&self) -> Vec<&Card> {
        let mut cards: Vec<&Card> = self.cards.iter().collect();
        cards.sort_by_key(|card| std::cmp::Reverse(card.posted));
        cards
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poster(name: &str) -> Poster {
        Poster {
            name: name.to_owned(),
            kind: Kind::Agent,
        }
    }

    fn ask(title: &str, choices: &[&str], wait: Option<u64>) -> NewCard {
        NewCard {
            lane: Lane::NeedsYou,
            from: poster("Contoso agent"),
            title: title.to_owned(),
            text: String::new(),
            choices: choices.iter().map(|c| (*c).to_owned()).collect(),
            wait_secs: wait,
        }
    }

    fn tell(from: &str, title: &str) -> NewCard {
        NewCard {
            lane: Lane::NoRush,
            from: poster(from),
            title: title.to_owned(),
            text: String::new(),
            choices: vec!["ignored".to_owned()],
            wait_secs: Some(10),
        }
    }

    #[test]
    fn a_post_is_tidied_and_cut() {
        let mut store = Store::default();
        let mut asked = ask(
            "  Delete   the\nbuild folder?  ",
            &["Allow", " allow ", "", "Deny"],
            None,
        );
        asked.text = format!("{}\nend", "x".repeat(TEXT_MAX));
        let card = store.post(&asked, 100).unwrap();
        assert_eq!(card.id, "c1");
        assert_eq!(card.title, "Delete the build folder?");
        assert_eq!(card.choices, ["Allow", "allow", "Deny"]);
        assert_eq!(card.text.chars().count(), TEXT_MAX);
        assert_eq!(card.ends, None);

        let news = store.post(&tell("Backup", "Backup done"), 100).unwrap();
        assert_eq!(news.id, "c2");
        assert!(news.choices.is_empty() && news.ends.is_none());
    }

    #[test]
    fn a_post_needs_a_title_and_a_name() {
        let mut store = Store::default();
        assert_eq!(
            store.post(&ask("  ", &[], None), 1).unwrap_err(),
            Refusal::NoTitle
        );
        assert_eq!(
            store.post(&tell(" ", "Hi"), 1).unwrap_err(),
            Refusal::NoName
        );
        assert!(store.cards.is_empty());
    }

    #[test]
    fn a_poster_is_limited_per_hour() {
        let mut store = Store::default();
        for _ in 0..POSTS_PER_HOUR {
            store.post(&tell("Printer", "Low on toner"), 1_000).unwrap();
        }
        assert_eq!(
            store
                .post(&tell("Printer", "Low on toner"), 1_000)
                .unwrap_err(),
            Refusal::TooMany
        );
        store.post(&tell("Backup", "Done"), 1_000).unwrap();
        store
            .post(&tell("Printer", "Low on toner"), 1_000 + HOUR)
            .unwrap();
    }

    #[test]
    fn a_question_takes_one_of_its_choices() {
        let mut store = Store::default();
        let id = store
            .post(&ask("Deploy?", &["Yes", "No"], None), 1)
            .unwrap()
            .id
            .clone();
        assert_eq!(
            store.answer(&id, "Owner", "maybe", 2).unwrap_err(),
            Refusal::NotAChoice
        );
        assert_eq!(
            store.answer(&id, "Owner", " ", 2).unwrap_err(),
            Refusal::Empty
        );
        let card = store.answer(&id, " Owner ", "yes", 3).unwrap();
        assert_eq!(
            card.closed,
            Some(Closed {
                at: 3,
                by: Some("Owner".into()),
                answer: Some("Yes".into())
            })
        );
        assert_eq!(
            store.answer(&id, "Owner", "No", 4).unwrap_err(),
            Refusal::NotOpen
        );
        assert_eq!(
            store.answer("c99", "Owner", "No", 4).unwrap_err(),
            Refusal::Unknown
        );

        let free = store
            .post(&ask("Which name?", &[], None), 5)
            .unwrap()
            .id
            .clone();
        assert_eq!(
            store
                .answer(&free, "", "Contoso Notes", 6)
                .unwrap()
                .closed
                .as_ref()
                .unwrap()
                .answer
                .as_deref(),
            Some("Contoso Notes")
        );
        let news = store.post(&tell("Backup", "Done"), 7).unwrap().id.clone();
        assert_eq!(
            store.answer(&news, "Owner", "ok", 8).unwrap_err(),
            Refusal::NotOpen
        );
    }

    #[test]
    fn an_unanswered_question_ends() {
        let mut store = Store::default();
        let id = store
            .post(&ask("Allow?", &["Allow", "Deny"], Some(60)), 100)
            .unwrap()
            .id
            .clone();
        assert!(!store.tick(159));
        assert!(store.tick(160));
        let card = store.find(&id).unwrap();
        assert_eq!(
            card.closed,
            Some(Closed {
                at: 160,
                by: None,
                answer: None
            })
        );
        assert!(store.needs_you().is_empty());
    }

    #[test]
    fn the_lanes_sort_and_spent_cards_go() {
        let mut store = Store::default();
        let old = store
            .post(&ask("First?", &[], None), 10)
            .unwrap()
            .id
            .clone();
        store.post(&ask("Second?", &[], None), 20).unwrap();
        let seen = store
            .post(&tell("Backup", "Old news"), 30)
            .unwrap()
            .id
            .clone();
        store.post(&tell("Backup", "New news"), 40).unwrap();

        let titles = |cards: Vec<&Card>| cards.iter().map(|c| c.title.clone()).collect::<Vec<_>>();
        assert_eq!(titles(store.needs_you()), ["First?", "Second?"]);
        assert!(store.mark_read(&seen));
        assert!(!store.mark_read("c99"));
        assert_eq!(titles(store.no_rush()), ["New news"]);
        assert_eq!(
            titles(store.feed()),
            ["New news", "Old news", "Second?", "First?"]
        );

        // Read news goes 30 days after it was posted; a question 30 days after it closed.
        store.answer(&old, "Owner", "Go", 50).unwrap();
        assert!(!store.tick(30 + KEEP_SECS));
        assert!(store.tick(31 + KEEP_SECS));
        assert_eq!(titles(store.feed()), ["New news", "Second?", "First?"]);
        assert!(!store.tick(50 + KEEP_SECS));
        assert!(store.tick(51 + KEEP_SECS));
        assert_eq!(titles(store.feed()), ["New news", "Second?"]);
    }

    #[test]
    fn the_store_keeps_its_cards() {
        let data = std::env::temp_dir().join(format!("board-test-{}", std::process::id()));
        let mut store = Store::default();
        store
            .post(&ask("Deploy?", &["Yes", "No"], Some(5)), 1)
            .unwrap();
        store.save(&data).unwrap();
        let loaded = Store::load(&data);
        assert_eq!(loaded, store);
        fs::remove_dir_all(&data).unwrap();
        assert_eq!(Store::load(&data), Store::default());
    }
}
