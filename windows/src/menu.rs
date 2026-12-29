//! One real, transparent, layered context-menu window. The unchanged HMENU is
//! the source of commands and the accessibility fallback. A single in-place
//! page stack avoids the old chains of boxy Windows submenu windows.

use crate::paint::{Backdrop, Canvas, Font, Mask, Outline, Run, Type};
use crate::system::{self, Screen};
use crate::text::{Fonts, Picture};
use std::cell::Cell;
use std::collections::HashMap;
use std::ptr::{null, null_mut};
use windows_sys::core::w;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Accessibility::{HIGHCONTRASTW, HCF_HIGHCONTRASTON};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const CLASS: *const u16 = w!("QuotaGlassMenu");
const TITLE: *const u16 = w!("QuotaGlass context menu");
const RADIUS: f64 = 18.0;
const SHADOW: f64 = 24.0;
const PADDING: f64 = 10.0;
const ROW: f64 = 30.0;
const GAP: f64 = 5.0;
const HEADER: f64 = 36.0;
const WIDTH: f64 = 236.0;

const TEXT: [f64; 3] = [0.91, 0.94, 0.97];
const SECONDARY: [f64; 3] = [0.68, 0.73, 0.80];
const DISABLED: [f64; 3] = [0.52, 0.57, 0.64];
const MARK: [f64; 3] = [0.72, 0.84, 0.96];
const HOVER: [f64; 3] = [0.205, 0.265, 0.355];

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static ARMED: Cell<bool> = const { Cell::new(false) };
    static CANCELED: Cell<bool> = const { Cell::new(false) };
}

#[derive(Clone, Debug, Default)]
struct Item {
    label: String,
    shortcut: String,
    command: u32,
    child: Option<usize>,
    enabled: bool,
    checked: bool,
    separator: bool,
}

impl Item {
    fn height(&self) -> f64 { if self.separator { GAP } else { ROW } }
}

#[derive(Default)]
struct Page {
    title: String,
    items: Vec<Item>,
}

/// Read the real menu tree, without changing a command, check, disabled state
/// or accessibility attribute. On any failure the original native menu remains.
unsafe fn read_page(menu: HMENU, title: String, pages: &mut Vec<Page>) -> Option<usize> {
    let count = GetMenuItemCount(menu);
    if count < 0 { return None }
    let page = pages.len();
    pages.push(Page::default());
    let mut items = Vec::with_capacity(count as usize);
    for index in 0..count as u32 {
        let mut info = MENUITEMINFOW {
            cbSize: size_of::<MENUITEMINFOW>() as u32,
            fMask: MIIM_FTYPE | MIIM_STATE | MIIM_ID | MIIM_SUBMENU | MIIM_STRING,
            ..Default::default()
        };
        if GetMenuItemInfoW(menu, index, 1, &mut info) == 0 { return None }
        if info.fType & MFT_SEPARATOR != 0 {
            items.push(Item { separator: true, ..Default::default() });
            continue;
        }
        let mut text = vec![0u16; info.cch as usize + 1];
        info.dwTypeData = text.as_mut_ptr();
        info.cch = text.len() as u32;
        if GetMenuItemInfoW(menu, index, 1, &mut info) == 0 { return None }
        let text = String::from_utf16_lossy(&text[..info.cch as usize]);
        let (label, shortcut) = text.split_once('\t').unwrap_or((&text, ""));
        let child = if info.hSubMenu.is_null() { None } else {
            Some(read_page(info.hSubMenu, label.to_owned(), pages)?)
        };
        items.push(Item {
            label: label.to_owned(), shortcut: shortcut.to_owned(), command: info.wID, child,
            enabled: info.fState & (MFS_DISABLED | MFS_GRAYED) == 0,
            checked: info.fState & MFS_CHECKED != 0, separator: false,
        });
    }
    pages[page] = Page { title, items };
    Some(page)
}

impl Page {
    fn header(&self) -> f64 { if self.title.is_empty() { 0.0 } else { HEADER } }
    fn total(&self) -> f64 { self.items.iter().map(Item::height).sum() }
    fn first(&self) -> Option<usize> { self.items.iter().position(|i| !i.separator) }
    fn width(&self, max: f64) -> f64 {
        // Fixed, compact root. Only longer option pages grow, not the primary menu.
        let words = |s: &str| s.chars().map(|c| if c.is_ascii() { 7.5 } else { 15.0 }).sum::<f64>();
        let label = self.items.iter().filter(|i| !i.separator)
            .map(|i| words(&i.label) + words(&i.shortcut) + if i.shortcut.is_empty() { 63.0 } else { 78.0 })
            .fold(words(&self.title) + 58.0, f64::max);
        WIDTH.max(label).min(max)
    }
    fn height(&self, max: f64) -> f64 { (2.0 * PADDING + self.header() + self.total()).min(max) }
    fn room(&self, height: f64) -> f64 { (height - 2.0 * PADDING - self.header()).max(0.0) }
    fn last_scroll(&self, room: f64) -> usize {
        let mut used = 0.0;
        let mut first = self.items.len();
        while first > 0 && used + self.items[first - 1].height() <= room {
            first -= 1;
            used += self.items[first].height();
        }
        first.min(self.items.len().saturating_sub(1))
    }
    fn shown(&self, from: usize, room: f64) -> Vec<(usize, f64, f64)> {
        let mut y = PADDING + self.header();
        let end = y + room + 0.001;
        let mut shown = Vec::new();
        for (index, item) in self.items.iter().enumerate().skip(from) {
            let bottom = y + item.height();
            if bottom > end { break }
            shown.push((index, y, bottom));
            y = bottom;
        }
        shown
    }
}

#[derive(Clone, Copy)]
struct Cursor {
    page: usize,
    focus: Option<usize>,
    scroll: usize,
}

struct Navigation {
    pages: Vec<Page>,
    stack: Vec<Cursor>,
}

#[derive(Debug, PartialEq, Eq)]
enum Selection { None, Page, Command(u32) }

impl Navigation {
    fn new(pages: Vec<Page>) -> Self {
        Self { pages, stack: vec![Cursor { page: 0, focus: None, scroll: 0 }] }
    }
    fn cursor(&self) -> Cursor { *self.stack.last().unwrap() }
    fn current(&self) -> &Page { &self.pages[self.cursor().page] }
    fn focus(&mut self, focus: Option<usize>) { self.stack.last_mut().unwrap().focus = focus; }
    fn moved(&mut self, backwards: bool, edge: bool, height: f64) {
        let current = self.cursor();
        let options: Vec<_> = self.current().items.iter().enumerate().filter(|(_, row)| !row.separator).map(|(i, _)| i).collect();
        if options.is_empty() { return }
        let at = current.focus.and_then(|f| options.iter().position(|i| *i == f));
        let next = if edge || at.is_none() {
            if backwards { options.len() - 1 } else { 0 }
        } else {
            (at.unwrap() + if backwards { options.len() - 1 } else { 1 }) % options.len()
        };
        self.focus(Some(options[next]));
        self.reveal(height);
    }
    fn reveal(&mut self, height: f64) {
        let current = self.cursor();
        let Some(focus) = current.focus else { return };
        let page = self.current();
        let room = page.room(height);
        let mut scroll = current.scroll.min(focus);
        while scroll < focus && page.shown(scroll, room).last().is_none_or(|(i, _, _)| *i < focus) {
            scroll += 1;
        }
        self.stack.last_mut().unwrap().scroll = scroll.min(page.last_scroll(room));
    }
    fn scroll(&mut self, steps: i32, height: f64) {
        let max = self.current().last_scroll(self.current().room(height));
        let next = (self.cursor().scroll as i32 + steps).clamp(0, max as i32) as usize;
        if next != self.cursor().scroll {
            let current = self.stack.last_mut().unwrap();
            current.scroll = next;
            current.focus = None;
        }
    }
    fn enter(&mut self, index: usize, child_only: bool) -> Selection {
        let Some(item) = self.current().items.get(index) else { return Selection::None };
        if item.separator || !item.enabled { return Selection::None }
        if let Some(child) = item.child {
            self.focus(Some(index));
            self.stack.push(Cursor { page: child, focus: self.pages[child].first(), scroll: 0 });
            Selection::Page
        } else if !child_only && item.command > 0 {
            Selection::Command(item.command)
        } else { Selection::None }
    }
    fn back(&mut self) -> bool {
        if self.stack.len() == 1 { false } else { self.stack.pop(); true }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hit { Outside, Empty, Back, Row(usize) }

#[derive(Clone, Copy)]
struct Placement {
    left: i32, top: i32, width: f64, height: f64, scale: f64,
}
impl Placement {
    fn margin(self) -> i32 { (SHADOW * self.scale).ceil() as i32 }
    fn outer(self) -> (i32, i32) { (self.left - self.margin(), self.top - self.margin()) }
    fn size(self) -> (usize, usize) {
        (((self.width * self.scale).round() as i32 + 2 * self.margin()) as usize,
         ((self.height * self.scale).round() as i32 + 2 * self.margin()) as usize)
    }
    fn local(self, at: POINT) -> (f64, f64) {
        ((at.x - self.left) as f64 / self.scale, (at.y - self.top) as f64 / self.scale)
    }
}

struct Positioner { screen: Screen, root: (i32, i32) }

impl Positioner {
    fn limit(screen: Screen) -> (f64, f64) {
        let inset = 2.0 * SHADOW + 12.0;
        ((screen.work.right - screen.work.left) as f64 / screen.scale - inset,
         (screen.work.bottom - screen.work.top) as f64 / screen.scale - inset)
    }
    fn new(screen: Screen, at: POINT, root: &Page) -> Option<Self> {
        let (mw, mh) = Self::limit(screen);
        if mw < 168.0 || mh < 120.0 { return None }
        let px = |v: f64| (v * screen.scale).round() as i32;
        let (width, height) = (px(root.width(mw)), px(root.height(mh)));
        let margin = px(SHADOW + 5.0);
        // Prefer just beyond the pointer; flip to the opposite side if needed.
        let x = if at.x + width + margin + px(5.0) <= screen.work.right { at.x + px(5.0) } else { at.x - width - px(5.0) };
        let y = if at.y + height + margin + px(5.0) <= screen.work.bottom { at.y + px(5.0) } else { at.y - height - px(5.0) };
        Some(Self { screen, root: (x, y) })
    }
    fn page(&self, page: &Page) -> Placement {
        let (mw, mh) = Self::limit(self.screen);
        let (width, height) = (page.width(mw), page.height(mh));
        let px = |v: f64| (v * self.screen.scale).round() as i32;
        let margin = px(SHADOW + 5.0);
        let work = self.screen.work;
        Placement {
            left: self.root.0.clamp(work.left + margin, work.right - margin - px(width)),
            top: self.root.1.clamp(work.top + margin, work.bottom - margin - px(height)),
            width, height, scale: self.screen.scale,
        }
    }
}

/// The one low-resolution wallpaper sample needed for every page. Captured
/// before the menu exists, so changing page never frosts itself into the glass.
struct Frost { picture: Option<Backdrop>, origin: (i32, i32) }

impl Frost {
    fn new(positions: &Positioner, pages: &[Page]) -> Self {
        let mut bounds = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for page in pages {
            let p = positions.page(page);
            let (x, y) = p.outer();
            let (w, h) = p.size();
            bounds = (bounds.0.min(x), bounds.1.min(y), bounds.2.max(x + w as i32), bounds.3.max(y + h as i32));
        }
        let scale = positions.screen.scale;
        let size = ((bounds.2 - bounds.0) as f64 / scale, (bounds.3 - bounds.1) as f64 / scale);
        Self { picture: system::backdrop((bounds.0, bounds.1), size, scale), origin: (bounds.0, bounds.1) }
    }
}

/// Real per-pixel rounded opacity and soft shadow, using the same continuous
/// outline and premultiplied BGRA composition as the quota card. The sample is
/// deliberately softened and mixed in modestly, so white windows stay dark.
fn surface(p: Placement, frost: Option<&Frost>) -> Canvas {
    let (w, h) = p.size();
    let mut canvas = Canvas::new(w, h);
    let outline = Outline::new((p.width, p.height), RADIUS);
    let margin = p.margin() as f64;
    let (left, top) = p.outer();
    for row in 0..h {
        let y = (row as f64 + 0.5 - margin) / p.scale;
        let down = (y / p.height.max(1.0)).clamp(0.0, 1.0);
        for col in 0..w {
            let x = (col as f64 + 0.5 - margin) / p.scale;
            let (inside, normal) = outline.at(x, y);
            let cover = (inside * p.scale + 0.5).clamp(0.0, 1.0);
            if cover < 1.0 {
                let distance = outline.at(x, y - 5.0).0;
                let soft = (1.0 + distance / 21.0).clamp(0.0, 1.0);
                let shadow = 0.22 * soft * soft * (1.0 - cover);
                if shadow > 0.0 { canvas.blend(col, row, [0.012, 0.016, 0.024], shadow); }
            }
            if cover <= 0.0 { continue }
            let local = frost.and_then(|f| f.picture.as_ref().map(|b| {
                b.sample((left - f.origin.0) as f64 / p.scale + x + margin / p.scale,
                         (top - f.origin.1) as f64 / p.scale + y + margin / p.scale)
            })).unwrap_or([0.16, 0.18, 0.22]);
            let grey = local[0] * 0.30 + local[1] * 0.59 + local[2] * 0.11;
            let base = [0.10 - 0.025 * down, 0.125 - 0.030 * down, 0.185 - 0.047 * down];
            let body = std::array::from_fn(|i| base[i] * (1.0 - 0.17) + (grey + (local[i] - grey) * 0.44) * 0.17);
            canvas.blend(col, row, body, cover);
            // Single physical-pixel soft rim. Top-left catches modest light,
            // bottom-right is quieter; no molded bevel or thick bright outline.
            let facing = (-normal.0 * 0.45 - normal.1 * 0.75).clamp(-1.0, 1.0);
            let rim = (0.13 + 0.09 * facing) * (1.0 - (inside * p.scale - 0.45).abs()).clamp(0.0, 1.0) * cover;
            canvas.blend(col, row, [0.79, 0.85, 0.93], rim);
        }
    }
    canvas
}

struct Typography {
    fonts: Fonts,
    masks: HashMap<(String, bool, i32), Mask>,
}
impl Typography {
    fn new(pages: &[Page]) -> Self {
        // Select only installed faces with the glyphs this real command tree
        // needs. Gather them once per popup, not on hover or each text draw.
        let labels = pages.iter().flat_map(|page| {
            std::iter::once(page.title.as_str()).chain(page.items.iter().flat_map(|item| [item.label.as_str(), item.shortcut.as_str()]))
        });
        Self { fonts: Fonts::menu(labels), masks: HashMap::new() }
    }
    fn mask(&mut self, text: &str, strong: bool, pixels: f64) -> &Mask {
        let eighths = (pixels * 8.0).round() as i32;
        self.masks.entry((text.to_owned(), strong, eighths)).or_insert_with(|| {
            self.fonts.draw(&[Run { text, font: if strong { Font::Strong } else { Font::Text }, size: 1.0, after: 0.0, alpha: 1.0 }], eighths as f64 / 8.0)
        })
    }
    fn text(&mut self, canvas: &mut Canvas, text: &str, strong: bool, size: f64,
        (x, y): (f64, f64), right: bool, limit: f64, color: [f64; 3]) {
        if text.is_empty() { return }
        let print = self.mask(text, strong, size);
        let excess = print.width as f64 / limit.max(1.0);
        let print = if excess > 1.0 { self.mask(text, strong, size / excess * 0.99) } else { print };
        let left = if right { x - print.width as f64 } else { x };
        canvas.mask(print, (left.round(), (y - print.height as f64 / 2.0).round()), color, 1.0);
    }
}

/// Short, continuous-radius highlight. No blue rectangle, no separate UI chrome.
fn rounded(canvas: &mut Canvas, p: Placement, (left, top, right, bottom): (f64, f64, f64, f64), radius: f64, color: [f64; 3]) {
    let outline = Outline::new((right - left, bottom - top), radius);
    let m = p.margin() as f64;
    let scale = p.scale;
    let range = |a: f64, b: f64, max: usize| ((a * scale + m - 1.0).floor().max(0.0) as usize)..((b * scale + m + 1.0).ceil() as usize).min(max);
    for y in range(top, bottom, canvas.height) {
        for x in range(left, right, canvas.width) {
            let d = outline.at((x as f64 + 0.5 - m) / scale - left, (y as f64 + 0.5 - m) / scale - top).0;
            let cover = (d * scale + 0.5).clamp(0.0, 1.0);
            if cover > 0.0 { canvas.blend(x, y, color, cover); }
        }
    }
}

fn line(canvas: &mut Canvas, p: Placement, a: (f64, f64), b: (f64, f64), weight: f64, color: [f64; 3], alpha: f64) {
    let point = |(x, y): (f64, f64)| (p.margin() as f64 + x * p.scale, p.margin() as f64 + y * p.scale);
    canvas.stroke(point(a), point(b), weight * p.scale, color, alpha);
}

fn path(canvas: &mut Canvas, p: Placement, center: (f64, f64), points: &[(f64, f64)], color: [f64; 3]) {
    for s in points.windows(2) {
        let abs = |(x, y)| (center.0 + x, center.1 + y);
        line(canvas, p, abs(s[0]), abs(s[1]), 1.35, color, 1.0);
    }
}

/// Original tiny line icons. Nine top-level actions receive a visual anchor;
/// option pages use plain rows and a check or chevron, not icon clutter.
fn root_icon(canvas: &mut Canvas, p: Placement, item: &Item, center: (f64, f64), color: [f64; 3]) {
    let mut draw = |points: &[(f64, f64)]| path(canvas, p, center, points, color);
    let box_path = [(-6.0, -5.0), (6.0, -5.0), (6.0, 5.0), (-6.0, 5.0), (-6.0, -5.0)];
    match (item.command, item.label.as_str()) {
        (1, _) => {
            let circle: Vec<_> = (0..=24).map(|n| {
                let a = (-0.85 + n as f64 / 24.0 * 5.1) as f64;
                (5.7 * a.cos(), 5.7 * a.sin())
            }).collect();
            draw(&circle); draw(&[(3.0, -6.0), (6.0, -5.0), (6.2, -0.7)]);
        }
        (14 | 17, _) => {
            draw(&[(0.0, -7.0), (0.0, 2.0)]);
            draw(&[(-4.0, -2.0), (0.0, 2.0), (4.0, -2.0)]);
            draw(&[(-6.0, 3.0), (-6.0, 6.0), (6.0, 6.0), (6.0, 3.0)]);
        }
        (_, "布局") => { draw(&box_path); draw(&[(-1.5, -5.0), (-1.5, 5.0)]); draw(&[(-1.5, 0.0), (6.0, 0.0)]); }
        (_, "外观") => {
            let circle: Vec<_> = (0..=32).map(|n| { let a = n as f64 / 32.0 * std::f64::consts::TAU; (4.7 * a.cos(), 4.7 * a.sin()) }).collect();
            draw(&circle);
            draw(&[(0.0, -7.5), (0.0, -5.9)]); draw(&[(0.0, 5.9), (0.0, 7.5)]);
            draw(&[(-7.5, 0.0), (-5.9, 0.0)]); draw(&[(5.9, 0.0), (7.5, 0.0)]);
        }
        (_, "显示") => { draw(&box_path); draw(&[(0.0, 5.0), (0.0, 7.0)]); draw(&[(-3.0, 7.0), (3.0, 7.0)]); }
        (_, "偏好设置") => {
            for (y, x) in [(-5.0, -2.5), (0.0, 2.2), (5.0, -0.6)] {
                draw(&[(-7.0, y), (x - 1.3, y)]); draw(&[(x + 1.3, y), (7.0, y)]);
                draw(&[(x, y - 1.8), (x, y + 1.8)]);
            }
        }
        (_, "重置公告") => {
            draw(&box_path); draw(&[(-6.0, -1.5), (6.0, -1.5)]);
            draw(&[(-3.5, -6.7), (-3.5, -3.5)]); draw(&[(3.5, -6.7), (3.5, -3.5)]);
            draw(&[(-2.8, 1.6), (2.8, 1.6)]);
        }
        (15, _) => {
            draw(&[(-5.0, -6.5), (2.0, -6.5), (5.0, -3.5), (5.0, 6.5), (-5.0, 6.5), (-5.0, -6.5)]);
            draw(&[(2.0, -6.5), (2.0, -3.5), (5.0, -3.5)]);
            draw(&[(-2.2, -0.2), (2.0, -0.2)]); draw(&[(-2.2, 2.6), (2.0, 2.6)]);
        }
        (9, _) => {
            draw(&[(1.0, -6.0), (-6.0, -6.0), (-6.0, 6.0), (1.0, 6.0)]);
            draw(&[(-2.5, 0.0), (6.5, 0.0)]); draw(&[(3.0, -3.5), (6.5, 0.0), (3.0, 3.5)]);
        }
        _ => {}
    }
}

fn hit(nav: &Navigation, p: Placement, at: POINT) -> Hit {
    let (x, y) = p.local(at);
    if Outline::new((p.width, p.height), RADIUS).at(x, y).0 < 0.0 { return Hit::Outside }
    let page = nav.current();
    if !(PADDING..p.width - PADDING).contains(&x) { return Hit::Empty }
    if page.header() > 0.0 && (PADDING..PADDING + HEADER).contains(&y) { return Hit::Back }
    for (i, top, bottom) in page.shown(nav.cursor().scroll, page.room(p.height)) {
        if (top..bottom).contains(&y) && !page.items[i].separator { return Hit::Row(i) }
    }
    Hit::Empty
}

fn paint(nav: &Navigation, p: Placement, typeface: &mut Typography, hovered: Hit, base: &Canvas) -> Canvas {
    let mut canvas = base.clone();
    let page = nav.current();
    let root = page.header() == 0.0;
    let at = |x, y| (p.margin() as f64 + x * p.scale, p.margin() as f64 + y * p.scale);
    if !root {
        let y = PADDING + HEADER / 2.0 - 1.0;
        if hovered == Hit::Back { rounded(&mut canvas, p, (PADDING, PADDING, p.width - PADDING, PADDING + HEADER - 3.0), 8.0, HOVER); }
        path(&mut canvas, p, (25.0, y), &[(2.5, -4.5), (-2.0, 0.0), (2.5, 4.5)], SECONDARY);
        typeface.text(&mut canvas, &page.title, true, 15.5 * p.scale, at(44.0, y), false, (p.width - 58.0) * p.scale, TEXT);
        line(&mut canvas, p, (16.0, PADDING + HEADER - 1.0), (p.width - 16.0, PADDING + HEADER - 1.0), 1.0, TEXT, 0.10);
    }
    for (i, top, bottom) in page.shown(nav.cursor().scroll, page.room(p.height)) {
        let item = &page.items[i];
        let y = (top + bottom) / 2.0;
        if item.separator {
            // Whitespace conveys most groups. Keep only the last root separator,
            // and option-page dividers very quiet rather than a fence of rules.
            if !root || i + 2 == page.items.len() {
                line(&mut canvas, p, (17.0, y), (p.width - 17.0, y), 1.0, TEXT, 0.075);
            }
            continue;
        }
        let selected = nav.cursor().focus == Some(i);
        if selected {
            rounded(&mut canvas, p, (PADDING, top + 1.0, p.width - PADDING, bottom - 1.0), 8.0, HOVER);
        }
        let color = if item.enabled { TEXT } else { DISABLED };
        let icon = if !item.enabled { DISABLED } else if selected { MARK } else { SECONDARY };
        if root { root_icon(&mut canvas, p, item, (25.0, y), icon); }
        let x = if root { 44.0 } else { 19.0 };
        let reserved = if item.shortcut.is_empty() { 35.0 } else { 65.0 };
        typeface.text(&mut canvas, &item.label, false, 15.0 * p.scale, at(x, y), false,
            (p.width - reserved - x).max(12.0) * p.scale, color);
        if !item.shortcut.is_empty() {
            typeface.text(&mut canvas, &item.shortcut, false, 13.0 * p.scale, at(p.width - 19.0, y), true, 40.0 * p.scale, icon);
        } else if item.child.is_some() {
            path(&mut canvas, p, (p.width - 24.0, y), &[(-2.0, -4.0), (2.5, 0.0), (-2.0, 4.0)], icon);
        } else if item.checked {
            path(&mut canvas, p, (p.width - 24.0, y), &[(-5.0, 0.0), (-1.5, 3.5), (5.5, -4.0)], if item.enabled { MARK } else { DISABLED });
        }
    }
    let room = page.room(p.height);
    let max_scroll = page.last_scroll(room);
    if max_scroll > 0 {
        // A quiet 2pt proportional indicator, not a second scrollbar window.
        let top = PADDING + page.header() + 3.0;
        let travel = (room - 6.0).max(1.0);
        let thumb = (travel * room / page.total()).clamp(16.0_f64.min(travel), travel);
        let y = top + (travel - thumb) * nav.cursor().scroll as f64 / max_scroll as f64;
        line(&mut canvas, p, (p.width - 6.0, y), (p.width - 6.0, y + thumb), 2.0, SECONDARY, 0.38);
    }
    canvas
}

unsafe fn publish_picture(window: HWND, p: Placement, canvas: &Canvas) -> bool {
    let Some(mut picture) = Picture::new(canvas.width, canvas.height) else { return false };
    picture.pixels_mut().copy_from_slice(&canvas.pixels);
    let dc = CreateCompatibleDC(null_mut());
    if dc.is_null() { return false }
    let old = SelectObject(dc, picture.bitmap);
    let (left, top) = p.outer();
    let position = POINT { x: left, y: top };
    let size = SIZE { cx: canvas.width as i32, cy: canvas.height as i32 };
    let source = POINT::default();
    let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
    let ok = UpdateLayeredWindow(window, null_mut(), &position, &size, dc, &source, 0, &blend, ULW_ALPHA) != 0;
    SelectObject(dc, old);
    DeleteDC(dc);
    ok
}

/// The window procedure only observes synchronous cancellation/focus events.
/// Menu interaction itself stays in the small native modal loop, out of the
/// App's borrow and without hooks, timer or polling. Capture cannot leak.
unsafe fn cancel(window: HWND) {
    if ARMED.with(Cell::get) && !CANCELED.with(|v| v.replace(true)) {
        // A synchronous sent activation/capture message can run inside
        // GetMessageW without making it return. Queue a wake so dismissal
        // releases capture even if the user never moves the pointer again.
        PostMessageW(window, WM_NULL, 0, 0);
    }
}

unsafe extern "system" fn window_message(window: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match message {
        WM_ACTIVATE if wp & 0xffff == WA_INACTIVE as usize => {
            cancel(window);
            0
        }
        WM_CAPTURECHANGED | WM_CANCELMODE | WM_CLOSE | WM_DPICHANGED | WM_DISPLAYCHANGE | WM_SETTINGCHANGE => {
            cancel(window);
            0
        }
        WM_ERASEBKGND => 1,
        _ => DefWindowProcW(window, message, wp, lp),
    }
}

unsafe fn make_window(owner: HWND) -> HWND {
    let instance = GetModuleHandleW(null());
    let class = WNDCLASSW {
        lpfnWndProc: Some(window_message), hInstance: instance, hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        lpszClassName: CLASS, ..Default::default()
    };
    RegisterClassW(&class);
    CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST, CLASS, TITLE, WS_POPUP,
        0, 0, 0, 0, owner, null_mut(), instance, null())
}

unsafe fn native_needed() -> bool {
    let mut high = HIGHCONTRASTW { cbSize: size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
    let mut reader = 0i32;
    std::env::var_os("QUOTAGLASS_NATIVE_MENU").is_some()
        || (SystemParametersInfoW(SPI_GETHIGHCONTRAST, high.cbSize, (&raw mut high).cast(), 0) != 0
            && high.dwFlags & HCF_HIGHCONTRASTON != 0)
        || (SystemParametersInfoW(SPI_GETSCREENREADER, 0, (&raw mut reader).cast(), 0) != 0 && reader != 0)
}

fn cursor_position() -> POINT {
    let mut point = POINT::default();
    unsafe { GetCursorPos(&mut point) };
    point
}

unsafe fn custom(menu: HMENU, owner: HWND, anchor: POINT) -> Option<u32> {
    let mut pages = Vec::new();
    read_page(menu, String::new(), &mut pages)?;
    if pages.first()?.items.is_empty() { return None }
    let positions = Positioner::new(system::screen_at(anchor), anchor, &pages[0])?;
    let frost = Frost::new(&positions, &pages);
    let mut nav = Navigation::new(pages);
    let mut placement = positions.page(nav.current());
    let mut base = surface(placement, Some(&frost));
    let mut typeface = Typography::new(&nav.pages);
    // Verify each font role separately, so a valid Latin half cannot hide a
    // failed CJK or title face. The native menu remains usable if any role is
    // unavailable; successful masks/handles are cached for this session.
    for (sample, strong, pixels) in [("额度", false, 15.0), ("QuotaGlass", false, 15.0),
        ("外观", true, 15.5), ("Claude", true, 15.5), ("F5", false, 13.0)]
    {
        if typeface.mask(sample, strong, pixels * placement.scale).width == 0 { return None }
    }
    let mut hovered = Hit::Outside;
    let mut last_pointer = cursor_position();
    let mut pressed = None;
    let window = make_window(owner);
    if window.is_null() { return None }
    let initial = paint(&nav, placement, &mut typeface, hovered, &base);
    if !publish_picture(window, placement, &initial) {
        DestroyWindow(window);
        return None;
    }
    CANCELED.with(|v| v.set(false));
    ShowWindow(window, SW_SHOW);
    SetForegroundWindow(window);
    SetFocus(window);
    SetCapture(window);
    if GetForegroundWindow() != window || GetCapture() != window {
        if GetCapture() == window { ReleaseCapture(); }
        DestroyWindow(window);
        return None;
    }
    ARMED.with(|v| v.set(true));
    let mut command = 0;
    let mut restore_focus = true;
    let mut message = MSG::default();
    while !CANCELED.with(Cell::get) && IsWindow(window) != 0 {
        let got = GetMessageW(&mut message, null_mut(), 0, 0);
        if got == 0 { restore_focus = false; PostQuitMessage(message.wParam as i32); break }
        if got < 0 || CANCELED.with(Cell::get) { restore_focus = false; break }
        if message.hwnd != window {
            TranslateMessage(&message);
            DispatchMessageW(&message);
            continue;
        }
        let mut redraw = false;
        let mut changed_page = false;
        let mut selected = Selection::None;
        match message.message {
            WM_MOUSEMOVE => {
                let at = message.pt;
                if (at.x, at.y) != (last_pointer.x, last_pointer.y) {
                    last_pointer = at;
                    let over = hit(&nav, placement, at);
                    if over != hovered || matches!(over, Hit::Row(i) if nav.cursor().focus != Some(i)) {
                        hovered = over;
                        nav.focus(if let Hit::Row(i) = over { Some(i) } else { None });
                        redraw = true;
                    }
                }
            }
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN => {
                let over = hit(&nav, placement, message.pt);
                if over == Hit::Outside { restore_focus = false; break }
                pressed = match message.message {
                    WM_LBUTTONDOWN => Some((WM_LBUTTONUP, over)),
                    WM_RBUTTONDOWN => Some((WM_RBUTTONUP, over)),
                    _ => None,
                };
            }
            WM_LBUTTONUP | WM_RBUTTONUP => {
                let over = hit(&nav, placement, message.pt);
                if pressed.take() == Some((message.message, over)) {
                    match over {
                        Hit::Back => changed_page = nav.back(),
                        Hit::Row(i) => selected = nav.enter(i, false),
                        _ => {}
                    }
                }
            }
            WM_MOUSEWHEEL => {
                let delta = (message.wParam >> 16) as i16;
                if delta != 0 {
                    nav.scroll(if delta > 0 { -3 } else { 3 }, placement.height);
                    redraw = true;
                }
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => match message.wParam as VIRTUAL_KEY {
                VK_ESCAPE => break,
                VK_LEFT | VK_BACK => changed_page = nav.back(),
                VK_RIGHT | VK_RETURN | VK_SPACE => {
                    if let Some(i) = nav.cursor().focus {
                        selected = nav.enter(i, message.wParam as VIRTUAL_KEY == VK_RIGHT);
                    }
                }
                VK_DOWN | VK_UP | VK_HOME | VK_END | VK_TAB => {
                    let key = message.wParam as VIRTUAL_KEY;
                    let backwards = key == VK_UP || key == VK_END || key == VK_TAB && GetKeyState(VK_SHIFT as i32) < 0;
                    nav.moved(backwards, key == VK_HOME || key == VK_END, placement.height);
                    hovered = Hit::Empty;
                    redraw = true;
                }
                VK_PRIOR | VK_NEXT => {
                    nav.scroll(if message.wParam as VIRTUAL_KEY == VK_PRIOR { -6 } else { 6 }, placement.height);
                    redraw = true;
                }
                VK_F5 if nav.current().title.is_empty() => {
                    if let Some(i) = nav.current().items.iter().position(|i| i.command == 1) { selected = nav.enter(i, false); }
                }
                _ => { TranslateMessage(&message); DispatchMessageW(&message); }
            },
            _ => { TranslateMessage(&message); DispatchMessageW(&message); }
        }
        match selected {
            Selection::Command(id) => { command = id; break }
            Selection::Page => changed_page = true,
            Selection::None => {}
        }
        if changed_page {
            placement = positions.page(nav.current());
            nav.reveal(placement.height);
            base = surface(placement, Some(&frost));
            hovered = Hit::Empty;
            pressed = None;
            redraw = true;
        }
        if redraw && !CANCELED.with(Cell::get) {
            let canvas = paint(&nav, placement, &mut typeface, hovered, &base);
            if !publish_picture(window, placement, &canvas) { break }
        }
    }
    // Releasing capture itself sends WM_CAPTURECHANGED; disarm first.
    let restore_focus = restore_focus && !CANCELED.with(Cell::get);
    ARMED.with(|v| v.set(false));
    let was_active = GetForegroundWindow() == window;
    if GetCapture() == window { ReleaseCapture(); }
    if IsWindow(window) != 0 { DestroyWindow(window); }
    if restore_focus && was_active && IsWindow(owner) != 0 { SetForegroundWindow(owner); }
    Some(command)
}

pub unsafe fn track(menu: HMENU, owner: HWND, at: POINT) -> u32 {
    if menu.is_null() { return 0 }
    if ACTIVE.with(|active| active.replace(true)) { DestroyMenu(menu); return 0 }
    let chosen = if native_needed() { None } else { custom(menu, owner, at) }.unwrap_or_else(|| {
        SetForegroundWindow(owner);
        TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, at.x, at.y, 0, owner, null()) as u32
    });
    DestroyMenu(menu);
    ACTIVE.with(|v| v.set(false));
    PostMessageW(owner, WM_NULL, 0, 0);
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;
    fn action(label: &str, command: u32, enabled: bool) -> Item {
        Item { label: label.into(), command, enabled, ..Default::default() }
    }
    fn page(items: Vec<Item>) -> Page { Page { title: String::new(), items } }

    #[test]
    fn navigation_preserves_checked_and_disabled_commands_and_back_state() {
        let mut nav = Navigation::new(vec![
            page(vec![action("刷新额度", 1, false), Item { separator: true, ..Default::default() },
                Item { label: "布局".into(), child: Some(1), enabled: true, ..Default::default() }]),
            Page { title: "布局".into(), items: vec![Item { checked: true, ..action("三家等宽", 10, true) },
                action("半圆仪表", 11, true), action("一大两小", 12, false)] },
        ]);
        nav.moved(false, false, 300.0);
        assert_eq!(nav.cursor().focus, Some(0));
        assert_eq!(nav.enter(0, false), Selection::None);
        nav.moved(false, false, 300.0);
        assert_eq!(nav.cursor().focus, Some(2));
        assert_eq!(nav.enter(2, true), Selection::Page);
        assert!(nav.current().items[0].checked);
        assert_eq!(nav.cursor().focus, Some(0));
        assert_eq!(nav.enter(0, true), Selection::None, "right arrow never accidentally executes commands");
        nav.moved(false, false, 250.0);
        assert_eq!(nav.enter(1, false), Selection::Command(11));
        nav.moved(false, false, 250.0);
        assert_eq!(nav.enter(2, false), Selection::None);
        assert!(nav.back());
        assert_eq!(nav.cursor().focus, Some(2));
        assert!(!nav.back());
    }

    #[test]
    fn tall_pages_scroll_to_each_focused_command_without_clipping() {
        let mut nav = Navigation::new(vec![Page {
            title: "轮盘颜色".into(),
            items: (0..24).map(|i| action("颜色", 100 + i, true)).collect(),
        }]);
        let height = 200.0;
        nav.moved(true, true, height);
        let end = nav.cursor();
        assert_eq!(end.focus, Some(23));
        let shown = nav.current().shown(end.scroll, nav.current().room(height));
        assert_eq!(shown.last().unwrap().0, 23);
        assert!(shown.last().unwrap().2 <= height - PADDING + 0.001);
        nav.moved(false, true, height);
        assert_eq!(nav.cursor().focus, Some(0));
        assert_eq!(nav.cursor().scroll, 0);
        nav.scroll(3, height);
        assert_eq!(nav.cursor().scroll, 3);
        assert_eq!(nav.cursor().focus, None);
    }

    #[test]
    fn menu_fits_negative_origin_and_right_bottom_edges_at_multiple_dpis() {
        let root = page((0..9).map(|i| action("选项", i + 1, true)).collect());
        let long = Page { title: "颜色".into(), items: (0..20).map(|i| action("字体颜色", i + 100, true)).collect() };
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let work = RECT { left: -1920, top: -120, right: 0, bottom: 960 };
            let screen = Screen { full: work, work, scale, device: [0; 32] };
            for at in [POINT { x: -2, y: 958 }, POINT { x: -1918, y: -118 }] {
                let positioner = Positioner::new(screen, at, &root).unwrap();
                for page in [&root, &long] {
                    let p = positioner.page(page);
                    let (x, y) = p.outer();
                    let (w, h) = p.size();
                    assert!(x >= work.left && y >= work.top);
                    assert!(x + w as i32 <= work.right && y + h as i32 <= work.bottom);
                }
            }
        }
    }

    #[test]
    fn real_layered_surface_has_transparent_corners_neutral_body_and_soft_shadow() {
        let p = Placement { left: 40, top: 40, width: WIDTH, height: 160.0, scale: 1.0 };
        let c = surface(p, None);
        let pixel = |x: usize, y: usize| c.pixels[y * c.width + x];
        let margin = p.margin() as usize;
        assert_eq!(pixel(0, 0), [0; 4]);
        assert_eq!(pixel(c.width - 1, c.height - 1), [0; 4]);
        let corner = pixel(margin, margin)[3];
        assert!(corner < 64, "body corner is not an opaque rectangular pixel");
        let center = pixel(c.width / 2, c.height / 2);
        assert_eq!(center[3], 255);
        assert!(center[0] - center[2] < 20 && center[2] < 48, "surface remains deep neutral rather than electric blue");
        let shadow = pixel(c.width / 2, c.height - margin + 4)[3];
        assert!(shadow > 0 && shadow < 110);
        assert!(c.pixels.iter().all(|p| p[..3].iter().all(|&color| color <= p[3])));
        let nav = Navigation::new(vec![page(vec![action("测试", 1, true)])]);
        assert_eq!(hit(&nav, p, POINT { x: p.left, y: p.top }), Hit::Outside);
        assert_eq!(hit(&nav, p, POINT { x: p.left + 25, y: p.top + 25 }), Hit::Row(0));
    }
}
