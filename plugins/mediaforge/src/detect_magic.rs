//! Signature table of the file type detector: byte patterns at the start of the file (plus a few look-aheads)
//! mapped to a kind and a canonical format id. Pure functions, no I/O.

use super::detect::SourceKind;

pub(crate) type Magic = (SourceKind, &'static str, &'static str, &'static str);

pub(crate) fn starts(h: &[u8], sig: &[u8]) -> bool {
    h.len() >= sig.len() && &h[..sig.len()] == sig
}

pub(crate) fn hits(h: &[u8], needle: &[u8]) -> bool {
    h.windows(needle.len()).any(|w| w == needle)
}

fn iso_bmff(h: &[u8], ext: &str) -> Magic {
    let b = &h[8..12];
    if b == b"avif" || b == b"avis" {
        return (SourceKind::Image, "avif", "AVIF image", "ISO BMFF avif brand");
    }
    if matches!(b, b"heic" | b"heix" | b"hevc" | b"hevx" | b"mif1" | b"msf1") && ext != "avif" {
        return (SourceKind::Image, "heic", "HEIC image", "ISO BMFF heic brand");
    }
    if b == b"M4A " || b == b"M4B " {
        return (SourceKind::Audio, "m4a", "M4A audio", "ISO BMFF M4A brand");
    }
    if b == b"qt  " {
        return (SourceKind::Video, "mov", "QuickTime video", "ISO BMFF qt brand");
    }
    if b.starts_with(b"3gp") || b.starts_with(b"3g2") {
        return (SourceKind::Video, "3gp", "3GP video", "ISO BMFF 3GP brand");
    }
    if b == b"M4V " {
        return (SourceKind::Video, "m4v", "M4V video", "ISO BMFF M4V brand");
    }
    if (ext == "m4a" || ext == "m4b") && !matches!(b, b"isom" | b"mp41" | b"mp42" | b"iso2") {
        return (SourceKind::Audio, "m4a", "M4A audio", "ISO BMFF with .m4a extension");
    }
    if ext == "mov" {
        return (SourceKind::Video, "mov", "QuickTime video", "ISO BMFF with .mov extension");
    }
    (SourceKind::Video, "mp4", "MP4 video", "ISO BMFF ftyp box")
}

pub(crate) fn magic(h: &[u8], ext: &str) -> Option<Magic> {
    if h.is_empty() {
        return None;
    }
    let m: Magic = if starts(h, b"\x89PNG\r\n\x1a\n") {
        (SourceKind::Image, "png", "PNG image", "PNG signature")
    } else if starts(h, &[0xFF, 0xD8, 0xFF]) {
        (SourceKind::Image, "jpg", "JPEG image", "JPEG SOI marker")
    } else if starts(h, b"GIF87a") || starts(h, b"GIF89a") {
        (SourceKind::Image, "gif", "GIF image", "GIF signature")
    } else if starts(h, b"BM") && h.len() >= 26 {
        (SourceKind::Image, "bmp", "BMP image", "BMP header")
    } else if starts(h, b"RIFF") && h.len() >= 12 && &h[8..12] == b"WEBP" {
        (SourceKind::Image, "webp", "WebP image", "RIFF/WEBP header")
    } else if starts(h, b"RIFF") && h.len() >= 12 && &h[8..12] == b"AVI " {
        (SourceKind::Video, "avi", "AVI video", "RIFF/AVI header")
    } else if starts(h, b"RIFF") && h.len() >= 12 && &h[8..12] == b"WAVE" {
        (SourceKind::Audio, "wav", "WAV audio", "RIFF/WAVE header")
    } else if starts(h, b"II*\0") || starts(h, b"MM\0*") {
        (SourceKind::Image, "tiff", "TIFF image", "TIFF header")
    } else if starts(h, &[0, 0, 1, 0]) || starts(h, &[0, 0, 2, 0]) {
        (SourceKind::Image, "ico", "ICO icon", "ICO header")
    } else if h.len() >= 3 && h[0] == b'P' && (b'1'..=b'7').contains(&h[1]) && (h[2].is_ascii_whitespace() || h[2] == b'#') {
        (SourceKind::Image, "pnm", "PNM image", "PNM magic")
    } else if starts(h, b"#?RADIANCE") || starts(h, b"#?RGBE") {
        (SourceKind::Image, "hdr", "HDR image", "Radiance header")
    } else if starts(h, b"farbfeld") {
        (SourceKind::Image, "ff", "farbfeld image", "farbfeld signature")
    } else if starts(h, b"qoif") {
        (SourceKind::Image, "qoi", "QOI image", "qoif signature")
    } else if starts(h, &[0x76, 0x2F, 0x31, 0x01]) {
        (SourceKind::Image, "exr", "OpenEXR image", "EXR magic")
    } else if starts(h, b"DDS ") {
        (SourceKind::Image, "dds", "DDS image", "DDS magic")
    } else if h.len() >= 12 && &h[4..8] == b"ftyp" {
        iso_bmff(h, ext)
    } else if starts(h, &[0x1A, 0x45, 0xDF, 0xA3]) {
        if hits(&h[..h.len().min(64)], b"webm") {
            (SourceKind::Video, "webm", "WebM video", "EBML/WebM header")
        } else {
            (SourceKind::Video, "mkv", "Matroska video", "EBML/Matroska header")
        }
    } else if starts(h, b"OggS") {
        if hits(&h[..h.len().min(128)], b"theora") {
            (SourceKind::Video, "ogv", "Ogg video", "Ogg/Theora stream")
        } else {
            (SourceKind::Audio, "ogg", "Ogg audio", "Ogg container")
        }
    } else if starts(h, b"fLaC") {
        (SourceKind::Audio, "flac", "FLAC audio", "fLaC signature")
    } else if starts(h, b"ID3") {
        if ext == "aac" { (SourceKind::Audio, "aac", "AAC audio", "ID3 tag") } else { (SourceKind::Audio, "mp3", "MP3 audio", "ID3 tag") }
    } else if h.len() >= 3 && h[0] == 0xFF && (h[1] & 0xE0) == 0xE0 && (h[1] & 0x06) != 0x06 && (h[2] & 0xF0) != 0xF0 {
        if (h[1] & 0x06) == 0 {
            (SourceKind::Audio, "aac", "AAC audio", "ADTS frame sync")
        } else {
            (SourceKind::Audio, "mp3", "MP3 audio", "MPEG audio frame sync")
        }
    } else if starts(h, &[0x30, 0x26, 0xB2, 0x75, 0x8E, 0x66, 0xCF, 0x11]) {
        if ext == "wmv" || ext == "asf" { (SourceKind::Video, "wmv", "WMV video", "ASF header") } else { (SourceKind::Audio, "wma", "WMA audio", "ASF header") }
    } else if starts(h, b"FORM") && h.len() >= 12 && (&h[8..12] == b"AIFF" || &h[8..12] == b"AIFC") {
        (SourceKind::Audio, "aiff", "AIFF audio", "FORM/AIFF header")
    } else if starts(h, &[0x0B, 0x77]) {
        (SourceKind::Audio, "ac3", "AC-3 audio", "AC-3 sync word")
    } else if starts(h, b"MThd") {
        (SourceKind::Audio, "mid", "MIDI audio", "MThd header")
    } else if starts(h, b"#!AMR") {
        (SourceKind::Audio, "amr", "AMR audio", "AMR signature")
    } else if starts(h, &[0, 0, 1, 0xBA]) || starts(h, &[0, 0, 1, 0xB3]) {
        (SourceKind::Video, "mpg", "MPEG video", "MPEG program/sequence header")
    } else if starts(h, b"FLV\x01") {
        (SourceKind::Video, "flv", "FLV video", "FLV header")
    } else if h.len() > 188 && h[0] == 0x47 && h[188] == 0x47 {
        (SourceKind::Video, "ts", "MPEG-TS video", "transport stream sync bytes")
    } else if starts(h, b"%PDF-") {
        (SourceKind::Document, "pdf", "PDF document", "%PDF- header")
    } else if starts(h, b"{\\rtf") {
        (SourceKind::Document, "rtf", "RTF document", "RTF header")
    } else if starts(h, b"PK\x03\x04") || starts(h, b"PK\x05\x06") {
        match ext {
            "docx" | "docm" => (SourceKind::Document, "docx", "DOCX document", "ZIP container with .docx extension"),
            "xlsx" | "xlsm" => (SourceKind::Document, "xlsx", "XLSX spreadsheet", "ZIP container with .xlsx extension"),
            "pptx" | "pptm" => (SourceKind::Document, "pptx", "PPTX presentation", "ZIP container with .pptx extension"),
            "odt" | "ods" | "odp" => (SourceKind::Document, "odt", "OpenDocument file", "ZIP container with OpenDocument extension"),
            _ => (SourceKind::Archive, "zip", "ZIP archive", "ZIP local file header"),
        }
    } else if starts(h, &[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) {
        (SourceKind::Archive, "7z", "7-Zip archive", "7z signature")
    } else if starts(h, b"Rar!") {
        (SourceKind::Archive, "rar", "RAR archive", "RAR signature")
    } else if starts(h, &[0x1F, 0x8B]) {
        (SourceKind::Archive, "gz", "GZIP archive", "GZIP magic")
    } else if h.len() > 4 && starts(h, b"BZh") && (b'1'..=b'9').contains(&h[3]) {
        (SourceKind::Archive, "bz2", "BZIP2 archive", "BZIP2 magic")
    } else if starts(h, &[0xFD, 0x37, 0x7A, 0x58, 0x5A, 0x00]) {
        (SourceKind::Archive, "xz", "XZ archive", "XZ magic")
    } else if h.len() >= 262 && &h[257..262] == b"ustar" {
        (SourceKind::Archive, "tar", "TAR archive", "ustar header")
    } else {
        return None;
    };
    Some(m)
}
