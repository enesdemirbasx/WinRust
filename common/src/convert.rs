//! Conversion compatibility rules: which output formats a source of a given class may be converted to.
//! Shared by MediaForge (engine, window, command line) and by the Explorer context-menu registration, so the
//! menu, the window and the engine always agree. Pure data; the format ids are MediaForge's `formats::FORMATS` ids.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Image,
    Video,
    Audio,
    /// Plain text (txt and every other text-like extension).
    Text,
    Markdown,
    Html,
    Json,
    Csv,
    Tsv,
    Srt,
    Vtt,
    /// Documents (PDF, DOCX, ODT, RTF...), archives, unknown binary: no conversion is offered yet.
    Unsupported,
}

const IMAGE: &[&str] = &[
    "png", "jpg", "jpeg", "bmp", "webp", "ico", "tga", "pbm", "pgm", "ppm", "hdr", "ff", "gif", "tiff", "tif", "apng", "avif", "webpl", "qoi", "exr",
];
const AUDIO: &[&str] = &["mp3", "wav", "flac", "ogg", "opus", "m4a", "aac", "wma", "aiff", "ac3", "alac", "mp2", "mka"];
const VIDEO: &[&str] = &[
    "mp4", "hevc", "mkv", "webm", "mov", "avi", "m4v", "flv", "wmv", "ogv", "mpg", "3gp", "ts", "mp3", "wav", "flac", "ogg", "opus", "m4a", "aac", "wma",
    "aiff", "ac3", "alac", "mp2", "mka",
];
const TEXT: &[&str] = &["md", "html", "json", "b64", "hex"];
const MARKDOWN: &[&str] = &["html", "txt", "json", "b64", "hex"];
const HTML: &[&str] = &["txt", "md", "json", "b64", "hex"];
const JSON: &[&str] = &["csv", "tsv", "html", "txt", "b64", "hex"];
const CSV: &[&str] = &["tsv", "json", "html", "txt", "b64", "hex"];
const TSV: &[&str] = &["csv", "json", "html", "txt", "b64", "hex"];
const SRT: &[&str] = &["vtt", "txt", "json", "md", "b64", "hex"];
const VTT: &[&str] = &["srt", "txt", "json", "md", "b64", "hex"];

/// Every destination format id this source class may be converted to (before the same-format exclusion).
pub fn targets(class: Class) -> &'static [&'static str] {
    match class {
        Class::Image => IMAGE,
        Class::Video => VIDEO,
        Class::Audio => AUDIO,
        Class::Text => TEXT,
        Class::Markdown => MARKDOWN,
        Class::Html => HTML,
        Class::Json => JSON,
        Class::Csv => CSV,
        Class::Tsv => TSV,
        Class::Srt => SRT,
        Class::Vtt => VTT,
        Class::Unsupported => &[],
    }
}

/// Two format ids that name the same thing (jpg/jpeg, tiff/tif, ...).
pub fn same_format(a: &str, b: &str) -> bool {
    a == b
        || matches!(
            (a, b),
            ("jpg", "jpeg")
                | ("jpeg", "jpg")
                | ("tiff", "tif")
                | ("tif", "tiff")
                | ("webp", "webpl")
                | ("webpl", "webp")
                | ("m4a", "alac")
                | ("alac", "m4a")
        )
}

/// True when a source of `class` with canonical id `src_id` may be converted to `dst_id`.
pub fn allowed(class: Class, src_id: &str, dst_id: &str) -> bool {
    targets(class).contains(&dst_id) && !same_format(src_id, dst_id)
}

/// Text-like plain-text extensions (UTF-8 or legacy single-byte text is accepted for these).
pub fn is_text_ext(ext: &str) -> bool {
    let e = ext.trim_start_matches('.').to_ascii_lowercase();
    matches!(
        e.as_str(),
        "txt" | "text" | "log" | "ini" | "cfg" | "conf" | "nfo" | "yaml" | "yml" | "toml" | "xml" | "js" | "mjs" | "ts" | "css" | "scss"
            | "rs" | "c" | "h" | "cpp" | "hpp" | "py" | "bat" | "cmd" | "ps1" | "sh" | "sql" | "tex" | "rst" | "b64" | "hex" | "diff" | "patch"
    )
}

fn image_id(e: &str) -> Option<&'static str> {
    Some(match e {
        "png" => "png",
        "jpg" | "jpeg" | "jpe" | "jfif" => "jpg",
        "bmp" => "bmp",
        "webp" => "webp",
        "gif" => "gif",
        "tiff" | "tif" => "tiff",
        "ico" => "ico",
        "tga" => "tga",
        "pnm" | "pbm" | "pgm" | "ppm" => "pnm",
        "hdr" => "hdr",
        "ff" => "ff",
        "avif" => "avif",
        "heic" | "heif" => "heic",
        "exr" => "exr",
        "qoi" => "qoi",
        _ => return None,
    })
}

fn video_id(e: &str) -> Option<&'static str> {
    Some(match e {
        "mp4" => "mp4",
        "mkv" => "mkv",
        "webm" => "webm",
        "mov" => "mov",
        "avi" => "avi",
        "m4v" => "m4v",
        "flv" => "flv",
        "wmv" | "asf" => "wmv",
        "ogv" => "ogv",
        "mpg" | "mpeg" | "vob" => "mpg",
        "3gp" => "3gp",
        "ts" | "mts" | "m2ts" => "ts",
        _ => return None,
    })
}

fn audio_id(e: &str) -> Option<&'static str> {
    Some(match e {
        "mp3" => "mp3",
        "wav" => "wav",
        "flac" => "flac",
        "ogg" | "oga" => "ogg",
        "opus" => "opus",
        "m4a" | "m4b" => "m4a",
        "aac" => "aac",
        "wma" => "wma",
        "aiff" | "aif" => "aiff",
        "ac3" => "ac3",
        "alac" => "alac",
        "mka" => "mka",
        "mp2" => "mp2",
        "mid" | "midi" => "mid",
        "amr" => "amr",
        _ => return None,
    })
}

/// (class, canonical id) guessed from an extension alone. Used as the declared side when content is checked,
/// and by the Explorer menu generator (which never reads files).
pub fn class_of_ext(ext: &str) -> (Class, &'static str) {
    let e = ext.trim_start_matches('.').to_ascii_lowercase();
    let s = e.as_str();
    if let Some(id) = image_id(s) {
        return (Class::Image, id);
    }
    if let Some(id) = video_id(s) {
        return (Class::Video, id);
    }
    if let Some(id) = audio_id(s) {
        return (Class::Audio, id);
    }
    match s {
        "md" | "markdown" => (Class::Markdown, "md"),
        "html" | "htm" | "xhtml" => (Class::Html, "html"),
        "json" => (Class::Json, "json"),
        "csv" => (Class::Csv, "csv"),
        "tsv" => (Class::Tsv, "tsv"),
        "srt" => (Class::Srt, "srt"),
        "vtt" => (Class::Vtt, "vtt"),
        _ if is_text_ext(s) => (Class::Text, "txt"),
        _ => (Class::Unsupported, ""),
    }
}

/// Extensions that get a "WinForge ile Dönüştür" context submenu.
pub const MENU_EXTS: &[&str] = &[
    // images
    "png", "jpg", "jpeg", "jpe", "jfif", "webp", "avif", "tiff", "tif", "bmp", "gif", "ico", "tga", "pnm", "pbm", "pgm", "ppm", "hdr", "ff", "heic",
    "heif", "exr", "qoi",
    // video
    "mp4", "mkv", "webm", "mov", "avi", "m4v", "flv", "wmv", "ogv", "mpg", "mpeg", "3gp", "ts", "mts", "m2ts",
    // audio
    "mp3", "wav", "flac", "ogg", "oga", "opus", "m4a", "aac", "wma", "aiff", "aif", "ac3", "alac", "mka", "mp2",
    // text
    "txt", "md", "markdown", "html", "htm", "json", "csv", "tsv", "srt", "vtt",
];

fn menu_table(class: Class) -> &'static [&'static str] {
    match class {
        Class::Image => &["png", "jpg", "webp", "avif", "tiff", "bmp", "gif", "ico"],
        Class::Video => &["mp4", "hevc", "mkv", "webm", "mov", "avi", "mp3", "wav"],
        Class::Audio => &["mp3", "wav", "flac", "ogg", "opus", "m4a", "aac", "wma"],
        other => targets(other),
    }
}

/// Converted formats the Explorer submenu offers for a file extension (a curated subset of `targets`, in display
/// order). Every entry passes `allowed`; an empty list means no submenu is registered.
pub fn menu_targets(ext: &str) -> Vec<&'static str> {
    let e = ext.trim_start_matches('.').to_ascii_lowercase();
    if !MENU_EXTS.contains(&e.as_str()) {
        return Vec::new();
    }
    let (class, id) = class_of_ext(&e);
    menu_table(class).iter().copied().filter(|dst| allowed(class, id, dst)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(ext: &str, dst: &str) -> bool {
        let (c, id) = class_of_ext(ext);
        allowed(c, id, dst)
    }

    #[test]
    fn impossible_conversions_are_refused() {
        // the exact rules from the brief
        assert!(!ok("txt", "jpg"));
        assert!(!ok("txt", "jpeg"));
        assert!(!ok("txt", "png"));
        assert!(!ok("jpg", "mp3"));
        assert!(!ok("mp3", "webp"));
        assert!(!ok("mp4", "docx"));
        assert!(!ok("wav", "jpg"));
        // documents and archives support nothing yet
        assert!(!ok("pdf", "png"));
        assert!(!ok("docx", "txt"));
        assert!(!ok("zip", "txt"));
        assert!(!ok("bin", "txt"));
        assert!(targets(Class::Unsupported).is_empty());
    }

    #[test]
    fn real_conversions_are_offered() {
        assert!(ok("png", "webp"));
        assert!(ok("jpg", "png"));
        assert!(ok("mp4", "webm"));
        assert!(ok("mp4", "mp3"));
        assert!(ok("wav", "mp3"));
        assert!(ok("flac", "wav"));
        assert!(ok("csv", "json"));
        assert!(ok("srt", "vtt"));
        assert!(ok("txt", "md"));
        assert!(ok("md", "html"));
        assert!(ok("html", "txt"));
        assert!(ok("json", "csv"));
        assert!(ok("txt", "pdf") == false, "PDF output is not implemented");
        // same format is never offered
        assert!(!ok("png", "png"));
        assert!(!ok("jpg", "jpeg"));
        assert!(!ok("mp4", "mp4"));
        assert!(!ok("m4a", "alac"));
        // .mp4 to H.265 is a real re-encode, not the same format
        assert!(ok("mp4", "hevc"));
        assert!(!ok("txt", "txt"));
    }

    #[test]
    fn menu_entries_are_all_allowed_and_curated() {
        for ext in MENU_EXTS {
            let list = menu_targets(ext);
            assert!(!list.is_empty(), "no menu verbs for .{ext}");
            for dst in &list {
                assert!(ok(ext, dst), ".{ext} -> {dst} is not allowed");
            }
        }
        let png = menu_targets("png");
        assert!(png.contains(&"webp") && png.contains(&"jpg") && !png.contains(&"png"));
        let txt = menu_targets("txt");
        assert!(!txt.contains(&"jpg") && !txt.contains(&"png") && txt.contains(&"html"));
        let jpg = menu_targets("JPG");
        assert!(jpg.contains(&"png") && jpg.contains(&"avif") && jpg.contains(&"tiff") && !jpg.contains(&"jpg"));
        assert!(menu_targets("pdf").is_empty());
        assert!(menu_targets("exe").is_empty());
        // every video menu target is a real video or audio format, never an image
        for dst in menu_targets("mp4") {
            assert!(VIDEO.contains(&dst), "{dst}");
        }
    }

    #[test]
    fn video_targets_superset_of_audio() {
        for a in AUDIO {
            assert!(VIDEO.contains(a), "video list misses audio target {a}");
        }
    }
}
