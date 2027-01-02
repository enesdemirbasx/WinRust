//! Target-format list of the Convert tab: the formats compatible with every file in the list (or every selected
//! file), in registry order, plus the sensible default target for the first file's detected type.

use crate::compat;
use crate::detect::Detect;
use crate::formats::{self, Format};
use winforge_common::convert::Class;

/// Formats allowed for every detected file in `dets`. Empty when any file has no allowed conversion.
pub fn candidates(dets: &[Detect]) -> Vec<&'static Format> {
    if dets.is_empty() {
        return Vec::new();
    }
    formats::FORMATS.iter().filter(|f| dets.iter().all(|d| compat::allows(d, f))).collect()
}

fn prefs(class: Class) -> &'static [&'static str] {
    match class {
        Class::Image => &["png", "jpg", "webp"],
        Class::Video => &["mp4", "mkv", "webm"],
        Class::Audio => &["mp3", "wav", "flac"],
        Class::Text => &["md", "html"],
        Class::Markdown => &["html"],
        Class::Html => &["txt"],
        Class::Json => &["csv"],
        Class::Csv | Class::Tsv => &["json"],
        Class::Srt => &["vtt"],
        Class::Vtt => &["srt"],
        Class::Unsupported => &[],
    }
}

/// Default target for the first file: the first preferred format still on offer, else the first candidate.
pub fn default_target(dets: &[Detect]) -> Option<&'static Format> {
    let first = dets.first()?;
    let cands = candidates(dets);
    for want in prefs(first.class) {
        if let Some(f) = cands.iter().find(|f| f.id == *want) {
            return Some(*f);
        }
    }
    cands.first().copied()
}

/// Row label in the target combo box.
pub fn combo_label(f: &Format) -> String {
    format!("{} — {} [{}]", f.id, f.label, f.kind.label())
}

/// One-line status under the list: what the first file really is, why nothing can be picked, and any mismatch.
pub fn status_line(name: &str, dets: &[Detect], usable: bool) -> String {
    use crate::m;
    let Some(first) = dets.first() else { return String::new() };
    let mut s = format!("{name}: {}", first.label);
    if !usable {
        s += &format!(" — {}", m!("этот тип не поддерживается", "conversion is not supported for this file type", tr: "bu dosya türü dönüştürülemiyor", tw: "不支援轉換此檔案類型"));
    } else if dets.len() > 1 {
        s += &format!(" (+{})", dets.len() - 1);
    }
    if let Some(mm) = &first.mismatch {
        s += &format!(" — {mm}");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detect::detect_bytes;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
    const JPG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0, 0x10];

    fn ids(dets: &[Detect]) -> Vec<&'static str> {
        candidates(dets).iter().map(|f| f.id).collect()
    }

    #[test]
    fn mixed_types_shrink_the_list() {
        let png = detect_bytes(PNG, "png");
        let txt = detect_bytes(b"hello\n", "txt");
        let jpg = detect_bytes(JPG, "jpg");
        assert!(ids(&[png.clone(), txt]).is_empty(), "image + text share no target");
        let both = ids(&[png.clone(), jpg]);
        assert!(both.contains(&"webp") && both.contains(&"bmp") && !both.contains(&"jpg") && !both.contains(&"png"));
        assert!(candidates(&[]).is_empty());
    }

    #[test]
    fn default_targets_follow_the_source_type() {
        let png = detect_bytes(PNG, "png");
        assert_eq!(default_target(&[png]).map(|f| f.id), Some("jpg"));
        let jpg = detect_bytes(JPG, "jpg");
        assert_eq!(default_target(&[jpg]).map(|f| f.id), Some("png"));
        let txt = detect_bytes(b"hello\n", "txt");
        assert_eq!(default_target(&[txt]).map(|f| f.id), Some("md"));
        let mp4 = detect_bytes(b"\0\0\0\x18ftypisom\0\0\0\0", "mp4");
        assert_eq!(default_target(&[mp4]).map(|f| f.id), Some("mkv"));
        let unknown = detect_bytes(&[0, 1, 2, 0, 0xFF], "bin");
        assert!(default_target(&[unknown]).is_none());
        let f = formats::find("webp").unwrap();
        assert!(combo_label(f).contains("webp") && combo_label(f).contains("[Image]"));
    }
}
