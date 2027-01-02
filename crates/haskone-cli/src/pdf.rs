//! `pdf-text`: the text of a PDF, from standard input to standard output,
//! for hask's attachments (`haskone_core::attached::pdf_text`). Not in the
//! help: the app and the sharing gateway run it. Nothing of the file is
//! kept or told anywhere else.

use std::io::{Read, Write};
use std::process::ExitCode;

use haskone_core::attached::{MOST_PDF, MOST_TEXT, PDF_EMPTY, PDF_LOCKED, PDF_MARK};

#[derive(Debug, PartialEq)]
enum NoText {
    Locked,
    Empty,
    Unreadable,
}

fn text(pdf: &[u8]) -> Result<String, NoText> {
    let pages = pdf_extract::extract_text_from_mem_by_pages(pdf).map_err(|e| {
        // The library names no single error for a password.
        let told = format!("{e:?}").to_ascii_lowercase();
        if told.contains("password") || told.contains("decrypt") || told.contains("encrypt") {
            NoText::Locked
        } else {
            NoText::Unreadable
        }
    })?;
    let pages: Vec<String> = pages.iter().map(|page| tidy(page)).collect();
    let text = pages.join("\n\n");
    let text = text.trim();
    if text.is_empty() {
        return Err(NoText::Empty);
    }
    Ok(text.to_owned())
}

/// Without the spaces at the ends of lines and with one empty line at most
/// between two: they only cost tokens.
fn tidy(page: &str) -> String {
    let mut out = String::new();
    let mut empty = true;
    for line in page.lines().map(str::trim_end) {
        if line.is_empty() && empty {
            continue;
        }
        empty = line.is_empty();
        out.push_str(line);
        out.push('\n');
    }
    out.trim_end().to_owned()
}

pub fn run() -> ExitCode {
    // A panic of the reader says nothing useful here, and may quote the file.
    std::panic::set_hook(Box::new(|_| {}));
    let mut pdf = Vec::new();
    let read = std::io::stdin()
        .take(MOST_PDF as u64 + 1)
        .read_to_end(&mut pdf);
    if read.is_err() || pdf.len() > MOST_PDF {
        return ExitCode::FAILURE;
    }
    let text = match text(&pdf) {
        Ok(text) => text,
        Err(NoText::Locked) => return ExitCode::from(PDF_LOCKED as u8),
        Err(NoText::Empty) => return ExitCode::from(PDF_EMPTY as u8),
        Err(NoText::Unreadable) => return ExitCode::FAILURE,
    };
    // A little over the most tells the caller that there is more.
    let end = text.floor_char_boundary(MOST_TEXT + 8);
    let mut out = std::io::stdout().lock();
    let told = out
        .write_all(PDF_MARK.as_bytes())
        .and_then(|()| out.write_all(&text.as_bytes()[..end]))
        .and_then(|()| out.flush());
    if told.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::{NoText, text, tidy};

    /// A PDF of one page that shows `words`.
    fn pdf(words: &str) -> Vec<u8> {
        let draw = if words.is_empty() {
            String::new()
        } else {
            format!("BT /F1 24 Tf 72 700 Td ({words}) Tj ET")
        };
        let objects = [
            "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_owned(),
            format!("<< /Length {} >>\nstream\n{draw}\nendstream", draw.len()),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_owned(),
        ];
        let mut out = "%PDF-1.4\n".to_owned();
        let mut places = Vec::new();
        for (at, object) in objects.iter().enumerate() {
            places.push(out.len());
            out.push_str(&format!("{} 0 obj\n{object}\nendobj\n", at + 1));
        }
        let table = out.len();
        out.push_str("xref\n0 6\n0000000000 65535 f \n");
        for place in places {
            out.push_str(&format!("{place:010} 00000 n \n"));
        }
        out.push_str(&format!(
            "trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n"
        ));
        out.into_bytes()
    }

    #[test]
    fn a_pdf_gives_its_words() {
        let told = text(&pdf("Invoice 42 for Contoso")).unwrap();
        assert_eq!(told, "Invoice 42 for Contoso");
    }

    #[test]
    fn a_page_without_words_and_a_broken_file_say_so() {
        assert_eq!(text(&pdf("")), Err(NoText::Empty));
        assert_eq!(text(b"%PDF-1.4\nbroken"), Err(NoText::Unreadable));
    }

    #[test]
    fn a_page_is_tidied() {
        assert_eq!(tidy("\n\n a  \n\n\n\nb\n\n"), " a\n\nb");
    }
}
