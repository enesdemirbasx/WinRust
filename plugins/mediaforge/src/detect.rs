//! Real file type detection: magic bytes and light parser checks on the first 64 KiB of the file, with the
//! extension treated only as the declared side. A file whose content disagrees with its extension is flagged.
//! Pure function `detect_bytes` for tests; `detect` reads the head of a real file.

use crate::formats;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use crate::detect_magic::{magic, starts};
use winforge_common::convert::{Class, class_of_ext};

pub const SNIFF_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SourceKind {
    Image,
    Video,
    Audio,
    Text,
    Document,
    Archive,
    Unknown,
}

impl SourceKind {
    pub fn label(self) -> &'static str {
        match self {
            SourceKind::Image => "image",
            SourceKind::Video => "video",
            SourceKind::Audio => "audio",
            SourceKind::Text => "text",
            SourceKind::Document => "document",
            SourceKind::Archive => "archive",
            SourceKind::Unknown => "unknown",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Detect {
    pub kind: SourceKind,
    /// Conversion class fed to the shared rules (`winforge_common::convert::allowed`).
    pub class: Class,
    /// Canonical format id (`png`, `jpg`, `mp4`, `txt`, `json`, ...).
    pub id: &'static str,
    pub label: &'static str,
    /// What the bytes actually showed ("PNG signature", "UTF-8 text", "extension only", ...).
    pub detail: &'static str,
    /// Set when the extension and the content disagree.
    pub mismatch: Option<String>,
}

fn ext_of(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

/// Read the first `SNIFF_BYTES` of a file (empty head on any error).
pub fn read_head(path: &Path) -> Vec<u8> {
    let mut buf = Vec::new();
    if let Ok(f) = File::open(path) {
        let _ = f.take(SNIFF_BYTES as u64).read_to_end(&mut buf);
    }
    buf
}

/// Detect the type of a file on disk.
pub fn detect(path: &Path) -> Detect {
    detect_bytes(&read_head(path), &ext_of(path))
}

/// The editing kind the engine cares about, based on content rather than the extension.
pub fn real_kind(path: &Path) -> formats::Kind {
    match detect(path).kind {
        SourceKind::Image => formats::Kind::Image,
        SourceKind::Video => formats::Kind::Video,
        SourceKind::Audio => formats::Kind::Audio,
        _ => formats::Kind::Text,
    }
}

/// Text check: returns detail when the bytes are readable text.
fn text_detail(h: &[u8]) -> Option<&'static str> {
    if h.is_empty() {
        return None;
    }
    if starts(h, &[0xFF, 0xFE]) {
        return Some("UTF-16LE text");
    }
    if starts(h, &[0xFE, 0xFF]) {
        return Some("UTF-16BE text");
    }
    let body = if starts(h, b"\xEF\xBB\xBF") { &h[3..] } else { h };
    match std::str::from_utf8(body) {
        Ok(s) => {
            let texty = s.chars().all(|c| c != '\0' && (c >= ' ' || matches!(c, '\t' | '\n' | '\r' | '\x0C' | '\x1B')));
            if texty { Some("UTF-8 text") } else { None }
        }
        Err(e) if e.error_len().is_none() => Some("UTF-8 text"),
        Err(_) => {
            // not UTF-8: accept as legacy single-byte text only when the extension says text and bytes look like text
            let nul = body.contains(&0);
            let ctrl = body.iter().filter(|&&b| b < 0x20 && !matches!(b, b'\t' | b'\n' | b'\r' | 0x0C | 0x1B)).count();
            if !nul && ctrl * 50 <= body.len() { Some("legacy single-byte text") } else { None }
        }
    }
}

fn text_id(h: &[u8], ext: &str) -> (&'static str, &'static str) {
    match ext {
        "md" | "markdown" => return ("md", "Markdown document"),
        "html" | "htm" | "xhtml" => return ("html", "HTML document"),
        "json" => return ("json", "JSON data"),
        "csv" => return ("csv", "CSV table"),
        "tsv" => return ("tsv", "TSV table"),
        "srt" => return ("srt", "SubRip subtitles"),
        "vtt" => return ("vtt", "WebVTT subtitles"),
        _ => {}
    }
    // an unknown or plain extension: recognise markup by its first meaningful characters
    let body = h.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(h);
    let low: String = String::from_utf8_lossy(&body[..body.len().min(512)]).trim_start_matches('\u{FEFF}').trim_start().chars().take(64).collect::<String>().to_ascii_lowercase();
    if low.starts_with("<!doctype html") || low.starts_with("<html") {
        ("html", "HTML document")
    } else if low.starts_with("webvtt") {
        ("vtt", "WebVTT subtitles")
    } else {
        ("txt", "Plain text")
    }
}

fn declared(ext: &str) -> Option<(SourceKind, Class)> {
    let (class, _) = class_of_ext(ext);
    match class {
        Class::Image => Some((SourceKind::Image, class)),
        Class::Video => Some((SourceKind::Video, class)),
        Class::Audio => Some((SourceKind::Audio, class)),
        Class::Text | Class::Markdown | Class::Html | Class::Json | Class::Csv | Class::Tsv | Class::Srt | Class::Vtt => Some((SourceKind::Text, class)),
        Class::Unsupported => match ext {
            "pdf" | "docx" | "doc" | "xlsx" | "xls" | "pptx" | "odt" | "ods" | "odp" | "rtf" => Some((SourceKind::Document, class)),
            "zip" | "7z" | "rar" | "gz" | "tgz" | "tar" | "bz2" | "xz" => Some((SourceKind::Archive, class)),
            _ => None,
        },
    }
}

fn ext_alias_ok(ext: &str, id: &str) -> bool {
    if ext == id {
        return true;
    }
    matches!(
        (id, ext),
        ("jpg", "jpeg" | "jpe" | "jfif")
            | ("tiff", "tif")
            | ("pnm", "pbm" | "pgm" | "ppm")
            | ("heic", "heif")
            | ("ogg", "oga")
            | ("aiff", "aif")
            | ("mid", "midi")
            | ("wma", "asf")
            | ("wmv", "asf")
            | ("mpg", "mpeg" | "vob")
            | ("ts", "mts" | "m2ts")
            | ("m4a", "m4b")
            | ("mp4", "m4v" | "m4a" | "heic")
    )
}

fn class_for(kind: SourceKind, id: &str) -> Class {
    match kind {
        SourceKind::Image => Class::Image,
        SourceKind::Video => Class::Video,
        SourceKind::Audio => Class::Audio,
        SourceKind::Text => class_of_ext(id).0,
        SourceKind::Document | SourceKind::Archive | SourceKind::Unknown => Class::Unsupported,
    }
}

/// Detect from an in-memory head and the file extension (lowercase, no dot).
pub fn detect_bytes(head: &[u8], ext: &str) -> Detect {
    let ext = ext.trim_start_matches('.').to_ascii_lowercase();
    let decl = declared(&ext);
    if let Some((kind, id, label, detail)) = magic(head, &ext) {
        let class = class_for(kind, id);
        let mismatch = match decl {
            Some((dk, _)) if dk != kind => Some(format!("extension .{ext} says {} but content is {}", dk.label(), kind.label())),
            Some((SourceKind::Text, _)) if kind != SourceKind::Text => None,
            Some(_) if kind != SourceKind::Text && !ext_alias_ok(&ext, id) => Some(format!("extension .{ext} but content is {label}")),
            _ => None,
        };
        return Detect { kind, class, id, label, detail, mismatch };
    }
    if decl.is_some_and(|(k, _)| k == SourceKind::Text) || decl.is_none() {
        if let Some(detail) = text_detail(head) {
            let (id, label) = text_id(head, &ext);
            let class = class_for(SourceKind::Text, id);
            let mismatch = match decl {
                Some((SourceKind::Text, _)) => {
                    let (_, did) = class_of_ext(&ext);
                    if did != id && ext != "txt" && ext != "text" { Some(format!("extension .{ext} but content is {label}")) } else { None }
                }
                _ => None,
            };
            return Detect { kind: SourceKind::Text, class, id, label, detail, mismatch };
        }
    }
    if let Some((kind, _class)) = decl {
        if kind != SourceKind::Text {
            // the extension claims an image / video / audio / document, but the bytes are not recognisable as one
            return Detect {
                kind,
                class: Class::Unsupported,
                id: "",
                label: "Unrecognized content",
                detail: "extension only",
                mismatch: Some(format!("extension .{ext} says {} but the content could not be recognized", kind.label())),
            };
        }
    }
    Detect { kind: SourceKind::Unknown, class: Class::Unsupported, id: "", label: "Unknown file type", detail: "no signature", mismatch: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

    #[test]
    fn recognizes_common_signatures() {
        let d = detect_bytes(PNG, "png");
        assert_eq!((d.kind, d.class, d.id), (SourceKind::Image, Class::Image, "png"));
        assert!(d.mismatch.is_none());
        assert_eq!(detect_bytes(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 0x10], "jpg").id, "jpg");
        assert_eq!(detect_bytes(b"GIF89a....", "gif").id, "gif");
        assert_eq!(detect_bytes(b"RIFF\0\0\0\0WEBPVP8 ", "webp").id, "webp");
        assert_eq!(detect_bytes(b"\0\0\0\x18ftypisom\0\0\0\0", "mp4").id, "mp4");
        assert_eq!(detect_bytes(b"\0\0\0\x18ftypisom\0\0\0\0", "mov").id, "mov");
        assert_eq!(detect_bytes(b"\0\0\0\x1cftypavif\0\0\0\0", "avif").id, "avif");
        assert_eq!(detect_bytes(b"\x1aE\xdf\xa3....webm....", "webm").id, "webm");
        assert_eq!(detect_bytes(b"\x1aE\xdf\xa3....matroska", "mkv").id, "mkv");
        assert_eq!(detect_bytes(b"OggS..........vorbis", "ogg").id, "ogg");
        assert_eq!(detect_bytes(b"OggS......theora..", "ogv").id, "ogv");
        assert_eq!(detect_bytes(b"fLaC\0\0\0", "flac").id, "flac");
        assert_eq!(detect_bytes(b"ID3\x04\0", "mp3").id, "mp3");
        assert_eq!(detect_bytes(b"RIFF\0\0\0\0WAVEfmt ", "wav").id, "wav");
        assert_eq!(detect_bytes(b"%PDF-1.7\n", "pdf").kind, SourceKind::Document);
        assert_eq!(detect_bytes(b"%PDF-1.7\n", "pdf").class, Class::Unsupported);
        assert_eq!(detect_bytes(b"PK\x03\x04....", "zip").kind, SourceKind::Archive);
        assert_eq!(detect_bytes(b"PK\x03\x04....", "docx").id, "docx");
    }

    #[test]
    fn text_files_and_mismatch() {
        let d = detect_bytes(b"merhaba dunya\n", "txt");
        assert_eq!((d.kind, d.class, d.id), (SourceKind::Text, Class::Text, "txt"));
        assert!(d.mismatch.is_none());
        let d = detect_bytes(b"{\"a\":1}", "json");
        assert_eq!((d.class, d.id), (Class::Json, "json"));
        let d = detect_bytes(b"a,b\n1,2\n", "csv");
        assert_eq!(d.class, Class::Csv);
        let d = detect_bytes(b"1\n00:00:01,000 --> 00:00:02,000\nhi\n", "srt");
        assert_eq!(d.class, Class::Srt);
        let d = detect_bytes(b"<!DOCTYPE html><html></html>", "unknownext");
        assert_eq!(d.id, "html");
        let d = detect_bytes(b"\xFF\xFEh\0i\0", "txt");
        assert_eq!(d.kind, SourceKind::Text);
        // PNG bytes named .txt: content wins and the mismatch is reported
        let d = detect_bytes(PNG, "txt");
        assert_eq!((d.kind, d.class, d.id), (SourceKind::Image, Class::Image, "png"));
        assert!(d.mismatch.as_deref().unwrap_or("").contains(".txt"));
        // JPEG bytes named .png
        let d = detect_bytes(&[0xFF, 0xD8, 0xFF, 0xE0], "png");
        assert_eq!(d.id, "jpg");
        assert!(d.mismatch.is_some());
        // .jpeg alias is not a mismatch
        assert!(detect_bytes(&[0xFF, 0xD8, 0xFF, 0xE0], "jpeg").mismatch.is_none());
    }

    #[test]
    fn unknown_and_unrecognized() {
        let d = detect_bytes(&[0, 1, 2, 3, 0, 0, 0xFF, 0x00], "bin");
        assert_eq!((d.kind, d.class), (SourceKind::Unknown, Class::Unsupported));
        assert!(formats::find("jpg").is_some());
        let d = detect_bytes(b"", "txt");
        assert_eq!(d.kind, SourceKind::Unknown);
        // claims png, has text: content wins as text? no — text bytes are not an image; extension only is flagged
        let d = detect_bytes(b"just words", "png");
        assert_eq!(d.kind, SourceKind::Image);
        assert_eq!(d.class, Class::Unsupported);
        assert!(d.mismatch.is_some());
    }
}
