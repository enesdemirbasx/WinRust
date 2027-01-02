# Dönüştürme Motoru Denetimi (03.01.2027)

## 1. Motorun Gerçek Yetenekleri

| Kaynak → Hedef | Yol | Gerçek işlem |
|---|---|---|
| Görsel → Görsel (png/jpg/webp/bmp/ico/tga/pnm/hdr/ff/gif/tiff/avif/qoi/exr) | `imageconv.rs` + `formats::Kind::Image` (Rust `image` / `zune` tabanlı) | decode + encode |
| Metin/Markup → Metin/Markup (md/html/json/csv/tsv/srt/vtt/txt/b64/hex) | `textconv.rs` | parse + biçimlendir |
| Ses/Video → Ses/Video/Audio (mp3 wav flac ogg opus m4a aac wma aiff ac3 alac mp2 mka; mp4 hevc mkv webm mov avi m4v flv wmv ogv mpg 3gp ts) | `engine::convert_ffmpeg` + `ffmpeg.exe` 9.1 | ffmpeg encode |
| Görsel → PDF, Document/Archive → herhangi | **yok** | desteklenmiyor; tabloda teklif edilmez |

## 2. Uyumluluk Sistemi (`common/src/convert.rs`)

- Sınıflar: `Image, Video, Audio, Text, Markdown, Html, Json, Csv, Tsv, Srt, Vtt, Unsupported`.
- `allowed(class, src_id, dst_id) = targets(class).contains(dst) && !same_format(src, dst)`.
- Aynı biçim çiftleri: jpg/jpeg, tiff/tif, webp/webpl, m4a/alac.
- Kesin red kuralları testli: TXT→JPEG/PNG yok; JPG→MP3 yok; MP3→WebP yok; MP4→DOCX yok; WAV→JPG yok; TXT→PDF yok (PDF yazıcı yok); bilinmeyen/Unsupported boş.
- Video hedefleri ses hedeflerini kapsar (MP4→MP3, MKV→WAV gerçek).

## 3. Tür Algılama (`detect.rs` + `detect_magic.rs`)

- İlk 64 KiB okunur (`SNIFF_BYTES`).
- İmza tablosu: PNG, JPEG, GIF, BMP, RIFF/WEBP, RIFF/AVI, RIFF/WAVE, TIFF, ICO, PNM, Radiance HDR, farbfeld, QOI, EXR, ISO BMFF (ftyp brand → avif/heic/m4a/mov/3gp/m4v/mp4), EBML (webm/mkv), Ogg (theora→ogv, değilse ogg), FLAC, ID3 (aac/mp3), MPEG audio frame sync (aac/mp3), ASF (wmv/wma), AIFF, AC-3, MIDI, AMR, MPEG-PS, FLV, MPEG-TS, PDF, RTF, ZIP (docx/xlsx/pptx/odt/zip), 7z, RAR, GZIP, BZIP2, XZ, TAR.
- Metin doğrulaması: UTF-16LE/BE BOM, UTF-8, kesik UTF-8, düşük kontrol baytı oranlı tek baytlık metin; içerikten alt tür (HTML doctype, WebVTT başlığı) ve uzantıdan (md, json, csv, tsv, srt, vtt).
- Uyuşmazlık: "extension .X says image but content is text" / "extension .png but content is PNG image" biçiminde `mismatch`; içerik kazanır, uzantı yalnız uyarı üretir.
- Uzantısı görsel/ses/video diyen ama içeriği tanınmayan dosya: `Unsupported`, hiçbir hedef önerilmez.
- `detect::real_kind(path)` motorun ffmpeg yolunu içerik türüne göre seçer.

## 4. Dosya Güvenliği

- Kaynak dosya hiçbir zaman yerinde değiştirilmez; çıktı `atomic.rs` ile geçici dosyada üretilip doğrulandıktan sonra hedefe taşınır; hata/iptalde geçici dosya silinir.
- `overwrite` açık değilse mevcut hedefin üzerine yazılmaz; çakışmada numaralı ad üretilir.
- Toplu dönüştürmede her dosya bağımsız; biri başarısız olsa diğerleri devam eder (mevcut `convert_job`/`jobs` davranışı korundu).
- CLI: `mediaforge convert <dosya> --to <fmt>` uyumsuz hedefte motor kapısında reddedilir: `<ad>: <tür> (<ayrıntı>) cannot be converted to <hedef> (<etiket>)`.

## 5. Testler

- `common`: `impossible_conversions_are_refused`, `real_conversions_are_offered`, `menu_entries_are_allowed_and_curated`, `video_targets_superset_of_audio`.
- `mediaforge`: `detect` (imza tanıma, metin/uyuşmazlık, bilinmeyen), `compat`, `convert_targets`, `engine::convert_text_and_image_round_trip` (gerçek dosyalarla md→html, png→jpg).
- Sonuç: `winforge-common` yeşil, `mediaforge` 54/54, `install-convert-menu` 3/3.
