# Medya Sistemi Uygulama Planı (03.01.2027)

İstek: "WINFORGE — FILE CONVERSION & PROFESSIONAL MEDIA STUDIO" (§1–§12). Eski Media Studio'ya dokunulmaz; yeni bileşenler ayrıdır.

## Faz A — Dönüştürme sisteminin köklü düzeltmesi (tamamlandı, 03.01.2027)

| # | İş | Dosya | Durum |
|---|---|---|---|
| A1 | Paylaşılan uyumluluk tablosu | `common/src/convert.rs` | ✅ |
| A2 | Magic bytes tablosu | `plugins/mediaforge/src/detect_magic.rs` | ✅ |
| A3 | Tür algılama + uyuşmazlık | `plugins/mediaforge/src/detect.rs` | ✅ |
| A4 | Motor uyumluluk kapısı | `plugins/mediaforge/src/compat.rs`, `engine.rs` | ✅ |
| A5 | Convert sekmesi tür-farkında hedef listesi | `gui/convert.rs`, `gui/convert_targets.rs` | ✅ |
| A6 | Uzantı bazlı sağ tık menüsü + kaldırma | `src/install/tools/convert_menu.rs`, `apps.rs` | ✅ |
| A7 | Eklenti açıklaması | `src/plugins.rs` | ✅ |
| A8 | Testler ve ADR/imla kapıları | — | ✅ (54 + 3 + common yeşil, 0 ihlal) |
| A9 | Kurulu makinede yeni menünün etkinleştirilmesi | `uninstall/install mediaforge` (kullanıcı testi öncesi) | ⏳ |

## Faz B — Sağ tık menüleri ve dönüştürme deneyimi

| # | İş | Not |
|---|---|---|
| B1 | Windows 11 modern menü (IExplorerCommand + uygulama kimliği) | Sparse MSIX / paket kimliği gerekir; paketsiz yolda klasik kayıt `Show more options` altında kalır. Win10 fallback = mevcut kayıt. Önce araştırma + lisans/dağıtım notu. |
| B2 | WinForge File Explorer (rust-explorer) sağ tık "Convert To" | `quick_menu`/`item_menu` merkezî `menu_targets` ile aynı listeyi kullanır. |
| B3 | Küçük dönüştürme penceresi (§4.3) | Kaynak/hedef/ilerleme/iptal/bitti + çıktı klasörünü aç; ağır Converter açılmaz. |
| B4 | İşleme göre ayarlar | Video: codec, çözünürlük, fps, bitrate, ses; ses: bitrate, sample rate, kanal; yalnız ilgili ayarlar görünür. |
| B5 | PDF→PNG vb. "sayfa render etme" | Ayrı işlem türü; normal Convert To listesinde değil. |
| B6 | Document/Archive gerçek dönüşümleri | Yalnız gerçek encoder + lisans/dağıtım kontrolü sonrası (PDF yazma, docx, zip). |

## Faz C — Bağımsız WinForge Photo Studio

| # | İş |
|---|---|
| C0 | Ortak WinForge tema/ikon düzeni modülü (koyu varsayılan + açık) |
| C1 | Belge modeli: katmanlar, seçim, komut yığını (undo/redo), proje dosyası, autosave/recovery |
| C2 | Kanvas + araç çubuğu: taşı, dikdörtgen/elips seçim, fırça, silgi, boya kovası, metin, kırp, boyutlandır, döndür, çevir, yakınlaştır/tut |
| C3 | Paneller: katmanlar (görünürlük, opaklık, sıra, karışım), ayarlar; boyutlandırılabilir/kapatılabilir |
| C4 | Ayarlar (non-destructive): parlaklık, kontrast, pozlama, eğriler, seviyeler, doygunluk, ton, renk dengesi, sıcaklık, keskinleştir, bulanıklık, vinyet, gürültü azaltma |
| C5 | Önce/sonra karşılaştırması, geri alınabilir tüm işlemler |
| C6 | Dışa aktarma: JPG, PNG, WebP, TIFF (gerçek encoder olanlar) + çalışma alanı düzeni kaydı |

## Faz D — Bağımsız WinForge Video Studio

| # | İş |
|---|---|
| D0 | Proje modeli (medya havuzu, kanallar, klipler, efektler) + kaydet/aç |
| D1 | Arayüz: sol medya, kaynak + program önizleme, sağ ayarlar, altta çok kanallı timeline |
| D2 | Timeline: V1..V3 + A1..A3, taşıma, kesme, split, trim, silme, sıralama, yakınlaştırma, snap |
| D3 | Özellikler: geçişler (crossfade), metin/başlık, kırp/boyutlandır, hız, ses ekleme, ses seviyesi, fade in/out, parlaklık/renk, undo/redo |
| D4 | Önizleme oynatıcı (ffmpeg decode → kare) |
| D5 | Dışa aktarma: MP4 H.264 (çözünürlük, fps, bitrate, kalite), ilerleme, iptal, hata yönetimi; diğer formatlar yalnız gerçek destek varsa |

## Faz E — Kurulum, test ve rapor

| # | İş |
|---|---|
| E1 | Ayrı bileşenler: WinForge Core, File Conversion Integration, WinForge Photo Studio, WinForge Video Studio; birbirine bağımlı değil; WinForge Manager'dan kur/kaldır |
| E2 | Derleme (`build-plugins.ps1`, `build-all.ps1`, `build-ultimate.ps1`) |
| E3 | Kurulu makinede gerçek testler + örnek dosyalar + kısa kontrol listesi |
| E4 | Kullanıcı testleri sonrası karşılaştırma tablosu (Eski Media Studio / Photo / Video) ve öneri |
| E5 | Yalnız kullanıcı onayından sonra: Stable Release, README/CHANGELOG, GitHub güncelleme |

## Değişmezler

- Eski Media Studio silinmez, kaldırılmaz, kurulumdan çıkarılmaz; eski projeler/ayarlar korunur.
- Sahte dönüştürme/render yok; yalnız uzantı değiştirme yok; işlevsiz buton yok.
- Yeni medya sistemi zorunlu bileşen yapılmaz; nihai Stable Release onaysız yayımlanmaz.
