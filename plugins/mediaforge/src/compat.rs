//! Compatibility between a detected source file and MediaForge's destination formats. Thin wrapper around the
//! shared rules in `winforge_common::convert`, so the engine, the Convert tab and the Explorer menu agree.

use crate::detect::Detect;
use crate::formats::Format;
use std::path::Path;
use winforge_common::convert;

/// True when `dst` is a real, supported conversion for the detected source.
pub fn allows(d: &Detect, dst: &Format) -> bool {
    convert::allowed(d.class, d.id, dst.id)
}

/// Every destination format allowed for `d`, in registry (`FORMATS`) order.
#[cfg(test)]
pub fn targets(d: &Detect) -> Vec<&'static Format> {
    crate::formats::FORMATS.iter().filter(|f| allows(d, f)).collect()
}

/// The error the engine reports when a conversion is not allowed.
pub fn reject_message(input: &Path, d: &Detect, dst: &Format) -> String {
    let name = input.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| input.display().to_string());
    format!("{name}: {} ({}) cannot be converted to {} ({})", d.label, d.detail, dst.id, dst.label)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detect::detect_bytes;
    use crate::formats;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
    const JPG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0, 0x10];

    fn det(head: &[u8], ext: &str) -> Detect {
        detect_bytes(head, ext)
    }
    fn has(d: &Detect, id: &str) -> bool {
        targets(d).iter().any(|f| f.id == id)
    }

    #[test]
    fn impossible_targets_are_not_offered() {
        let txt = det(b"hello\n", "txt");
        assert!(!has(&txt, "jpg") && !has(&txt, "jpeg") && !has(&txt, "png"));
        assert!(has(&txt, "html") && has(&txt, "md"));
        let png = det(PNG, "png");
        assert!(has(&png, "webp") && has(&png, "jpg") && !has(&png, "png") && !has(&png, "mp3"));
        let jpg = det(JPG, "jpg");
        assert!(has(&jpg, "png") && !has(&jpg, "mp3") && !has(&jpg, "jpeg"));
        let mp3 = det(b"ID3\x04\0\0\0\0\0\0", "mp3");
        assert!(has(&mp3, "wav") && !has(&mp3, "webp") && !has(&mp3, "mp3"));
        let wav = det(b"RIFF\0\0\0\0WAVEfmt ", "wav");
        assert!(has(&wav, "mp3") && !has(&wav, "jpg"));
        let mp4 = det(b"\0\0\0\x18ftypisom\0\0\0\0", "mp4");
        assert!(has(&mp4, "hevc") && has(&mp4, "webm") && has(&mp4, "mp3") && !has(&mp4, "mp4") && !has(&mp4, "jpg"));
        let unknown = det(&[0, 1, 2, 3, 0, 0xFF], "bin");
        assert!(targets(&unknown).is_empty());
        let pdf = det(b"%PDF-1.7\n", "pdf");
        assert!(targets(&pdf).is_empty());
    }

    #[test]
    fn content_wins_over_extension() {
        // PNG bytes in a .txt file: offered targets are the image ones, never text
        let d = det(PNG, "txt");
        assert!(has(&d, "webp") && !has(&d, "html"));
        assert!(d.mismatch.is_some());
        let f = formats::find("jpg").unwrap();
        assert!(allows(&d, f));
        let msg = reject_message(Path::new(r"C:\x\a.txt"), &d, &formats::find("html").unwrap());
        assert!(msg.contains("a.txt") && msg.contains("html"), "{msg}");
    }
}
