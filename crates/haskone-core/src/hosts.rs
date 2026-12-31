//! The block of hosts-file lines haskone manages. Everything outside the
//! block is kept exactly as it is; the block lists only names that point at
//! this machine (127.0.0.1 and ::1), so an elevated process that writes it
//! can never redirect another name.

/// The line that opens the managed block.
pub fn begin_marker(owner: &str) -> String {
    format!("# BEGIN {owner} sites (managed automatically; edits inside this block are replaced)")
}

pub fn end_marker(owner: &str) -> String {
    format!("# END {owner} sites")
}

/// The names the product had before: their blocks are taken out when the
/// file is next written, as the current name's block takes their place.
const EARLIER_OWNERS: [&str; 1] = ["Yankhara"];

/// The names in the managed block.
pub fn listed(text: &str, owner: &str) -> Vec<String> {
    let begin = begin_marker(owner);
    let end = end_marker(owner);
    let mut inside = false;
    let mut names = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line == begin {
            inside = true;
        } else if line == end {
            inside = false;
        } else if inside
            && let Some(name) = line.split_whitespace().nth(1)
            && !names.iter().any(|n| n == name)
        {
            names.push(name.to_owned());
        }
    }
    names
}

/// Whether `name` may go in the block: a plain host name under a local
/// domain a stack can use (`crate::sites::valid_domain`: a reserved one or
/// a custom one no public website can have).
pub fn allowed(name: &str) -> bool {
    let Some((label, domain)) = name.split_once('.') else {
        return false;
    };
    crate::sites::valid_domain(domain)
        && !label.is_empty()
        && label.len() <= 63
        && label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !label.starts_with('-')
        && !label.ends_with('-')
}

/// The hosts file with the managed block replaced by one listing `names`.
/// Names that are not [`allowed`] are left out. With no names the block goes.
///
/// A file whose block already lists exactly these names comes back as it is,
/// wherever the block stands: other programs add lines after it (AVG does so
/// at every start), and the names work all the same.
pub fn apply(text: &str, owner: &str, names: &[String]) -> String {
    let begin = begin_marker(owner);
    let end = end_marker(owner);
    // This owner's block, and those written under the product's earlier names.
    let owners: Vec<&str> = std::iter::once(owner)
        .chain(EARLIER_OWNERS.into_iter().filter(|o| *o != owner))
        .collect();
    let begins: Vec<String> = owners.iter().map(|o| begin_marker(o)).collect();
    let ends: Vec<String> = owners.iter().map(|o| end_marker(o)).collect();
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut names: Vec<&String> = names.iter().filter(|n| allowed(n)).collect();
    names.sort();
    names.dedup();
    let lines: Vec<String> = names
        .iter()
        .flat_map(|name| [format!("127.0.0.1 {name}"), format!("::1 {name}")])
        .collect();
    let mut kept: Vec<&str> = Vec::new();
    // The lines of the blocks, and which owners' blocks they are.
    let mut listed: Vec<&str> = Vec::new();
    let mut found: Vec<&str> = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if begins.iter().any(|b| b == trimmed) {
            inside = true;
            found.push(trimmed);
        } else if ends.iter().any(|e| e == trimmed) {
            inside = false;
        } else if inside {
            listed.push(trimmed);
        } else {
            kept.push(line);
        }
    }
    if found == [begin.as_str()] && !inside && !lines.is_empty() && listed == lines {
        return text.to_owned();
    }
    while kept.last().is_some_and(|l| l.trim().is_empty()) {
        kept.pop();
    }
    let mut out = kept.join(newline);
    if !lines.is_empty() {
        if !out.is_empty() {
            out.push_str(newline);
            out.push_str(newline);
        }
        out.push_str(&begin);
        out.push_str(newline);
        for line in lines {
            out.push_str(&line);
            out.push_str(newline);
        }
        out.push_str(&end);
    }
    out.push_str(newline);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SYSTEM: &str = "# Copyright (c) 1993-2009 Microsoft Corp.\r\n#\r\n127.0.0.1 laragon.test #laragon magic!\r\n";

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn adds_a_block_and_keeps_everything_else() {
        let text = apply(SYSTEM, "haskone", &names(&["hello.test", "shop.test"]));
        assert!(text.starts_with(SYSTEM.trim_end()));
        assert!(text.contains("127.0.0.1 hello.test\r\n::1 hello.test\r\n"));
        assert!(text.contains("127.0.0.1 laragon.test #laragon magic!"));
        assert_eq!(listed(&text, "haskone"), ["hello.test", "shop.test"]);
    }

    #[test]
    fn replaces_the_block_and_removes_it_when_empty() {
        let once = apply(SYSTEM, "haskone", &names(&["hello.test"]));
        let twice = apply(&once, "haskone", &names(&["shop.test"]));
        assert_eq!(listed(&twice, "haskone"), ["shop.test"]);
        let gone = apply(&twice, "haskone", &[]);
        assert_eq!(gone, SYSTEM);
        // Applying the same names again changes nothing.
        assert_eq!(apply(&twice, "haskone", &names(&["shop.test"])), twice);
    }

    #[test]
    fn only_test_names_get_in() {
        let text = apply(
            "",
            "haskone",
            &names(&[
                "github.com",
                "evil.test 1.2.3.4",
                "a.b.test",
                "ok.test",
                "ok.internal",
                "ok.home.arpa",
                "home.arpa",
                "x.local",
                "xtest",
                "ok.hask",
                "x.dev",
                "x.acme.com",
            ]),
        );
        assert_eq!(
            listed(&text, "haskone"),
            [
                "a.b.test",
                "ok.hask",
                "ok.home.arpa",
                "ok.internal",
                "ok.test"
            ]
        );
        assert!(!text.contains("github"));
    }

    #[test]
    fn lines_added_after_the_block_leave_it_as_it_is() {
        let ours = names(&["shop.test"]);
        let later = apply(SYSTEM, "haskone", &ours) + "\r\n127.0.0.1 helper.internal # added";
        assert_eq!(apply(&later, "haskone", &ours), later);
        // A new name still gets in, and the other program's line stays.
        let more = apply(&later, "haskone", &names(&["new.test", "shop.test"]));
        assert_eq!(listed(&more, "haskone"), ["new.test", "shop.test"]);
        assert!(more.contains("helper.internal # added"));
        // A second block, or one cut off, is put right.
        let double = later.clone() + "\r\n" + &apply("", "haskone", &ours);
        assert_eq!(apply(&double, "haskone", &ours).matches("BEGIN").count(), 1);
        let cut = later.replace("# END haskone sites", "");
        assert_ne!(apply(&cut, "haskone", &ours), cut);
    }

    #[test]
    fn leaves_other_owners_blocks_alone() {
        let other = apply(SYSTEM, "Other", &names(&["x.test"]));
        let both = apply(&other, "haskone", &names(&["y.test"]));
        assert_eq!(listed(&both, "Other"), ["x.test"]);
        assert_eq!(listed(&both, "haskone"), ["y.test"]);
    }

    #[test]
    fn the_block_under_an_earlier_name_gives_way() {
        let before = apply(SYSTEM, EARLIER_OWNERS[0], &names(&["old.test"]));
        let after = apply(&before, "haskone", &names(&["new.test"]));
        assert!(listed(&after, EARLIER_OWNERS[0]).is_empty());
        assert!(!after.contains("BEGIN Yankhara"));
        assert_eq!(listed(&after, "haskone"), ["new.test"]);
        assert!(after.starts_with("# Copyright"));
    }
}
