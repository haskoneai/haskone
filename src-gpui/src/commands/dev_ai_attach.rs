//! Files for a question to hask (`dev_ai_router`'s conversation): text and
//! PDFs as text, pictures made smaller and written anew, so that what a
//! camera or a phone put into them (the place, the device) is not sent.
//! Neither names nor contents go into the logs.

use std::io::Read;
use std::path::Path;
use std::sync::Arc;

use argus_core::tr;
use haskone_core::ai_chats::data_url;
use haskone_core::attached::{self, NoText};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};

/// The largest picture file read, and its longest side.
const MOST_FILE: u64 = 40_000_000;
const MOST_SIDE: u32 = 16_000;
/// The picture as the page shows it.
const SHOWN: u32 = 240;

pub(super) enum Attached {
    Text {
        name: String,
        text: String,
    },
    Picture {
        name: String,
        /// As the model gets it, and small for the page.
        whole: Arc<str>,
        shown: String,
    },
}

impl Attached {
    pub(super) fn name(&self) -> &str {
        match self {
            Self::Text { name, .. } | Self::Picture { name, .. } => name,
        }
    }
}

/// Reads the file at `path`.
pub(super) fn read(path: &Path) -> Result<Attached, String> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let failed = |_| tr!("stack.ai.talk.attach.unreadable", name = name);
    let file = std::fs::File::open(path).map_err(failed)?;
    let about = file.metadata().map_err(failed)?;
    if !about.is_file() {
        return Err(tr!("stack.ai.talk.attach.unreadable", name = name));
    }
    if about.len() > MOST_FILE {
        return Err(tr!("stack.ai.talk.attach.large", name = name));
    }
    let mut bytes = Vec::new();
    file.take(MOST_FILE)
        .read_to_end(&mut bytes)
        .map_err(failed)?;
    of(name, bytes)
}

/// What `bytes` are is read from them, not from the name.
pub(super) fn of(name: String, bytes: Vec<u8>) -> Result<Attached, String> {
    if bytes.starts_with(b"%PDF-") {
        let text = crate::dev_cli::cli()
            .ok_or(NoText::Unreadable)
            .and_then(|cli| attached::pdf_text(&cli, bytes));
        return match text {
            Ok(text) => Ok(Attached::Text { name, text }),
            Err(why) => Err(match why {
                NoText::Large => tr!("stack.ai.talk.attach.large", name = name),
                NoText::Locked => tr!("stack.ai.talk.attach.locked", name = name),
                NoText::Empty => tr!("stack.ai.talk.attach.scanned", name = name),
                NoText::Long => tr!("stack.ai.talk.attach.long", name = name),
                NoText::Unreadable => tr!("stack.ai.talk.attach.unreadable", name = name),
            }),
        };
    }
    if image::guess_format(&bytes).is_ok() {
        let Some((whole, shown)) = picture(&bytes) else {
            return Err(tr!("stack.ai.talk.attach.unreadable", name = name));
        };
        return Ok(Attached::Picture {
            name,
            whole: whole.into(),
            shown,
        });
    }
    if bytes.len() > attached::MOST_TEXT * 2 {
        return Err(tr!("stack.ai.talk.attach.long", name = name));
    }
    let text = text(&bytes).ok_or_else(|| tr!("stack.ai.talk.attach.unsupported", name = name))?;
    if text.len() > attached::MOST_TEXT {
        return Err(tr!("stack.ai.talk.attach.long", name = name));
    }
    Ok(Attached::Text { name, text })
}

/// The text of a file, in the encodings Windows programs write; none when
/// it is something else.
fn text(bytes: &[u8]) -> Option<String> {
    let wide = |order: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes[2..]
            .as_chunks()
            .0
            .iter()
            .map(|pair| order(*pair))
            .collect();
        String::from_utf16_lossy(&units)
    };
    let text = match bytes {
        [0xff, 0xfe, ..] => wide(u16::from_le_bytes),
        [0xfe, 0xff, ..] => wide(u16::from_be_bytes),
        _ if bytes.contains(&0) => return None,
        _ => match std::str::from_utf8(bytes) {
            Ok(text) => text.trim_start_matches('\u{feff}').to_owned(),
            // An older program's file: its letters beyond ASCII may differ.
            Err(_) => bytes.iter().map(|b| *b as char).collect(),
        },
    };
    (!text.contains('\0')).then_some(text)
}

/// The picture as data URLs: for the model, and small for the page.
fn picture(bytes: &[u8]) -> Option<(String, String)> {
    let mut reader = ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MOST_SIDE);
    limits.max_image_height = Some(MOST_SIDE);
    reader.limits(limits);
    let format = reader.format();
    let mut decoder = reader.into_decoder().ok()?;
    let turned = decoder.orientation().ok();
    let mut image = DynamicImage::from_decoder(decoder).ok()?;
    if let Some(turned) = turned {
        image.apply_orientation(turned);
    }
    let image = within(image, attached::SIDE);
    // A photo is smaller as JPEG; anything else keeps its sharp edges.
    let sharp = (format != Some(ImageFormat::Jpeg))
        .then(|| png(&image))
        .flatten()
        .filter(|png| png.len() <= attached::MOST_PICTURE);
    let whole = match sharp {
        Some(png) => data_url("image/png", &png),
        None => [85, 60]
            .into_iter()
            .filter_map(|quality| jpeg(&image, quality))
            .find(|jpeg| jpeg.len() <= attached::MOST_PICTURE)
            .map(|jpeg| data_url("image/jpeg", &jpeg))?,
    };
    Some((whole, shown(image)?))
}

fn shown(image: DynamicImage) -> Option<String> {
    Some(data_url("image/jpeg", &jpeg(&within(image, SHOWN), 80)?))
}

/// The small form of a picture from a saved chat.
pub(super) fn shown_of(url: &str) -> Option<String> {
    use base64::Engine;
    let (_, data) = url.split_once(";base64,")?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data)
        .ok()?;
    shown(image::load_from_memory(&bytes).ok()?)
}

fn within(image: DynamicImage, side: u32) -> DynamicImage {
    if image.width().max(image.height()) <= side {
        return image;
    }
    image.resize(side, side, image::imageops::FilterType::CatmullRom)
}

fn png(image: &DynamicImage) -> Option<Vec<u8>> {
    let mut out = std::io::Cursor::new(Vec::new());
    image.write_to(&mut out, ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

fn jpeg(image: &DynamicImage, quality: u8) -> Option<Vec<u8>> {
    // JPEG has no see-through parts: white stands behind them.
    let mut flat = image.to_rgba8();
    for pixel in flat.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        let over = |c: u8| ((u32::from(c) * u32::from(a) + 255 * (255 - u32::from(a))) / 255) as u8;
        pixel.0 = [over(r), over(g), over(b), 255];
    }
    let flat = DynamicImage::ImageRgba8(flat).to_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality)
        .encode_image(&flat)
        .ok()?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::{Attached, of, png, shown_of, text};
    use image::{DynamicImage, RgbaImage};

    #[test]
    fn text_is_told_from_other_files() {
        assert_eq!(text("\u{feff}Käse".as_bytes()).as_deref(), Some("Käse"));
        assert_eq!(text(b"\xff\xfeT\0e\0a\0").as_deref(), Some("Tea"));
        assert_eq!(text(b"K\xe4se").as_deref(), Some("Käse"));
        assert_eq!(text(b"MZ\x90\0\x03"), None);
        assert!(of("a.exe".into(), b"MZ\x90\0\x03".to_vec()).is_err());
        let long = vec![b'a'; haskone_core::attached::MOST_TEXT + 1];
        assert!(of("a.log".into(), long).is_err());
    }

    #[test]
    fn a_picture_is_made_smaller_whatever_its_name_says() {
        let clear = DynamicImage::ImageRgba8(RgbaImage::new(3000, 1500));
        let told = of("note.txt".into(), png(&clear).unwrap()).unwrap();
        let Attached::Picture { whole, shown, .. } = told else {
            panic!("no picture");
        };
        assert!(whole.starts_with("data:image/png;base64,"));
        let size = |url: &str| {
            use base64::Engine;
            let data = url.split_once(',').unwrap().1;
            let bytes = base64::engine::general_purpose::STANDARD.decode(data);
            let image = image::load_from_memory(&bytes.unwrap()).unwrap();
            (image.width(), image.height(), image.to_rgb8()[(0, 0)].0)
        };
        assert_eq!(size(&whole).0, 1024);
        // Nothing stands where the picture is see-through.
        assert_eq!(size(&shown), (240, 120, [255; 3]));
        assert_eq!(size(&shown_of(&whole).unwrap()).0, 240);
        assert!(of("a.png".into(), b"\x89PNG\r\n\x1a\nbroken".to_vec()).is_err());
    }
}
