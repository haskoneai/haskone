//! Files attached to a question to hask. A text file goes into the question
//! itself, under its name, in the form the AI router's dashboard uses, so
//! that a chat reads the same in both; a picture goes beside it. The text of
//! a PDF is read by the command line (`<cli> pdf-text`) in a process of its
//! own: a file that breaks the reader, or keeps it busy, ends only that.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The most files one question takes, and the sizes the dashboard holds to.
pub const MOST_FILES: usize = 5;
/// Of text in one question, in bytes.
pub const MOST_TEXT: usize = 512_000;
/// Of one picture after it was made smaller, and of all in one question.
pub const MOST_PICTURE: usize = 1_200_000;
pub const MOST_PICTURES: usize = 3_000_000;
/// The longest side a picture is sent with.
pub const SIDE: u32 = 1024;
/// Of a PDF as it is on the disk.
pub const MOST_PDF: usize = 20_000_000;

/// The command that reads a PDF from its input (`haskone-dev pdf-text`).
pub const PDF_COMMAND: &str = "pdf-text";
/// Stands before the text in its output: the reader may print on its own.
pub const PDF_MARK: &str = "\u{1}haskone pdf text\u{1}";
/// Its exit codes when there is no text to give.
pub const PDF_LOCKED: i32 = 3;
pub const PDF_EMPTY: i32 = 4;
const PDF_WAIT: Duration = Duration::from_secs(25);

/// What the code block of a file is called, by the name's ending.
fn language(name: &str) -> &'static str {
    let ending = name.rsplit_once('.').map_or("", |(_, e)| e);
    match ending.to_ascii_lowercase().as_str() {
        "md" | "markdown" => "markdown",
        "json" => "json",
        "csv" => "csv",
        "tsv" => "tsv",
        _ => "text",
    }
}

/// The longest run of backticks.
fn ticks(text: &str) -> usize {
    let (mut most, mut run) = (0, 0);
    for c in text.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        most = most.max(run);
    }
    most
}

fn block(name: &str, text: &str) -> String {
    let fence = "`".repeat(3.max(ticks(text) + 1));
    format!(
        "{name}:\n{fence}{}\n{}\n{fence}",
        language(name),
        text.trim_end()
    )
}

/// The question with the text files (name and text) in it.
pub fn with_files<'a>(typed: &str, files: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    let typed = Some(typed.trim().to_owned()).filter(|t| !t.is_empty());
    let blocks = files.into_iter().map(|(name, text)| block(name, text));
    typed
        .into_iter()
        .chain(blocks)
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The reverse of [`with_files`]: what was typed, and the files' names.
pub fn apart(question: &str) -> (&str, Vec<&str>) {
    let mut left = question;
    let mut names = Vec::new();
    while let Some((before, name)) = last_file(left) {
        names.push(name);
        left = before;
    }
    names.reverse();
    (left, names)
}

/// The file at the end of `text`, and what stands before it.
fn last_file(text: &str) -> Option<(&str, &str)> {
    let (body, fence) = text.rsplit_once('\n')?;
    if fence.len() < 3 || fence.bytes().any(|b| b != b'`') {
        return None;
    }
    // No line of the file has as many backticks: the first above opens it.
    let at = body.rfind(&format!("\n{fence}"))?;
    let opens = body[at + 1..].lines().next()?;
    let (before, title) = body[..at].rsplit_once("\n\n").unwrap_or(("", &body[..at]));
    let name = title.strip_suffix(':')?;
    let named = !name.is_empty() && !name.contains('\n') && name.contains('.');
    (named && opens.strip_prefix(fence) == Some(language(name))).then_some((before, name))
}

/// Why a PDF gives no text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoText {
    /// Larger than [`MOST_PDF`].
    Large,
    /// It asks for a password.
    Locked,
    /// Its pages are pictures, as of a scanned paper.
    Empty,
    /// More than [`MOST_TEXT`] of text.
    Long,
    Unreadable,
}

/// The text of `pdf`, read by the command line `cli`.
pub fn pdf_text(cli: &Path, pdf: Vec<u8>) -> Result<String, NoText> {
    if pdf.len() > MOST_PDF {
        return Err(NoText::Large);
    }
    let mut command = Command::new(cli);
    command
        .arg(PDF_COMMAND)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().map_err(|_| NoText::Unreadable)?;
    let (Some(mut to), Some(from)) = (child.stdin.take(), child.stdout.take()) else {
        let _ = child.kill();
        return Err(NoText::Unreadable);
    };
    // Both ends at once, so that neither waits for the other; they end with
    // the process.
    let writer = std::thread::spawn(move || to.write_all(&pdf));
    let reader = std::thread::spawn(move || {
        let mut out = Vec::new();
        let most = (MOST_TEXT * 4) as u64;
        let _ = from.take(most).read_to_end(&mut out);
        out
    });
    let since = Instant::now();
    let code = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.code(),
            Ok(None) if since.elapsed() < PDF_WAIT => {
                std::thread::sleep(Duration::from_millis(20));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let _ = writer.join();
    let out = reader.join().unwrap_or_default();
    match code {
        Some(0) => {}
        Some(PDF_LOCKED) => return Err(NoText::Locked),
        Some(PDF_EMPTY) => return Err(NoText::Empty),
        _ => return Err(NoText::Unreadable),
    }
    let out = String::from_utf8_lossy(&out);
    let (_, text) = out.rsplit_once(PDF_MARK).ok_or(NoText::Unreadable)?;
    if text.len() > MOST_TEXT {
        return Err(NoText::Long);
    }
    Ok(text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{NoText, apart, pdf_text, with_files};

    #[test]
    fn files_go_into_the_question_and_come_apart_again() {
        // As the dashboard writes it (`Lu` and `Ru` in its chat page).
        let whole = with_files(" Why? ", [("error.log", "one\ntwo\n\n"), ("a.json", "{}")]);
        assert_eq!(
            whole,
            "Why?\n\nerror.log:\n```text\none\ntwo\n```\n\na.json:\n```json\n{}\n```"
        );
        assert_eq!(apart(&whole), ("Why?", vec!["error.log", "a.json"]));
        let alone = with_files("", [("My notes.MD", "# Tea")]);
        assert_eq!(apart(&alone), ("", vec!["My notes.MD"]));
    }

    #[test]
    fn a_file_with_code_blocks_stays_whole() {
        let inner = with_files("x", [("in.txt", "text")]);
        let whole = with_files("Read", [("guide.md", format!("{inner}\n\nmore").as_str())]);
        assert!(whole.contains("\n````markdown\n") && whole.ends_with("\n````"));
        assert_eq!(apart(&whole), ("Read", vec!["guide.md"]));
    }

    #[test]
    fn typed_code_is_no_file() {
        for typed in [
            "Here:\n```sql\nselect 1\n```",
            "query.sql:\n```sql\nselect 1\n```",
            "Fix this\n\n```\nx\n```",
            "```",
            "",
            "A\n```",
        ] {
            assert_eq!(apart(typed), (typed, vec![]), "{typed}");
        }
    }

    #[test]
    fn no_reader_gives_no_text() {
        let none = std::path::Path::new("no-such-program");
        assert_eq!(pdf_text(none, vec![1]), Err(NoText::Unreadable));
        let large = vec![0; super::MOST_PDF + 1];
        assert_eq!(pdf_text(none, large), Err(NoText::Large));
    }
}
