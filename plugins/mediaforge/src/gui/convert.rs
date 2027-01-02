//! Convert tab: batch conversion of any number of files. The target list only offers formats that really fit the
//! detected content of the files (shared rules in `compat`), never every format for every file.
use super::controls::*;
use super::convert_job::{self, Item};
use super::convert_targets;
use super::*;
use crate::detect::{self, Detect};
use crate::formats::Format;
use crate::m;
use crate::{cli, codec, engine};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

const LIST: usize = 1001;
const ADD: usize = 1002;
const CLEAR: usize = 1003;
const FMT: usize = 1004;
const QUALITY: usize = 1005;
const ENC: usize = 1007;
const BG: usize = 1008;
const OUT: usize = 1010;
const BROWSE: usize = 1011;
const OVER: usize = 1012;
const START: usize = 1013;
const CANCEL: usize = 1014;
const BAR: usize = 1015;

fn nil() -> HWND {
    std::ptr::null_mut()
}

pub struct ConvertPage {
    hwnd: HWND,
    list: HWND,
    add: HWND,
    clear: HWND,
    l_fmt: HWND,
    l_q: HWND,
    l_enc: HWND,
    l_bg: HWND,
    l_out: HWND,
    fmt: HWND,
    quality: HWND,
    qlabel: HWND,
    enc: HWND,
    bg: HWND,
    out: HWND,
    browse: HWND,
    over: HWND,
    start: HWND,
    cancel_btn: HWND,
    bar: HWND,
    status: HWND,
    files: Vec<PathBuf>,
    /// Targets currently listed in `fmt`, in combo order.
    visible: Vec<&'static Format>,
    busy: bool,
    cancel: Arc<AtomicBool>,
}

impl ConvertPage {
    pub fn new() -> Self {
        let n = nil;
        Self {
            hwnd: n(), list: n(), add: n(), clear: n(), l_fmt: n(), l_q: n(), l_enc: n(), l_bg: n(), l_out: n(), fmt: n(),
            quality: n(), qlabel: n(), enc: n(), bg: n(), out: n(), browse: n(), over: n(), start: n(), cancel_btn: n(),
            bar: n(), status: n(),
            files: Vec::new(),
            visible: Vec::new(),
            busy: false,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Detected types of the rows that drive the target list: the selected rows, or all rows when none is selected.
    fn active_files(&self) -> Vec<PathBuf> {
        let picks: Vec<PathBuf> = self.files.iter().enumerate().filter(|(i, _)| send(self.list, LB_GETSEL, *i, 0) > 0).map(|(_, p)| p.clone()).collect();
        if picks.is_empty() { self.files.clone() } else { picks }
    }

    /// Rebuild the target list for the detected content of the active files and show what the first one is.
    fn refill(&mut self) {
        let picks = self.active_files();
        let dets: Vec<Detect> = picks.iter().map(|p| detect::detect(p)).collect();
        let prev = combo_sel(self.fmt).and_then(|i| self.visible.get(i)).map(|f| f.id);
        let cands = convert_targets::candidates(&dets);
        send(self.fmt, CB_RESETCONTENT, 0, 0);
        for f in &cands {
            combo_add(self.fmt, &convert_targets::combo_label(f));
        }
        self.visible = cands;
        let want = prev.or_else(|| convert_targets::default_target(&dets).map(|f| f.id));
        if let Some(i) = want.and_then(|id| self.visible.iter().position(|f| f.id == id)) {
            combo_set(self.fmt, i);
        }
        let usable = !self.visible.is_empty();
        enable(self.start, usable && !self.busy);
        let name = picks.first().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        set_text(self.status, &convert_targets::status_line(&name, &dets, usable));
    }

    fn add_paths(&mut self, paths: Vec<PathBuf>) {
        for p in paths {
            if p.is_file() {
                list_add(self.list, &p.display().to_string());
                self.files.push(p);
            }
        }
        self.refill();
    }

    fn selected(&self) -> Vec<Item> {
        let Some(dst) = combo_sel(self.fmt).and_then(|i| self.visible.get(i)).copied() else { return Vec::new() };
        let mut out = Vec::new();
        for (i, p) in self.files.iter().enumerate() {
            if send(self.list, LB_GETSEL, i, 0) > 0 {
                out.push((p.clone(), dst));
            }
        }
        out
    }

    fn start_job(&mut self) {
        if self.busy {
            return;
        }
        let sel = self.selected();
        if sel.is_empty() {
            error(self.hwnd, m!("Выберите хотя бы один файл в списке.", "Select at least one file in the list.", tr: "Listeden en az bir dosya seçin.", tw: "請在清單中至少選取一個檔案。"));
            return;
        }
        let quality = track_pos(self.quality).clamp(1, 100) as u8;
        let enc_idx = combo_sel(self.enc).unwrap_or(0).min(codec::ENCODINGS.len() - 1);
        let bg = match cli::parse_color(text(self.bg).trim()) {
            Ok(c) => c,
            Err(e) => {
                error(self.hwnd, &e);
                return;
            }
        };
        let out_s = text(self.out).trim().to_string();
        let out_dir = if out_s.is_empty() {
            None
        } else {
            let d = PathBuf::from(&out_s);
            if let Err(e) = std::fs::create_dir_all(&d) {
                error(self.hwnd, &format!("{}: {e}", d.display()));
                return;
            }
            Some(d)
        };
        let opt = engine::ConvertOpts { out_dir, overwrite: is_checked(self.over), quality, bg, enc: codec::ENCODINGS[enc_idx].to_string() };
        self.busy = true;
        self.cancel.store(false, Ordering::SeqCst);
        enable(self.start, false);
        enable(self.cancel_btn, true);
        progress_set(self.bar, 0);
        set_text(self.status, m!("Обработка…", "Working...", tr: "İşleniyor...", tw: "處理中…"));
        let hwnd_i = self.hwnd as isize;
        let cancel = self.cancel.clone();
        thread::spawn(move || convert_job::run(hwnd_i as HWND, sel, opt, cancel));
    }
}

impl Page for ConvertPage {
    fn create(&mut self, h: HWND) {
        self.hwnd = h;
        let list_style = LBS_NOTIFY as u32 | LBS_EXTENDEDSEL as u32 | LBS_NOINTEGRALHEIGHT as u32 | WS_HSCROLL;
        self.list = listbox(h, LIST, list_style);
        self.add = button(h, m!("Добавить файлы...", "Add files...", tr: "Dosya ekle...", tw: "新增檔案…"), false, ADD);
        self.clear = button(h, m!("Очистить", "Clear", tr: "Temizle", tw: "清除"), false, CLEAR);
        self.l_fmt = label(h, m!("Целевой формат", "Target format", tr: "Hedef biçim", tw: "目標格式"));
        // filled from the detected file types by `refill`
        self.fmt = combo(h, FMT, &[]);
        self.l_q = label(h, m!("Качество (1-100)", "Quality (1-100)", tr: "Kalite (1-100)", tw: "品質 (1-100)"));
        self.qlabel = label(h, "92");
        self.quality = track(h, QUALITY, 1, 100, 92);
        self.l_enc = label(h, m!("Кодировка текста", "Text encoding", tr: "Metin kodlaması", tw: "文字編碼"));
        self.enc = combo(h, ENC, codec::ENCODINGS);
        self.l_bg = label(h, m!("Фон (RRGGBB)", "Background (RRGGBB)", tr: "Arka plan (RRGGBB)", tw: "背景 (RRGGBB)"));
        self.bg = edit(h, "FFFFFF", BG);
        self.l_out = label(h, m!("Папка вывода (пусто = рядом с файлом)", "Output folder (empty = beside source)", tr: "Çıktı klasörü (boş = kaynağın yanına)", tw: "輸出資料夾（空白＝與來源同資料夾）"));
        self.out = edit(h, "", OUT);
        self.browse = button(h, m!("Обзор...", "Browse...", tr: "Gözat...", tw: "瀏覽..."), false, BROWSE);
        self.over = checkbox(h, m!("Перезаписывать существующие файлы", "Overwrite existing files", tr: "Mevcut dosyaların üzerine yaz", tw: "覆寫現有檔案"), OVER);
        self.start = button(h, m!("Начать", "Start", tr: "Başlat", tw: "開始"), true, START);
        self.cancel_btn = button(h, m!("Отмена", "Cancel", tr: "İptal", tw: "取消"), false, CANCEL);
        enable(self.cancel_btn, false);
        self.bar = progress(h, BAR);
        self.status = label(h, "");
    }

    fn layout(&mut self, w: i32, h: i32) {
        let m = px(12);
        let status_y = h - m - px(20);
        let row_y = status_y - px(6) - px(18) - px(8) - px(30);
        let rw = px(340);
        let rx = w - m - rw;
        let list_w = (rx - px(16) - m).max(px(120));
        let list_h = (row_y - px(12) - m).max(px(60));
        place(self.list, m, m, list_w, list_h);
        place(self.add, rx, m, px(150), px(30));
        place(self.clear, rx + px(158), m, px(100), px(30));
        let mut y = m + px(42);
        place(self.l_fmt, rx, y, rw, px(18));
        place(self.fmt, rx, y + px(20), px(240), px(260));
        y += px(64);
        place(self.l_q, rx, y, px(140), px(18));
        place(self.qlabel, rx + px(150), y, px(60), px(18));
        place(self.quality, rx, y + px(18), px(270), px(30));
        y += px(58);
        place(self.l_enc, rx, y, rw, px(18));
        place(self.enc, rx, y + px(20), px(180), px(160));
        y += px(64);
        place(self.l_bg, rx, y, rw, px(18));
        place(self.bg, rx, y + px(20), px(110), px(24));
        y += px(54);
        place(self.l_out, rx, y, rw, px(18));
        place(self.out, rx, y + px(20), rw - px(100), px(24));
        place(self.browse, rx + rw - px(92), y + px(18), px(92), px(28));
        y += px(56);
        place(self.over, rx, y, rw, px(22));
        place(self.start, m, row_y, px(130), px(30));
        place(self.cancel_btn, m + px(140), row_y, px(100), px(30));
        place(self.bar, m + px(260), row_y + px(6), (w - 2 * m - px(260)).max(px(80)), px(18));
        place(self.status, m, status_y, w - 2 * m, px(20));
    }

    fn command(&mut self, id: usize, code: u16) {
        let clicked = code == BN_CLICKED as u16;
        match id {
            ADD if clicked => {
                let filter = m!("Все файлы|*.*", "All files|*.*", tr: "Tüm dosyalar|*.*", tw: "所有檔案|*.*");
                let title = m!("Добавить файлы", "Add files", tr: "Dosya ekle", tw: "新增檔案");
                let files = open_files(self.hwnd, title, filter);
                self.add_paths(files);
            }
            LIST if code == LBN_SELCHANGE as u16 => self.refill(),
            CLEAR if clicked => {
                list_clear(self.list);
                self.files.clear();
                self.visible.clear();
                send(self.fmt, CB_RESETCONTENT, 0, 0);
                enable(self.start, false);
                set_text(self.status, "");
                progress_set(self.bar, 0);
            }
            BROWSE if clicked => {
                let title = m!("Папка вывода", "Output folder", tr: "Çıktı klasörü", tw: "輸出資料夾");
                if let Some(d) = pick_folder(self.hwnd, title) {
                    set_text(self.out, &d.display().to_string());
                }
            }
            START if clicked => self.start_job(),
            CANCEL if clicked => {
                if self.busy {
                    self.cancel.store(true, Ordering::SeqCst);
                    set_text(self.status, m!("Отмена…", "Cancelling...", tr: "İptal ediliyor...", tw: "正在取消…"));
                }
            }
            _ => {}
        }
    }

    fn hscroll(&mut self, id: i32, _code: u32, _pos: i32) {
        if id == QUALITY as i32 {
            let v = track_pos(self.quality);
            set_text(self.qlabel, &v.to_string());
        }
    }

    fn drop_files(&mut self, files: Vec<PathBuf>) {
        self.add_paths(files);
    }

    fn thread_msg(&mut self, msg: u32, wp: usize, lp: isize) {
        if msg == WM_JOB_PROGRESS {
            progress_set(self.bar, wp);
            set_text(self.status, &format!("{}%", wp / 10));
        } else if msg == WM_JOB_DONE {
            let r = take_done(lp);
            self.busy = false;
            enable(self.start, !self.visible.is_empty());
            enable(self.cancel_btn, false);
            progress_set(self.bar, 0);
            match r {
                Ok(s) => set_text(self.status, &s),
                Err(e) if e == "cancelled" => set_text(self.status, m!("Отменено", "Cancelled", tr: "İptal edildi", tw: "已取消")),
                Err(e) => {
                    set_text(self.status, m!("Ошибка", "Failed", tr: "Başarısız", tw: "失敗"));
                    error(self.hwnd, &e);
                }
            }
        }
    }
}
