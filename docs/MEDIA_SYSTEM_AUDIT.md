# Medya Sistemi Denetimi (03.01.2027)

Kapsam: `plugins/mediaforge` (Media Studio), kurulum `src/install/tools/` (`apps.rs`, `convert_menu.rs`), ortak kurallar `common/src/convert.rs`.

## 1. Mevcut Durum (denetim öncesi)

| Bileşen | Yol | Durum |
|---|---|---|
| Dönüştürme motoru | `plugins/mediaforge/src/engine.rs` | Gerçek encoder/decoder: Rust görsel (`image`), text/markup (`textconv.rs`), ses/video (`ffmpeg.exe`). |
| Format kayıt defteri | `plugins/mediaforge/src/formats.rs` | 56 format; `kind_of` yalnız uzantıya bakıyor. |
| Tür algılama | yok | Yalnız uzantı; `.txt` için bile görsel hedefler seçilebiliyordu. |
| Convert sekmesi | `src/gui/convert.rs` | 56 formatın tamamı tek combobox'ta; dosya türünden bağımsız. |
| Sağ tık menüsü | `src/install/tools/convert_menu.rs` | `HKLM\SOFTWARE\Classes\*\shell\WinForgeConvert` altında 7 sabit komut (WebP/PNG/JPG/MP4/H.265/MP3/WAV) her dosyada görünüyordu. |
| Photo / Video sekmeleri | `src/gui/photo*.rs`, `video*.rs` | Temel düzenleme mevcut; ayrı uygulama değil, aynı pencerenin sekmeleri. |

## 2. Tespit Edilen Kök Sorunlar

1. **Tür algılama yok**: dönüştürme hedefi uzantıdan tahmin ediliyordu; `.txt` dosyasına JPEG/PNG seçilebiliyor, motor dosya açılınca anlamsız hata veriyordu.
2. **Menü statik**: `convert_menu.rs` 7 komutu tüm dosya türlerine kaydediyordu; TXT'ye sağ tıkta "JPG'ye dönüştür" görünüyordu.
3. **İki ayrı doğrulama yoktu**: GUI ve CLI aynı uyumluluk kuralını paylaşmıyordu (CLI hedefi doğrudan `engine`'e veriyordu).
4. **Kurulum kaydı**: menü yeniden kaydedilmediği sürece (`install` zaten kuruluysa) eski 7 komutluk kayıt diskte kalıyor.

## 3. Yapılan Düzeltmeler (Faz A — bu oturum)

- `common/src/convert.rs`: paylaşılan uyumluluk tablosu (`Class`, `targets`, `allowed`, `same_format`, `menu_targets`, `MENU_EXTS`). GUI, CLI, motor ve sağ tık menüsü aynı kuralları kullanır.
- `plugins/mediaforge/src/detect_magic.rs` + `detect.rs`: içerik (magic bytes + hafif parser) öncelikli tür algılama; uzantı yalnız "beyan edilen" taraf; uyuşmazlıkta `mismatch` uyarısı; tanınmayan içerik için hedef önerilmez.
- `src/compat.rs`: `Detect` + hedef format uyumu; uyumsuz istekte Türkçe/İngilizce red gerekçesi.
- `src/engine.rs`: `convert` artık `detect` + `compat` kapısından geçer (uzantı değiştirme yolu yok).
- `src/gui/convert.rs` + `convert_targets.rs`: hedef liste yalnız seçili (yoksa tüm) dosyaların algılanan türüne uyan formatları gösterir; tür etiketi ve uyuşmazlık uyarısı durum satırında; liste seçimi değişince yeniden hesaplanır.
- `src/install/tools/convert_menu.rs` + `apps.rs`: menü `SystemFileAssociations\.<uzantı>\shell\WinForgeConvert` altına uzantı bazlı yazılır; etiketler ve komutlar `menu_targets`'tan gelir; kaldırma tüm uzantı anahtarlarını ve eski `*` anahtarını siler.
- `src/plugins.rs`: Media Studio açıklaması dinamik menüyü yansıtır.

## 4. Test Sonuçları (03.01.2027)

- `cargo test -p winforge-common` — geçti (uyumluluk testleri dahil).
- `cargo test -p mediaforge` — **54 geçti / 0 başarısız** (yeni `detect`, `compat`, `convert_targets` testleri dahil).
- `cargo test --test install-convert-menu` — **3/3 geçti** (TXT'de jpg/png yok; PNG'de png yok webp var; MP4'te hevc var; kaldırma anahtarları tam).
- `python -X utf8 scripts/check-adr-lines.py` — 0 ihlal; `check-zh-tw.py` — 0 hata.

## 5. Açık Kalanlar (Faz B/C)

- Windows 11 modern (IExplorerCommand + paket kimliği) sağ tık yolu; şu an kayıt `Show more options` altında görünür.
- WinForge File Explorer (rust-explorer) sağ tık "Convert To" entegrasyonu.
- PDF→PNG gibi "sayfa render" işlemleri, Document/Archive gerçek dönüşümleri (lisans/dağıtım kontrolü sonrası).
- İşleme göre ayarların (video codec/bitrate, ses sample rate) GUI'de gösterilmesi.
- Bağımsız Photo Studio / Video Studio uygulamaları ve ayrı kurulum bileşenleri.
- Eski Media Studio, kullanıcı kararı verilene kadar değiştirilmeden çalışır durumda kalır.
