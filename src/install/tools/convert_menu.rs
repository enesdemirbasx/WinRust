//! Explorer right-click menu for MediaForge ("WinForge ile Dönüştür"): pure registry text, imported by `apps.rs`.
//! Registered per extension under `SystemFileAssociations`, so the submenu only shows the conversions that make
//! sense for that file type (rules in `winforge_common::convert`, the same ones the app and the GUI use).
//! Explorer runs `"mediaforge.exe" convert "%1" --to <fmt> --alert` once per selected file.

use winforge_common::convert::{MENU_EXTS, menu_targets};

/// Registry key of the old all-files menu (`*`); kept only so uninstall removes it from upgraded installs.
pub(crate) const LEGACY_MENU_KEY: &str = r"HKLM\SOFTWARE\Classes\*\shell\WinForgeConvert";

/// Registry path of the menu for one extension (no leading dot in `ext`).
fn menu_key(ext: &str) -> String {
    format!(r"HKLM\SOFTWARE\Classes\SystemFileAssociations\.{ext}\shell\WinForgeConvert")
}

/// Every key the menu registers, plus the legacy key, for uninstall.
pub(crate) fn convert_menu_keys() -> Vec<String> {
    let mut keys: Vec<String> = MENU_EXTS.iter().map(|e| menu_key(e)).collect();
    keys.push(LEGACY_MENU_KEY.to_string());
    keys
}

/// Menu label of a conversion target.
fn label(fmt: &str) -> &'static str {
    match fmt {
        "png" => "PNG'ye dönüştür",
        "jpg" => "JPG'ye dönüştür",
        "webp" => "WebP'ye dönüştür",
        "avif" => "AVIF'e dönüştür",
        "tiff" => "TIFF'e dönüştür",
        "bmp" => "BMP'ye dönüştür",
        "gif" => "GIF'e dönüştür",
        "ico" => "ICO'ya dönüştür",
        "mp4" => "MP4 (H.264) olarak dönüştür",
        "hevc" => "MP4 (H.265 / HEVC) olarak dönüştür",
        "mkv" => "MKV'ye dönüştür",
        "webm" => "WebM'e dönüştür",
        "mov" => "MOV'a dönüştür",
        "avi" => "AVI'ye dönüştür",
        "mp3" => "MP3'e dönüştür",
        "wav" => "WAV'a dönüştür",
        "flac" => "FLAC'a dönüştür",
        "ogg" => "OGG'ye dönüştür",
        "opus" => "Opus'a dönüştür",
        "m4a" => "M4A'ya dönüştür",
        "aac" => "AAC'ye dönüştür",
        "wma" => "WMA'ya dönüştür",
        "txt" => "TXT'ye dönüştür",
        "md" => "Markdown'a dönüştür",
        "html" => "HTML'ye dönüştür",
        "json" => "JSON'a dönüştür",
        "csv" => "CSV'ye dönüştür",
        "tsv" => "TSV'ye dönüştür",
        "srt" => "SRT'ye dönüştür",
        "vtt" => "WebVTT'ye dönüştür",
        "b64" => "Base64 metne dönüştür",
        "hex" => "Hex dökümüne dönüştür",
        _ => "Dönüştür",
    }
}

/// The .reg text (write it as UTF-16LE through `reg_utf16`). Backslashes and quotes are escaped for `reg import`.
pub(crate) fn convert_menu_reg(exe: &str) -> String {
    let exe = exe.replace('\\', r"\\");
    let mut r = String::from("Windows Registry Editor Version 5.00\r\n");
    for ext in MENU_EXTS {
        let targets = menu_targets(ext);
        if targets.is_empty() {
            continue;
        }
        let base = format!(r"HKEY_LOCAL_MACHINE\SOFTWARE\Classes\SystemFileAssociations\.{ext}\shell\WinForgeConvert");
        r += &format!(
            "\r\n[{base}]\r\n\"MUIVerb\"=\"WinForge ile Dönüştür\"\r\n\"SubCommands\"=\"\"\r\n\"Icon\"=\"\\\"{exe}\\\",0\"\r\n"
        );
        for (i, fmt) in targets.iter().enumerate() {
            let key = format!("{:02}{fmt}", i + 1);
            r += &format!(
                "\r\n[{base}\\shell\\{key}]\r\n@=\"{}\"\r\n\r\n[{base}\\shell\\{key}\\command]\r\n@=\"\\\"{exe}\\\" convert \\\"%1\\\" --to {fmt} --alert\"\r\n",
                label(fmt)
            );
        }
    }
    r
}

/// `reg import` reads ANSI or UTF-16LE with a BOM; the labels carry Turkish letters, so write UTF-16LE.
pub(crate) fn reg_utf16(text: &str) -> Vec<u8> {
    let mut out = vec![0xFF, 0xFE];
    for u in text.encode_utf16() {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text of the `.reg` section for one extension, up to the next key of the file.
    fn block(reg: &str, ext: &str) -> String {
        let parts: Vec<&str> = reg.split("\r\n[HKEY_LOCAL_MACHINE").collect();
        let tag = format!(r"\SOFTWARE\Classes\SystemFileAssociations\.{ext}\shell\WinForgeConvert]");
        let start = parts.iter().position(|c| c.starts_with(&tag)).unwrap_or_else(|| panic!("missing key for .{ext}"));
        let mut out = parts[start].to_string();
        let top = r"\SOFTWARE\Classes\SystemFileAssociations\.";
        for p in &parts[start + 1..] {
            // the next top-level extension block ends this one; its own subkeys do not
            if p.starts_with(top) && p.contains(r"\shell\WinForgeConvert]") {
                break;
            }
            out += p;
        }
        out
    }

    #[test]
    fn menu_only_offers_real_conversions() {
        let reg = convert_menu_reg(r"C:\Program Files\mediaforge\mediaforge.exe");
        assert!(reg.starts_with("Windows Registry Editor Version 5.00\r\n"));
        let txt = block(&reg, "txt");
        assert!(!txt.contains("--to jpg") && !txt.contains("--to png"), "text must not offer image targets");
        assert!(txt.contains("--to md") && txt.contains("--to html"), "txt block: {txt}");
        let png = block(&reg, "png");
        assert!(!png.contains("--to png") && png.contains("--to webp") && png.contains("--to jpg"));
        let jpg = block(&reg, "jpg");
        assert!(!jpg.contains("--to jpg") && jpg.contains("--to png"));
        let mp4 = block(&reg, "mp4");
        assert!(!mp4.contains("--to mp4 ") && mp4.contains("--to hevc") && mp4.contains("--to webm"));
        let mp3 = block(&reg, "mp3");
        assert!(!mp3.contains("--to webp") && mp3.contains("--to wav"));
        let wav = block(&reg, "wav");
        assert!(!wav.contains("--to jpg") && wav.contains("--to mp3"));
        assert!(reg.contains(r#""MUIVerb"="WinForge ile Dönüştür""#));
        assert!(reg.contains(r#""Icon"="\"C:\\Program Files\\mediaforge\\mediaforge.exe\",0""#));
        assert!(!reg.contains(r"\Classes\*\shell\WinForgeConvert]"), "old all-files menu must not be written");
    }

    #[test]
    fn every_key_is_registered_and_removed() {
        let keys = convert_menu_keys();
        assert!(keys.contains(&LEGACY_MENU_KEY.to_string()));
        let reg = convert_menu_reg(r"C:\Program Files\mediaforge\mediaforge.exe");
        for ext in MENU_EXTS {
            assert!(keys.contains(&menu_key(ext)), "uninstall would leave .{ext} behind");
            let marker = format!(r"HKEY_LOCAL_MACHINE\SOFTWARE\Classes\SystemFileAssociations\.{ext}\shell\WinForgeConvert]");
            assert_eq!(reg.contains(&marker), !menu_targets(ext).is_empty(), "menu block mismatch for .{ext}");
        }
    }

    #[test]
    fn reg_file_is_utf16le_with_bom() {
        let b = reg_utf16("@=\"ş\"");
        assert_eq!(&b[..2], &[0xFF, 0xFE]);
        assert_eq!(b.len() % 2, 0);
        let units: Vec<u16> = b[2..].chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        assert_eq!(String::from_utf16(&units).unwrap(), "@=\"ş\"");
    }
}
