//! The shared job engine used by both the command line and the window: convert, photo edit, background removal,
//! and video editing. Every output goes through `atomic::write_atomic`, so no job ever leaves a half-written file.
use crate::formats::{self, Backend, Format, Kind};
use crate::photo::{self, Adjust};
use crate::{atomic, bg, compat, detect, ffmpeg, font, imageconv, textconv, video};
use image::DynamicImage;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

#[derive(Clone, Debug, PartialEq)]
pub struct ConvertOpts {
    pub out_dir: Option<PathBuf>,
    pub overwrite: bool,
    /// JPEG quality 1..=100.
    pub quality: u8,
    /// Background colour used when a transparent image is flattened (JPEG).
    pub bg: [u8; 3],
    /// Output text encoding (`codec::ENCODINGS`).
    pub enc: String,
}

impl Default for ConvertOpts {
    fn default() -> Self {
        ConvertOpts { out_dir: None, overwrite: false, quality: 92, bg: [255, 255, 255], enc: "utf8".into() }
    }
}

fn require_file(input: &Path) -> Result<(), String> {
    if input.is_file() {
        Ok(())
    } else {
        Err(format!("input file not found: {}", input.display()))
    }
}

/// Formats that can only hold one frame, so a video source or an animation needs `-frames:v 1`.
fn still_only(dst: &Format) -> bool {
    matches!(dst.id, "tiff" | "tif" | "qoi" | "exr" | "avif")
}

/// True when the source extension marks an animated image container (gif/webp/apng/avif).
fn animated_src(input: &Path) -> bool {
    matches!(formats::ext_of(input).as_str(), "gif" | "webp" | "apng" | "avif")
}

/// Converts one file to `dst`. `prog` receives 0.0..=1.0; a set `cancel` stops ffmpeg jobs early.
pub fn convert(input: &Path, dst: &Format, opt: &ConvertOpts, cancel: &AtomicBool, prog: &mut dyn FnMut(f64)) -> Result<PathBuf, String> {
    require_file(input)?;
    // only real, supported conversions: the detected content decides, never the bare extension
    let det = detect::detect(input);
    if !compat::allows(&det, dst) {
        return Err(compat::reject_message(input, &det, dst));
    }
    prog(0.0);
    // H.265 shares the .mp4 extension with H.264: a suffix keeps both files apart next to the source.
    let out = if dst.id == "hevc" {
        atomic::named_target(input, "_h265", opt.out_dir.as_deref(), formats::file_ext(dst), opt.overwrite)
    } else {
        atomic::target(input, opt.out_dir.as_deref(), formats::file_ext(dst), opt.overwrite)
    };
    match dst.backend {
        Backend::Text => {
            let bytes = fs::read(input).map_err(|e| format!("{}: {e}", input.display()))?;
            let data = textconv::convert(&bytes, input, dst, &opt.enc)?;
            atomic::write_atomic(&out, opt.overwrite, |part| fs::write(part, &data).map_err(|e| format!("{}: {e}", part.display())))?;
            prog(1.0);
            Ok(out)
        }
        Backend::RustImage => {
            let img = imageconv::load(input)?;
            let data = imageconv::encode(&img, dst.id, opt.quality, opt.bg)?;
            atomic::write_atomic(&out, opt.overwrite, |part| fs::write(part, &data).map_err(|e| format!("{}: {e}", part.display())))?;
            prog(1.0);
            Ok(out)
        }
        Backend::Ffmpeg => convert_ffmpeg(input, dst, &out, opt.overwrite, cancel, prog).map(|()| out),
    }
}

fn convert_ffmpeg(input: &Path, dst: &Format, out: &Path, overwrite: bool, cancel: &AtomicBool, prog: &mut dyn FnMut(f64)) -> Result<(), String> {
    let exe = ffmpeg::ffmpeg()?;
    let src_kind = detect::real_kind(input);
    let single = (src_kind == Kind::Image && !animated_src(input)) || (src_kind == Kind::Video && still_only(dst));
    let duration = if src_kind == Kind::Image { 0.0 } else { ffmpeg::probe(input).map(|i| i.duration).unwrap_or(0.0) };
    atomic::write_atomic(out, overwrite, |part| {
        let mut args: Vec<OsString> = ["-y", "-hide_banner", "-nostdin", "-nostats", "-progress", "pipe:1"].iter().map(OsString::from).collect();
        args.push("-i".into());
        args.push(input.as_os_str().to_os_string());
        if single {
            args.push("-frames:v".into());
            args.push("1".into());
        }
        args.extend(dst.args.iter().map(OsString::from));
        args.push(part.as_os_str().to_os_string());
        ffmpeg::exec_progress(&exe, &args, duration, cancel, prog).map(|_| ())
    })
}

/// Text watermark burned into the image.
#[derive(Clone, Debug, PartialEq)]
pub struct Watermark {
    pub text: String,
    pub corner: font::Corner,
    pub scale: u32,
    pub opacity: u8,
    pub margin: i32,
}

/// Every photo edit in the order the engine applies them: geometry first, then background, tone, look, soften, mark.
#[derive(Clone, Debug, Default)]
pub struct PhotoOps {
    /// Clockwise degrees (multiples of 90; anything else is ignored).
    pub rotate: i32,
    pub flip_h: bool,
    pub flip_v: bool,
    /// `(x, y, w, h)` in the image after rotation and flips.
    pub crop: Option<(u32, u32, u32, u32)>,
    /// Bounding box keeping the aspect ratio.
    pub fit: Option<(Option<u32>, Option<u32>)>,
    /// Exact output size (may distort).
    pub resize: Option<(u32, u32)>,
    pub adjust: Adjust,
    /// `photo::preset` name, empty or `none` for none.
    pub preset: String,
    pub blur: Option<f32>,
    /// Unsharp amount 0..=100.
    pub sharpen: Option<f32>,
    pub watermark: Option<Watermark>,
    pub remove_bg: Option<bg::Options>,
}

pub fn photo_apply(img: &DynamicImage, ops: &PhotoOps) -> Result<DynamicImage, String> {
    let mut img = photo::rotate(img, ops.rotate);
    if ops.flip_h {
        img = photo::flip(&img, true);
    }
    if ops.flip_v {
        img = photo::flip(&img, false);
    }
    if let Some((x, y, w, h)) = ops.crop {
        img = photo::crop(&img, x, y, w, h)?;
    }
    if let Some((w, h)) = ops.resize {
        img = photo::resize_exact(&img, w, h)?;
    } else if let Some((w, h)) = ops.fit {
        img = photo::fit(&img, w, h)?;
    }
    if let Some(o) = &ops.remove_bg {
        img = DynamicImage::ImageRgba8(bg::remove_bg(&img.to_rgba8(), o));
    }
    if !ops.adjust.is_identity() {
        img = photo::adjust(&img, &ops.adjust);
    }
    if !ops.preset.trim().is_empty() {
        img = photo::preset(&img, &ops.preset)?;
    }
    if let Some(s) = ops.blur {
        img = photo::blur(&img, s)?;
    }
    if let Some(a) = ops.sharpen {
        img = photo::sharpen(&img, a, 2)?;
    }
    if let Some(w) = &ops.watermark {
        let mut rgba = img.to_rgba8();
        font::watermark(&mut rgba, &w.text, w.corner, w.scale, w.opacity, w.margin)?;
        img = DynamicImage::ImageRgba8(rgba);
    }
    Ok(img)
}

/// Writes `img` to an exact path with an in-process encoder (`png`, `jpg`, `ico`, …).
pub fn save_image_to(img: &DynamicImage, out: &Path, dst: &Format, quality: u8, bg: [u8; 3], overwrite: bool) -> Result<PathBuf, String> {
    if dst.backend != Backend::RustImage {
        return Err(format!("{} can only be written by ffmpeg; pick png, jpg, webp, bmp or ico here", dst.label));
    }
    if !overwrite && out.exists() {
        return Err(format!("output already exists: {} (use --overwrite)", out.display()));
    }
    let data = imageconv::encode(img, dst.id, quality, bg)?;
    atomic::write_atomic(out, overwrite, |part| fs::write(part, &data).map_err(|e| format!("{}: {e}", part.display())))?;
    Ok(out.to_path_buf())
}

/// Saves an edited image next to `input` (or in `out_dir`) as `<stem><suffix>.<ext>`.
#[allow(clippy::too_many_arguments)]
pub fn save_image(img: &DynamicImage, input: &Path, dst: &Format, quality: u8, bg: [u8; 3], suffix: &str, out_dir: Option<&Path>, overwrite: bool) -> Result<PathBuf, String> {
    let out = atomic::named_target(input, suffix, out_dir, formats::file_ext(dst), overwrite);
    save_image_to(img, &out, dst, quality, bg, overwrite)
}

#[allow(clippy::too_many_arguments)]
pub fn apply_photo(input: &Path, ops: &PhotoOps, dst: &Format, quality: u8, bg: [u8; 3], out_dir: Option<&Path>, overwrite: bool) -> Result<PathBuf, String> {
    require_file(input)?;
    let img = imageconv::load(input)?;
    apply_photo_image(&img, input, ops, dst, quality, bg, out_dir, overwrite)
}

/// Like [`apply_photo`] but starts from pixels the caller already holds (e.g. rotated/cropped in the GUI).
#[allow(clippy::too_many_arguments)]
pub fn apply_photo_image(img: &DynamicImage, input: &Path, ops: &PhotoOps, dst: &Format, quality: u8, bg: [u8; 3], out_dir: Option<&Path>, overwrite: bool) -> Result<PathBuf, String> {
    let out = photo_apply(img, ops)?;
    save_image(&out, input, dst, quality, bg, "_edited", out_dir, overwrite)
}

/// Removes the background and writes a PNG next to the input as `<stem>_nobg.png`.
pub fn apply_bg(input: &Path, opt: &bg::Options, out_dir: Option<&Path>, overwrite: bool) -> Result<PathBuf, String> {
    let target = atomic::named_target(input, "_nobg", out_dir, "png", overwrite);
    apply_bg_to(input, opt, &target, overwrite)
}

/// Background removal to an exact output path (PNG with transparency).
pub fn apply_bg_to(input: &Path, opt: &bg::Options, target: &Path, overwrite: bool) -> Result<PathBuf, String> {
    require_file(input)?;
    let img = imageconv::load(input)?;
    let out = DynamicImage::ImageRgba8(bg::remove_bg(&img.to_rgba8(), opt));
    if !overwrite && target.exists() {
        return Err(format!("output already exists: {} (use --overwrite)", target.display()));
    }
    let data = imageconv::encode(&out, "png", 100, [255, 255, 255])?;
    atomic::write_atomic(target, overwrite, |part| fs::write(part, &data).map_err(|e| format!("{}: {e}", part.display())))?;
    Ok(target.to_path_buf())
}

#[allow(clippy::too_many_arguments)]
pub fn apply_video(input: &Path, ops: &video::VideoOps, out: Option<&Path>, out_dir: Option<&Path>, overwrite: bool, cancel: &AtomicBool, prog: &mut dyn FnMut(f64)) -> Result<PathBuf, String> {
    require_file(input)?;
    let fmt = ops.format()?;
    if let Some(a) = &ops.replace_audio {
        require_file(a).map_err(|_| format!("audio file not found: {}", a.display()))?;
    }
    let exe = ffmpeg::ffmpeg()?;
    let target = match out {
        Some(p) => {
            if !overwrite && p.exists() {
                return Err(format!("output already exists: {} (use --overwrite)", p.display()));
            }
            p.to_path_buf()
        }
        None => atomic::target(input, out_dir, formats::file_ext(fmt), overwrite),
    };
    video::build_args(input, &target, ops)?; // rejects bad values before anything is touched
    let src_dur = ffmpeg::probe(input).map(|i| i.duration).unwrap_or(0.0);
    let out_dur = video::duration_after(src_dur, ops).max(0.01);
    prog(0.0);
    atomic::write_atomic(&target, overwrite, |part| {
        let args = video::build_args(input, part, ops)?;
        ffmpeg::exec_progress(&exe, &args, out_dur, cancel, prog).map(|_| ())
    })?;
    prog(1.0);
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("mf-engine-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn write_png(path: &Path, w: u32, h: u32) {
        let mut img = RgbaImage::from_pixel(w, h, Rgba([20, 40, 60, 255]));
        img.put_pixel(w / 2, h / 2, Rgba([255, 255, 255, 255]));
        DynamicImage::ImageRgba8(img).save(path).unwrap();
    }

    #[test]
    fn convert_text_and_image_round_trip() {
        let d = tmp("conv");
        let src = d.join("note.md");
        fs::write(&src, "# Title\n\nhello **world**\n").unwrap();
        let mut prog = |_: f64| {};
        let out = convert(&src, formats::find("html").unwrap(), &ConvertOpts { overwrite: true, ..Default::default() }, &AtomicBool::new(false), &mut prog).unwrap();
        assert_eq!(out.file_name().unwrap().to_string_lossy(), "note.html");
        let html = fs::read_to_string(&out).unwrap();
        assert!(html.contains("<strong>world</strong>") && html.contains("<h1>Title</h1>"), "{html}");

        let img = d.join("pic.png");
        write_png(&img, 16, 16);
        let jpg = convert(&img, formats::find("jpg").unwrap(), &ConvertOpts { overwrite: true, ..Default::default() }, &AtomicBool::new(false), &mut prog).unwrap();
        assert_eq!(jpg.extension().unwrap().to_string_lossy(), "jpg");
        assert!(imageconv::load(&jpg).unwrap().width() == 16);
        // no overwrite: second run produces a numbered copy
        let again = convert(&img, formats::find("jpg").unwrap(), &ConvertOpts::default(), &AtomicBool::new(false), &mut prog).unwrap();
        assert_ne!(again, jpg);
        assert!(again.file_name().unwrap().to_string_lossy().contains(" ("));
        let missing = convert(&d.join("nope.png"), formats::find("png").unwrap(), &ConvertOpts::default(), &AtomicBool::new(false), &mut prog);
        assert!(missing.is_err());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn photo_ops_apply_in_order_and_save_with_suffix() {
        let d = tmp("photo");
        let src = d.join("photo.png");
        let mut raw = RgbaImage::from_pixel(20, 10, Rgba([200, 100, 50, 255]));
        raw.put_pixel(0, 0, Rgba([0, 0, 0, 255]));
        DynamicImage::ImageRgba8(raw).save(&src).unwrap();
        let ops = PhotoOps {
            rotate: 90,
            flip_h: true,
            resize: Some((16, 16)),
            preset: "grayscale".into(),
            watermark: Some(Watermark { text: "MF".into(), corner: font::Corner::TopLeft, scale: 1, opacity: 255, margin: 0 }),
            ..Default::default()
        };
        let png = formats::find("png").unwrap();
        let out = apply_photo(&src, &ops, png, 92, [255, 255, 255], None, false).unwrap();
        assert_eq!(out.file_name().unwrap().to_string_lossy(), "photo_edited.png");
        let res = imageconv::load(&out).unwrap();
        assert_eq!((res.width(), res.height()), (16, 16));
        let px = res.to_rgba8().get_pixel(7, 0).0;
        assert!(px[0] == px[1] && px[1] == px[2] && px[0] > 200, "watermark drawn after the grey look: {px:?}");

        let img = DynamicImage::ImageRgba8(RgbaImage::from_pixel(4, 4, Rgba([10, 20, 30, 255])));
        assert!(photo_apply(&img, &PhotoOps { crop: Some((9, 9, 2, 2)), ..Default::default() }).is_err());
        assert!(photo_apply(&img, &PhotoOps { preset: "unknown".into(), ..Default::default() }).is_err());
        assert!(photo_apply(&img, &PhotoOps { blur: Some(-1.0), ..Default::default() }).is_err());
        let jpg_ff = formats::find("gif").unwrap();
        assert!(save_image_to(&img, &d.join("x.gif"), jpg_ff, 90, [255, 255, 255], true).is_err(), "gif is ffmpeg-only");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn apply_photo_image_exports_geometry_applied_in_memory() {
        let d = tmp("photo-mem");
        let src = d.join("pic.png");
        DynamicImage::ImageRgba8(RgbaImage::from_pixel(20, 10, Rgba([1, 2, 3, 255]))).save(&src).unwrap();
        let rotated = photo::rotate(&imageconv::load(&src).unwrap(), 90);
        assert_eq!((rotated.width(), rotated.height()), (10, 20));
        let png = formats::find("png").unwrap();
        let out = apply_photo_image(&rotated, &src, &PhotoOps::default(), png, 92, [255, 255, 255], None, false).unwrap();
        let res = imageconv::load(&out).unwrap();
        assert_eq!((res.width(), res.height()), (10, 20), "export must keep the rotated pixels, not re-read the file");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn background_removal_writes_a_transparent_png() {
        let d = tmp("bg");
        let src = d.join("card.png");
        let mut raw = RgbaImage::from_pixel(12, 12, Rgba([250, 250, 250, 255]));
        for y in 4..8 {
            for x in 4..8 {
                raw.put_pixel(x, y, Rgba([10, 10, 200, 255]));
            }
        }
        DynamicImage::ImageRgba8(raw).save(&src).unwrap();
        let opt = bg::Options { tolerance: 20, ..Default::default() };
        let out = apply_bg(&src, &opt, Some(&d), false).unwrap();
        assert_eq!(out.file_name().unwrap().to_string_lossy(), "card_nobg.png");
        let res = imageconv::load(&out).unwrap().to_rgba8();
        assert_eq!(res.get_pixel(0, 0).0[3], 0);
        assert_eq!(res.get_pixel(5, 5).0, [10, 10, 200, 255]);
        let _ = fs::remove_dir_all(&d);
    }
}
