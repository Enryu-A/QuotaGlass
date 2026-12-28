//! Text through GDI, drawn four times too large and averaged down, so strokes come out smooth instead of
//! snapped to the pixel grid. GDI is already part of every Windows program; DirectWrite would load far more.

use crate::paint::{Font, Mask, Run, Type};
use crate::system::wide;
use std::collections::{BTreeSet, HashMap};
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::SIZE;
use windows_sys::Win32::Graphics::Gdi::*;

const FINER: usize = 4;

pub struct Fonts {
    dc: HDC,
    fonts: HashMap<(Font, i32, bool), HFONT>,
    menu: bool,
    /// One deduplicated per-script set for the real menu, shared across every
    /// cached face/size; no font enumeration and no checks on individual rows.
    menu_glyphs: [Vec<u16>; 2],
}

impl Default for Fonts {
    fn default() -> Self {
        Self { dc: unsafe { CreateCompatibleDC(null_mut()) }, fonts: HashMap::new(), menu: false, menu_glyphs: Default::default() }
    }
}

impl Drop for Fonts {
    fn drop(&mut self) {
        unsafe {
            DeleteDC(self.dc);
            for font in self.fonts.values() {
                DeleteObject(*font);
            }
        }
    }
}

impl Fonts {
    /// The compact menu uses the modern UI text families without changing
    /// any of the established typography on the quota card.
    pub(crate) fn menu<'a>(labels: impl IntoIterator<Item = &'a str>) -> Self {
        let mut fonts = Self::default();
        fonts.menu = true;
        fonts.menu_glyphs = collect_menu_glyphs(labels);
        fonts
    }

    fn font(&mut self, font: Font, height: i32, latin: bool) -> HFONT {
        let (dc, menu, required) = (self.dc, self.menu, &self.menu_glyphs[usize::from(latin)]);
        *self.fonts.entry((font, height, latin)).or_insert_with(|| {
            let (names, weight): (&[&str], i32) = if menu {
                let faces: &[&str] = if latin {
                    &["Segoe UI Variable Text", "Segoe UI Variable", "Segoe UI"]
                } else {
                    &["Noto Sans SC", "DengXian", "等线", "Microsoft YaHei UI", "微软雅黑 UI", "Microsoft YaHei", "微软雅黑", "SimHei", "Segoe UI"]
                };
                (faces, if font == Font::Strong { 600 } else { 400 })
            } else { match font {
                Font::Text => (&["Microsoft YaHei UI", "Microsoft YaHei", "Segoe UI"], 400),
                Font::Strong => (&["Microsoft YaHei UI", "Microsoft YaHei", "Segoe UI"], 700),
                Font::Number => (&["Segoe UI Variable Display Semib", "Segoe UI Semibold", "Segoe UI"], 600),
            } };
            let make = |name: &str| unsafe {
                CreateFontW(
                    -height, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET as u32, OUT_TT_PRECIS as u32,
                    CLIP_DEFAULT_PRECIS as u32, ANTIALIASED_QUALITY as u32, 0, wide(name).as_ptr(),
                )
            };
            let candidates = if menu { names } else { &names[..names.len() - 1] };
            for name in candidates {
                // GDI quietly swaps in another face when one is missing, so ask which it chose.
                let font = make(name);
                if font.is_null() { continue }
                let old = unsafe { SelectObject(dc, font) };
                if old.is_null() || old as isize == -1 {
                    unsafe { DeleteObject(font); }
                    continue;
                }
                let mut face = [0u16; 64];
                let length = unsafe { GetTextFaceW(dc, face.len() as i32, face.as_mut_ptr()) };
                let accepted = if menu {
                    // GDI may silently map an absent family to Song/another
                    // face. Validate the selected family and actual glyphs,
                    // then cache successful handles as before. No downloads.
                    let end = face.iter().position(|&c| c == 0).unwrap_or(face.len());
                    length > 0 && matches_menu_weight(name, &String::from_utf16_lossy(&face[..end]), weight == 600)
                        && unsafe { has_glyphs(dc, required) }
                } else {
                    // Preserve established quota-card selection unchanged.
                    String::from_utf16_lossy(&face[..length.max(1) as usize - 1]).eq_ignore_ascii_case(name)
                };
                if accepted { return font }
                unsafe {
                    SelectObject(dc, old);
                    DeleteObject(font);
                }
            }
            // The native Windows menu, not a silent wrong-family substitute,
            // is the fallback if the custom menu cannot obtain a usable face.
            if menu { null_mut() } else { make(names[names.len() - 1]) }
        })
    }

    /// How far one piece and the room behind it reach, and where in it each letter starts if they do not simply follow each other.
    fn measure(&mut self, run: &Run, handle: HFONT, height: f64) -> Piece {
        let letters: Vec<u16> = run.text.encode_utf16().collect();
        let mut size = SIZE::default();
        let mut metrics = TEXTMETRICW::default();
        unsafe {
            SelectObject(self.dc, handle);
            GetTextExtentPoint32W(self.dc, letters.as_ptr(), letters.len() as i32, &mut size);
            GetTextMetricsW(self.dc, &mut metrics);
        }
        let mut starts = Vec::new();
        if run.font == Font::Number {
            // Segoe's numbers are all equally wide, and GDI cannot ask for its others.
            let most = (0.05 * height).round() as i32;
            size.cx = 0;
            for letter in &letters {
                let mut wide = ABC::default();
                if unsafe { GetCharABCWidthsW(self.dc, *letter as u32, *letter as u32, &mut wide) } == 0 {
                    unsafe { GetTextExtentPoint32W(self.dc, letter, 1, &mut size) };
                    size.cx = letters.len() as i32 * size.cx;
                    starts.clear();
                    break;
                }
                let before = wide.abcA.min(most);
                starts.push(size.cx + before - wide.abcA);
                size.cx += before + wide.abcB as i32 + wide.abcC.min(most);
            }
        }
        Piece { letters, handle, starts, width: size.cx, up: metrics.tmAscent, down: metrics.tmDescent }
    }

    fn fine(&mut self, line: &[Run], pixels: f64) -> Mask {
        let nothing = Mask { width: 0, height: 0, data: Vec::new(), base: 0 };
        let height = pixels * FINER as f64;
        let scripts;
        let line = if self.menu {
            scripts = menu_runs(line);
            scripts.as_slice()
        } else { line };
        let mut pieces = Vec::new();
        for run in line {
            let latin = self.menu && run.text.chars().next().is_some_and(latin_script);
            let handle = self.font(run.font, (height * run.size).round() as i32, latin);
            if self.menu {
                if handle.is_null() { return nothing }
                let selected = unsafe { SelectObject(self.dc, handle) };
                if selected.is_null() || selected as isize == -1 { return nothing }
            }
            pieces.push(self.measure(run, handle, height * run.size));
        }
        let after = |run: &Run| (run.after * height).round() as i32;
        let across: i32 = pieces.iter().zip(line).map(|(p, run)| p.width + after(run)).sum();
        // The letters stand on the edge of a pixel, or they would blur.
        let base = pieces.iter().map(|p| p.up).max().unwrap_or(0).max(0) as usize;
        let base = base.div_ceil(FINER);
        let below = pieces.iter().map(|p| p.down).max().unwrap_or(0).max(0) as usize;
        let (width, height) = ((across.max(0) as usize).div_ceil(FINER), base + below.div_ceil(FINER));
        if width == 0 || height == 0 {
            return nothing;
        }
        let Some(picture) = Picture::new(width * FINER, height * FINER) else { return nothing };
        let mut data = vec![0u8; width * height];
        unsafe {
            let old = SelectObject(self.dc, picture.bitmap);
            SetBkMode(self.dc, TRANSPARENT as i32);
            SetTextAlign(self.dc, TA_BASELINE);
            let (mut x, y) = (0, (base * FINER) as i32);
            for (piece, run) in pieces.iter().zip(line) {
                SelectObject(self.dc, piece.handle);
                SetTextColor(self.dc, (run.alpha * 255.0).round() as u32 * 0x01_0101);
                if piece.starts.is_empty() {
                    TextOutW(self.dc, x, y, piece.letters.as_ptr(), piece.letters.len() as i32);
                }
                for (letter, start) in piece.letters.iter().zip(&piece.starts) {
                    TextOutW(self.dc, x + start, y, letter, 1);
                }
                x += piece.width + after(run);
            }
            GdiFlush();
            SelectObject(self.dc, old);
        }
        let fine = picture.pixels();
        for (i, out) in data.iter_mut().enumerate() {
            let (x, y) = (i % width * FINER, i / width * FINER);
            let sum: u32 = (0..FINER * FINER).map(|k| fine[(y + k / FINER) * width * FINER + x + k % FINER][1] as u32).sum();
            *out = (sum / (FINER * FINER) as u32) as u8;
        }
        Mask { width, height, data, base }
    }
}

fn collect_menu_glyphs<'a>(labels: impl IntoIterator<Item = &'a str>) -> [Vec<u16>; 2] {
    let mut sets: [BTreeSet<char>; 2] = Default::default();
    for label in labels.into_iter().chain(std::iter::once("额度 QuotaGlass")) {
        for c in label.chars().filter(|c| !c.is_control()) {
            sets[usize::from(latin_script(c))].insert(c);
        }
    }
    sets.map(|set| set.into_iter().collect::<String>().encode_utf16().collect())
}

fn same_menu_family(requested: &str, selected: &str) -> bool {
    requested.eq_ignore_ascii_case(selected) ||
        matches!(requested, "Noto Sans SC") && selected.eq_ignore_ascii_case("Noto Sans SC Regular") ||
        matches!(requested, "DengXian" | "等线") && (selected.eq_ignore_ascii_case("DengXian") || selected == "等线") ||
        matches!(requested, "Microsoft YaHei UI" | "微软雅黑 UI") && (selected.eq_ignore_ascii_case("Microsoft YaHei UI") || selected == "微软雅黑 UI") ||
        matches!(requested, "Microsoft YaHei" | "微软雅黑") && (selected.eq_ignore_ascii_case("Microsoft YaHei") || selected == "微软雅黑") ||
        requested.eq_ignore_ascii_case("SimHei") && selected == "黑体"
}

// Some GDI versions return the variable family's name for every requested
// weight, others report the selected named face. Accept named strong variants
// only for headings; regular menu labels cannot silently become Medium/Bold.
fn matches_menu_weight(requested: &str, selected: &str, strong: bool) -> bool {
    same_menu_family(requested, selected) || strong && (
        requested == "Noto Sans SC" && ["Noto Sans SC Medium", "Noto Sans SC Semibold", "Noto Sans SC Bold"].iter().any(|face| selected.eq_ignore_ascii_case(face)) ||
        matches!(requested, "DengXian" | "等线") && (selected.eq_ignore_ascii_case("DengXian Bold") || selected == "等线 Bold") ||
        matches!(requested, "Microsoft YaHei UI" | "微软雅黑 UI") && selected.eq_ignore_ascii_case("Microsoft YaHei UI Bold") ||
        matches!(requested, "Microsoft YaHei" | "微软雅黑") && selected.eq_ignore_ascii_case("Microsoft YaHei Bold") ||
        requested == "Segoe UI Variable Text" && selected.eq_ignore_ascii_case("Segoe UI Variable Text Semibold") ||
        requested == "Segoe UI Variable" && selected.eq_ignore_ascii_case("Segoe UI Variable Semibold") ||
        requested == "Segoe UI" && selected.eq_ignore_ascii_case("Segoe UI Semibold")
    )
}

unsafe fn has_glyphs(dc: HDC, required: &[u16]) -> bool {
    if required.is_empty() { return true }
    let mut glyphs = vec![0xffff; required.len()];
    GetGlyphIndicesW(dc, required.as_ptr(), required.len() as i32, glyphs.as_mut_ptr(), GGI_MARK_NONEXISTING_GLYPHS) != u32::MAX &&
        glyphs.iter().all(|&g| g != 0xffff)
}

fn latin_script(c: char) -> bool {
    !matches!(c as u32, 0x2e80..=0x9fff | 0xf900..=0xfaff | 0xff00..=0xffef | 0x20000..=0x3134f)
}

fn menu_runs<'a>(line: &[Run<'a>]) -> Vec<Run<'a>> {
    let mut out = Vec::new();
    for run in line {
        let mut from = 0;
        let mut script = run.text.chars().next().map(latin_script);
        for (i, c) in run.text.char_indices() {
            if script != Some(latin_script(c)) {
                out.push(Run { text: &run.text[from..i], after: 0.0, ..*run });
                from = i;
                script = Some(latin_script(c));
            }
        }
        if from < run.text.len() {
            out.push(Run { text: &run.text[from..], ..*run });
        }
    }
    out
}

/// One piece of a line, measured in fine pixels.
struct Piece {
    letters: Vec<u16>,
    handle: HFONT,
    starts: Vec<i32>,
    width: i32,
    up: i32,
    down: i32,
}

impl Type for Fonts {
    fn draw(&mut self, line: &[Run], pixels: f64) -> Mask {
        self.fine(line, pixels)
    }

    fn forget(&mut self) {
        let menu = self.menu;
        let glyphs = std::mem::take(&mut self.menu_glyphs);
        *self = Self::default();
        self.menu = menu;
        self.menu_glyphs = glyphs;
    }
}

/// A 32-bit bitmap whose pixels can be reached directly, top row first.
pub struct Picture {
    pub bitmap: HBITMAP,
    bits: *mut [u8; 4],
    pub width: usize,
    pub height: usize,
}

impl Picture {
    pub fn new(width: usize, height: usize) -> Option<Self> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                biHeight: -(height as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = null_mut();
        let bitmap = unsafe { CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0) };
        (!bitmap.is_null() && !bits.is_null()).then(|| Self { bitmap, bits: bits.cast(), width, height })
    }

    pub fn pixels(&self) -> &[[u8; 4]] {
        unsafe { std::slice::from_raw_parts(self.bits, self.width * self.height) }
    }

    pub fn pixels_mut(&mut self) -> &mut [[u8; 4]] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, self.width * self.height) }
    }
}

impl Drop for Picture {
    fn drop(&mut self) {
        unsafe { DeleteObject(self.bitmap) };
    }
}

#[cfg(test)]
mod menu_tests {
    use super::*;
    #[test]
    fn menu_families_reject_unrelated_gdi_substitution() {
        assert!(same_menu_family("Noto Sans SC", "Noto Sans SC"));
        assert!(same_menu_family("Noto Sans SC", "Noto Sans SC Regular"));
        assert!(!same_menu_family("Noto Sans SC", "宋体"));
        assert!(!same_menu_family("Noto Sans SC", "Noto Sans SC Medium"));
        assert!(!matches_menu_weight("Noto Sans SC", "Noto Sans SC Medium", false));
        assert!(matches_menu_weight("Noto Sans SC", "Noto Sans SC Semibold", true));
        assert!(!matches_menu_weight("Noto Sans SC", "宋体", true));
        assert!(same_menu_family("DengXian", "等线"));
        assert!(same_menu_family("Microsoft YaHei UI", "微软雅黑 UI"));
        assert!(!same_menu_family("Microsoft YaHei UI", "Microsoft YaHei"));
    }

    #[test]
    fn only_actual_deduplicated_menu_glyphs_are_needed_per_script() {
        let glyphs = collect_menu_glyphs(["额度额度", "Noto 400", "轮盘（空）", "F5"]);
        let cjk = String::from_utf16(&glyphs[0]).unwrap();
        let latin = String::from_utf16(&glyphs[1]).unwrap();
        assert!(cjk.contains('额') && cjk.contains('轮') && cjk.contains('（'));
        assert_eq!(cjk.matches('额').count(), 1);
        assert!(latin.contains('N') && latin.contains('F') && latin.contains('5'));
        assert!(!latin.contains('轮') && !cjk.contains('N'));
    }

    #[test]
    fn native_menu_selects_a_verified_local_font_without_requiring_noto() {
        // These labels cover the actual menu's scripts and uncommon option
        // characters. Keep the test useful on systems without an optional
        // CJK font while reporting the exact production selection on QA.
        let sample = "一三上两个中主亮人仅他仪件体保偏光公其冰净准出到刷前动午半即口只号同启告和咖四圆在墨复外夜大天好字存安实家宽小尾局屿岩川布底度开当志态恢感持换接推提放数新方日时显景晴暂暖更机极查标栏案桌梅森槟樱橙没浅海淡深灰点烟然特状玫环玻珀珊琥瑚瑰璃白的盘看示秒稍空窗立等简粉紫红纯纸组绯绿置翠翡背自色花草荐荷蓝薄薰藏虹衣表装褐观认设轮还连退适透配醒重金银阳隐雾霓青静靛面音题颜额香黄黑默鼠（）";
        let mut fonts = Fonts::menu([sample, "QuotaGlass Codex Claude Antigravity Gemini F5 0123456789 80%"]);
        for (weight, pixels) in [(Font::Text, 15.0), (Font::Strong, 15.5)] {
            for latin in [false, true] {
                let handle = fonts.font(weight, (pixels * FINER as f64).round() as i32, latin);
                if handle.is_null() {
                    // A Windows installation without a usable font for some
                    // script intentionally uses the native menu instead.
                    eprintln!("production menu {:?} {}: native fallback", weight, if latin { "Latin" } else { "CJK" });
                    continue;
                }
                let mut face = [0u16; 64];
                unsafe {
                    let old = SelectObject(fonts.dc, handle);
                    assert!(!old.is_null() && old as isize != -1);
                    assert!(GetTextFaceW(fonts.dc, face.len() as i32, face.as_mut_ptr()) > 0);
                }
                let selected = String::from_utf16_lossy(&face[..face.iter().position(|c| *c == 0).unwrap_or(face.len())]);
                let covered = unsafe { has_glyphs(fonts.dc, &fonts.menu_glyphs[usize::from(latin)]) };
                eprintln!("production menu {:?} {} face: {}, direct coverage: {}", weight, if latin { "Latin" } else { "CJK" }, selected, covered);
                assert!(covered, "custom menu may only use an actually verified family with all required glyphs");
            }
        }
    }

    #[test]
    fn mixed_menu_text_keeps_cjk_and_latin_runs_without_dropping_punctuation() {
        let r = Run { text: "接上 Claude Code 状态栏（23–8）", font: Font::Text, size: 1.0, after: 0.1, alpha: 1.0 };
        let runs = menu_runs(&[r]);
        assert_eq!(runs.iter().map(|r| r.text).collect::<String>(), r.text);
        assert_eq!(runs.iter().map(|r| r.text).collect::<Vec<_>>(), ["接上", " Claude Code ", "状态栏（", "23–8", "）"]);
        assert!(runs[..runs.len() - 1].iter().all(|r| r.after == 0.0));
        assert_eq!(runs.last().unwrap().after, 0.1);
    }
}
