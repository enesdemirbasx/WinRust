# Media Studio Arayüz Denetimi (03.01.2027)

Kapsam: `plugins/mediaforge/src/gui/` — mevcut Media Studio penceresi (Convert, Photo, Video, Background sekmeleri).

## 1. Mevcut Yapı

| Parça | Dosya | Not |
|---|---|---|
| Kabuk (pencere, sekmeler, sürükle-bırak, tema) | `gui/shell.rs`, `render.rs`, `controls.rs`, `dialogs.rs` | Win32 özel çizim; koyu/açık tema WinForge paletiyle |
| Convert sekmesi | `gui/convert.rs`, `convert_job.rs`, `convert_targets.rs` | Bu oturumda tür-farkında hedef listesine geçirildi |
| Photo sekmesi | `gui/photo.rs`, `photo_ops.rs`, `photo_job.rs`, `image_state.rs` | Tek görsel; komut tabanlı düzenleme (döndür, kırp, filtre, filigran, arka plan silme) |
| Video sekmesi | `gui/video.rs`, `video_ops.rs`, `video_job.rs` | Tek video; kes, birleştir, hız, döndür, filtre |
| Arka plan silme | `gui/bg.rs`, `bg_ops.rs`, `bg_job.rs` | Otomatik arka plan kaldırma |
| İleti dizileri | `messages.rs` | `m!(rus, eng, tr, tw)` 4 dil |

## 2. Değerlendirme

**Güçlü yönler**
- Gerçek işlemler: her butonun arkasında gerçek encoder/decoder veya ffmpeg çağrısı var; sahte işlem yok.
- Tek exe, düşük bellek, WinForge tema sistemiyle uyumlu, 4 dil, sürükle-bırak destekli.
- Dosya güvenliği (geçici dosya + atomik taşıma) zaten motor seviyesinde doğru.

**Zayıf yönler (yeni Photo Studio / Video Studio'nun gerekçesi)**
- Photo sekmesi Photoshop benzeri bir çalışma düzeni değil: katman yok, araç çubuğu yok, fırça/silgi/seçim/metin yok, undo/redo yığını yok, before/after yok, proje kaydetme/autosave yok.
- Video sekmesi tek dosya üzerinde lineer işlem; çoklu kanallı timeline, klip taşıma/sıralama, geçiş (transition), başlık katmanı, çoklu ses kanalı ve zaman çizelgesi üzerinde oynatma önizlemesi yok.
- Sekmeler aynı pencerede; fotoğrafçılık ve kurgu için ayrı, odaklanmış çalışma alanı sunulmuyor.
- Convert sekmesinde işleme göre ayar (video codec/bitrate, ses sample rate) yok; yalnız kalite/kodlama/arka plan alanları var.

## 3. Karar

- Eski Media Studio **kullanıcı kararı verilene kadar olduğu gibi** çalışır ve erişilebilir kalır; kurulum seçenekleri ve kısayolları değiştirilmez.
- Yeni **WinForge Photo Studio** ve **WinForge Video Studio** bağımsız uygulamalar olarak geliştirilecek, ortak WinForge tema modülünü kullanacak ve ayrı bileşenlerle kurulacak.
- Photo/Video tamamlanıp test edildikten sonra §9 karşılaştırma tablosu sunulacak; eski Media Studio'nun kaldırılması yalnız kullanıcı onayıyla.

## 4. Sonraki Adımlar

1. Ortak tema modülünün (`common`) bağımsız GUI uygulamalarında kullanılabilir hale getirilmesi.
2. Photo Studio çekirdeği: belge/katman/komut yığını + kanvas.
3. Video Studio çekirdeği: proje modeli + timeline + önizleme + MP4 H.264 export.
4. Kurulum bileşenleri ve WinForge Manager entegrasyonu.
