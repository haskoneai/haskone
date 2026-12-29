//! The order and the search of the grouped tables on the Localhost and
//! Intelligence pages: each group keeps its place, its rows are filtered by
//! the title bar's search and sorted by the column picked.

use crate::section_search;

/// What a cell sorts by.
#[derive(Clone, Debug, PartialEq)]
pub enum Key {
    Text(String),
    Number(f64),
    /// Nothing to compare (a project has no CPU of its own): always last.
    None,
}

/// A row as sorting and searching need it: a key per column, and the words
/// the search finds it by.
#[derive(Clone, Debug, Default)]
pub struct Line {
    pub keys: Vec<Key>,
    pub terms: Vec<String>,
}

/// The column sorted by, and whether from its highest.
pub type Sort = Option<(usize, bool)>;

/// The sort after a press on `column`'s header: figures from the highest
/// first and text from A, then the other way, then the rows' own order.
pub fn pressed(sort: Sort, column: usize, figures: bool) -> Sort {
    match sort {
        Some((at, descending)) if at == column => {
            (descending == figures).then_some((column, !descending))
        }
        _ => Some((column, figures)),
    }
}

/// The places of the rows of group `title` to show, in order.
pub fn order(title: &str, lines: &[Line], tokens: &[String], sort: Sort) -> Vec<usize> {
    let mut shown: Vec<usize> = (0..lines.len())
        .filter(|&at| section_search::card_matches(tokens, title, &lines[at].terms))
        .collect();
    let Some((column, descending)) = sort else {
        return shown;
    };
    let key = |at: usize| lines[at].keys.get(column).unwrap_or(&Key::None);
    shown.sort_by(|&a, &b| {
        use std::cmp::Ordering;
        let found = match (key(a), key(b)) {
            (Key::None, Key::None) => return Ordering::Equal,
            (Key::None, _) => return Ordering::Greater,
            (_, Key::None) => return Ordering::Less,
            (Key::Number(a), Key::Number(b)) => a.total_cmp(b),
            (Key::Text(a), Key::Text(b)) => a.to_lowercase().cmp(&b.to_lowercase()),
            (Key::Number(_), Key::Text(_)) => Ordering::Less,
            (Key::Text(_), Key::Number(_)) => Ordering::Greater,
        };
        if descending { found.reverse() } else { found }
    });
    shown
}

/// The row an arrow key goes to from `selected`: its neighbour, or the first
/// row (the last, going up) with none selected. It stops at either end.
pub fn step<'a>(rows: &'a [String], selected: Option<&str>, down: bool) -> Option<&'a String> {
    let at = selected.and_then(|key| rows.iter().position(|row| row == key));
    match (at, down) {
        (Some(at), true) => rows.get(at + 1).or(rows.last()),
        (Some(at), false) => rows.get(at.saturating_sub(1)),
        (None, true) => rows.first(),
        (None, false) => rows.last(),
    }
}

#[cfg(test)]
mod tests {
    use super::{Key, Line, order, pressed, step};

    fn line(name: &str, figure: Option<f64>) -> Line {
        Line {
            keys: vec![
                Key::Text(name.into()),
                figure.map_or(Key::None, Key::Number),
            ],
            terms: vec![name.into()],
        }
    }

    #[test]
    fn rows_sort_by_the_column_and_those_without_a_figure_stay_last() {
        let lines = [
            line("php", Some(2.)),
            line("Apache", None),
            line("mariadb", Some(9.)),
        ];
        assert_eq!(order("Servers", &lines, &[], None), [0, 1, 2]);
        assert_eq!(order("Servers", &lines, &[], Some((0, false))), [1, 2, 0]);
        assert_eq!(order("Servers", &lines, &[], Some((1, true))), [2, 0, 1]);
        assert_eq!(order("Servers", &lines, &[], Some((1, false))), [0, 2, 1]);
        assert_eq!(
            order("Servers", &lines, &[], Some((7, false))),
            [0, 1, 2],
            "a column the table does not have changes nothing"
        );
    }

    #[test]
    fn the_search_keeps_matching_rows_or_a_whole_group_by_its_title() {
        let lines = [line("php", Some(2.)), line("apache", None)];
        assert_eq!(order("Servers", &lines, &["apa".into()], None), [1]);
        assert_eq!(order("Servers", &lines, &["serv".into()], None), [0, 1]);
        assert!(order("Servers", &lines, &["none".into()], None).is_empty());
    }

    #[test]
    fn a_header_goes_through_both_directions_and_back() {
        let first = pressed(None, 1, true);
        assert_eq!(first, Some((1, true)));
        let second = pressed(first, 1, true);
        assert_eq!(second, Some((1, false)));
        assert_eq!(pressed(second, 1, true), None);
        assert_eq!(pressed(second, 0, false), Some((0, false)));
        assert_eq!(pressed(Some((0, false)), 0, false), Some((0, true)));
        assert_eq!(pressed(Some((0, true)), 0, false), None);
    }

    #[test]
    fn arrows_walk_the_rows_and_stop_at_the_ends() {
        let rows = ["a".to_owned(), "b".to_owned()];
        let at = |selected, down| step(&rows, selected, down).map(String::as_str);
        assert_eq!(at(None, true), Some("a"));
        assert_eq!(at(None, false), Some("b"));
        assert_eq!(at(Some("a"), true), Some("b"));
        assert_eq!(at(Some("b"), true), Some("b"));
        assert_eq!(at(Some("a"), false), Some("a"));
        assert_eq!(at(Some("gone"), true), Some("a"));
        assert_eq!(step(&[], None, true), None);
    }
}
