//! Native popup mechanics, QuotaGlass colors. Windows still owns the menu loop,
//! keyboard, accessibility roles/check states, submenu aim and monitor placement.
//! We only paint the rows, never create another window or install an input hook.

use crate::system;
use std::cell::RefCell;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Accessibility::{HIGHCONTRASTW, HCF_HIGHCONTRASTON, MSAAMENUINFO, MSAA_MENU_SIG};
use windows_sys::Win32::UI::Controls::{DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_CHECKED, ODS_DISABLED, ODS_FOCUS, ODS_GRAYED, ODS_SELECTED, ODT_MENU};
use windows_sys::Win32::UI::HiDpi::SystemParametersInfoForDpi;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

// Matte blue, rather than faux transparency over unrelated content. A short
// inset highlight and a thin, low-key divider keep this closer to the Mac menu.
const fn rgb(r: u32, g: u32, b: u32) -> COLORREF { r | (g << 8) | (b << 16) }
const BACK: COLORREF = rgb(19, 29, 47);
const HOVER: COLORREF = rgb(40, 64, 100);
const INK: COLORREF = rgb(240, 246, 255);
const MUTED: COLORREF = rgb(174, 192, 220);
const DISABLED: COLORREF = rgb(155, 172, 195);
const DIVIDER: COLORREF = rgb(52, 70, 96);
const MARK: COLORREF = rgb(155, 207, 255);

thread_local! {
    static ACTIVE: RefCell<Option<Popup>> = const { RefCell::new(None) };
}

// dwItemData points to this allocation. MSAA reads the first field; we also
// retain the native strings, IDs, submenus and checked/disabled item states.
#[repr(C)]
struct Row {
    msaa: MSAAMENUINFO,
    text: Vec<u16>,
    menu: HMENU,
    index: u32,
    original_type: u32,
    original_data: usize,
    label_end: usize,
    separator: bool,
    width: u32,
    height: u32,
}

impl Row {
    fn label(&self) -> &[u16] { &self.text[..self.label_end] }
    fn shortcut(&self) -> &[u16] {
        if self.label_end + 1 < self.text.len() {
            &self.text[self.label_end + 1..self.text.len() - 1]
        } else {
            &[]
        }
    }
    fn data(&self) -> usize { self as *const Self as usize }

    unsafe fn set_owner_draw(&self, enabled: bool) -> bool {
        let restoring_label = !enabled && !self.separator;
        let info = MENUITEMINFOW {
            cbSize: size_of::<MENUITEMINFOW>() as u32,
            fMask: MIIM_FTYPE | MIIM_DATA | if restoring_label { MIIM_STRING } else { 0 },
            // Preserve MFT_SEPARATOR so arrows/navigation skip separators.
            fType: self.original_type | if enabled { MFT_OWNERDRAW } else { 0 },
            dwItemData: if enabled { self.data() } else { self.original_data },
            // Restore text explicitly if a system discards it on conversion.
            dwTypeData: if restoring_label { self.text.as_ptr().cast_mut() } else { null_mut() },
            cch: if restoring_label { self.text.len().saturating_sub(1) as u32 } else { 0 },
            ..Default::default()
        };
        SetMenuItemInfoW(self.menu, self.index, 1, &info) != 0
    }
}

struct Popup {
    scale: f64,
    font: HFONT,
    back: HBRUSH,
    hover: HBRUSH,
    divider: HBRUSH,
    // Individual boxes keep native item data and accessibility pointers stable.
    rows: Vec<Box<Row>>,
}

impl Drop for Popup {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.font);
            DeleteObject(self.back);
            DeleteObject(self.hover);
            DeleteObject(self.divider);
        }
    }
}

impl Popup {
    fn px(&self, points: i32) -> i32 { (self.scale * points as f64).round().max(1.0) as i32 }

    unsafe fn new(scale: f64) -> Option<Self> {
        // Native system menu font, with a comfortable floor. Respect larger
        // system text settings and scale the measurement to the actual monitor.
        let mut metrics = NONCLIENTMETRICSW { cbSize: size_of::<NONCLIENTMETRICSW>() as u32, ..Default::default() };
        let dpi = (scale * 96.0).round() as u32;
        if SystemParametersInfoForDpi(SPI_GETNONCLIENTMETRICS, metrics.cbSize, (&raw mut metrics).cast(), 0, dpi) == 0 {
            return None;
        }
        metrics.lfMenuFont.lfHeight = -metrics.lfMenuFont.lfHeight.abs().max((14.0 * scale).round() as i32);
        let popup = Self {
            scale,
            font: CreateFontIndirectW(&metrics.lfMenuFont),
            back: CreateSolidBrush(BACK),
            hover: CreateSolidBrush(HOVER),
            divider: CreateSolidBrush(DIVIDER),
            rows: Vec::new(),
        };
        if popup.font.is_null() || popup.back.is_null() || popup.hover.is_null() || popup.divider.is_null() {
            return None;
        }
        Some(popup)
    }

    unsafe fn collect(&mut self, menu: HMENU, dc: HDC) -> bool {
        let count = GetMenuItemCount(menu);
        if count < 0 { return false }
        let extent = |text: &[u16]| {
            let mut size = SIZE::default();
            if !text.is_empty() { GetTextExtentPoint32W(dc, text.as_ptr(), text.len() as i32, &mut size); }
            size
        };
        for index in 0..count as u32 {
            let mut info = MENUITEMINFOW {
                cbSize: size_of::<MENUITEMINFOW>() as u32,
                fMask: MIIM_FTYPE | MIIM_SUBMENU | MIIM_STRING | MIIM_DATA,
                ..Default::default()
            };
            if GetMenuItemInfoW(menu, index, 1, &mut info) == 0 { return false }
            let separator = info.fType & MFT_SEPARATOR != 0;
            let mut text = vec![0u16; info.cch as usize + 1];
            if !separator {
                info.dwTypeData = text.as_mut_ptr();
                info.cch = text.len() as u32;
                if GetMenuItemInfoW(menu, index, 1, &mut info) == 0 { return false }
                text.truncate(info.cch as usize + 1);
            }
            let label_end = text.iter().position(|&c| c == b'\t' as u16 || c == 0).unwrap_or(text.len());
            let shortcut = if label_end + 1 < text.len() { &text[label_end + 1..text.len() - 1] } else { &[] };
            let label_size = extent(&text[..label_end]);
            let shortcut_size = extent(shortcut);
            // Native submenus retain their own arrow at the far right.
            let width = (label_size.cx + shortcut_size.cx + self.px(if shortcut.is_empty() { 54 } else { 82 }))
                .max(self.px(176)) as u32;
            let height = if separator { self.px(9) } else {
                self.px(28).max(label_size.cy.max(shortcut_size.cy) + self.px(10))
            } as u32;
            let row = Box::new(Row {
                msaa: MSAAMENUINFO { dwMSAASignature: MSAA_MENU_SIG as u32, cchWText: text.len().saturating_sub(1) as u32, pszWText: text.as_mut_ptr() },
                text, menu, index, original_type: info.fType, original_data: info.dwItemData,
                label_end, separator, width, height,
            });
            self.rows.push(row);
            if !info.hSubMenu.is_null() && !self.collect(info.hSubMenu, dc) { return false }
        }
        true
    }

    /// Do not leave a partly owner-drawn menu if setup fails. All rows are
    /// prepared and fonts measured before any native type flags change.
    unsafe fn prepare(&mut self, menu: HMENU) -> bool {
        let dc = GetDC(null_mut());
        if dc.is_null() { return false }
        let old = SelectObject(dc, self.font);
        let collected = self.collect(menu, dc);
        SelectObject(dc, old);
        ReleaseDC(null_mut(), dc);
        if !collected { return false }
        for (n, row) in self.rows.iter().enumerate() {
            if !row.set_owner_draw(true) {
                // Some system menu implementations reserve separator painting.
                // Leave that genuine separator alone rather than replacing it
                // with a fake, keyboard-selectable blank item.
                if row.separator { continue }
                for row in &self.rows[..n] { row.set_owner_draw(false); }
                return false;
            }
        }
        let info = MENUINFO {
            cbSize: size_of::<MENUINFO>() as u32,
            fMask: MIM_BACKGROUND | MIM_STYLE | MIM_APPLYTOSUBMENUS,
            dwStyle: MNS_NOCHECK, // our single, consistent check gutter
            hbrBack: self.back,
            ..Default::default()
        };
        if SetMenuInfo(menu, &info) == 0 {
            for row in &self.rows { row.set_owner_draw(false); }
            return false;
        }
        true
    }

    fn row(&self, data: usize) -> Option<&Row> {
        self.rows.iter().find(|row| row.data() == data).map(Box::as_ref)
    }

    unsafe fn draw(&self, item: &DRAWITEMSTRUCT, row: &Row) {
        let dc = item.hDC;
        let bounds = item.rcItem;
        FillRect(dc, &bounds, self.back);
        if row.separator {
            let y = (bounds.top + bounds.bottom) / 2;
            let line = RECT { left: bounds.left + self.px(12), top: y, right: bounds.right - self.px(12), bottom: y + self.px(1) };
            FillRect(dc, &line, self.divider);
            return;
        }
        let disabled = item.itemState & (ODS_DISABLED | ODS_GRAYED) != 0;
        let highlighted = item.itemState & (ODS_SELECTED | ODS_FOCUS) != 0;
        if highlighted {
            let old = SelectObject(dc, self.hover);
            let pen = SelectObject(dc, GetStockObject(NULL_PEN));
            RoundRect(dc, bounds.left + self.px(4), bounds.top + self.px(1), bounds.right - self.px(4), bounds.bottom - self.px(1), self.px(7), self.px(7));
            SelectObject(dc, pen);
            SelectObject(dc, old);
        }
        let old_font = SelectObject(dc, self.font);
        let old_mode = SetBkMode(dc, TRANSPARENT as i32);
        let old_color = SetTextColor(dc, if disabled { DISABLED } else { INK });
        let flags = DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX;
        let mut text = RECT { left: bounds.left + self.px(30), right: bounds.right - self.px(22), ..bounds };
        DrawTextW(dc, row.label().as_ptr(), row.label().len() as i32, &mut text, flags | DT_LEFT);
        if !row.shortcut().is_empty() {
            SetTextColor(dc, if disabled { DISABLED } else { MUTED });
            DrawTextW(dc, row.shortcut().as_ptr(), row.shortcut().len() as i32, &mut text, flags | DT_RIGHT);
        }
        if item.itemState & ODS_CHECKED != 0 {
            let pen = CreatePen(PS_SOLID, self.px(1).max(2), if disabled { DISABLED } else { MARK });
            if !pen.is_null() {
                let old_pen = SelectObject(dc, pen);
                let x = bounds.left + self.px(12);
                let y = (bounds.top + bounds.bottom) / 2;
                let check = [
                    POINT { x, y },
                    POINT { x: x + self.px(4), y: y + self.px(4) },
                    POINT { x: x + self.px(11), y: y - self.px(4) },
                ];
                Polyline(dc, check.as_ptr(), check.len() as i32);
                SelectObject(dc, old_pen);
                DeleteObject(pen);
            }
        }
        SetTextColor(dc, old_color);
        SetBkMode(dc, old_mode);
        SelectObject(dc, old_font);
    }
}

/// Use the real system palette when high contrast or a screen reader requests
/// native menus; setting read on every opening also handles live changes.
unsafe fn native_needed() -> bool {
    let mut high = HIGHCONTRASTW { cbSize: size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
    let mut reader = 0i32;
    (SystemParametersInfoW(SPI_GETHIGHCONTRAST, high.cbSize, (&raw mut high).cast(), 0) != 0
        && high.dwFlags & HCF_HIGHCONTRASTON != 0)
        || (SystemParametersInfoW(SPI_GETSCREENREADER, 0, (&raw mut reader).cast(), 0) != 0 && reader != 0)
}

/// Own the complete lifetime of the popup and every native data/brush pointer.
/// Nothing is retained or repainted while the desktop card is idle.
pub unsafe fn track(menu: HMENU, owner: HWND, at: POINT) -> u32 {
    if menu.is_null() { return 0 }
    let already = ACTIVE.with(|active| active.borrow().is_some());
    if already {
        DestroyMenu(menu);
        return 0;
    }
    if !native_needed() {
        if let Some(mut style) = Popup::new(system::screen_at(at).scale) {
            if style.prepare(menu) {
                ACTIVE.with(|active| { *active.borrow_mut() = Some(style); });
            }
        }
    }
    let chosen = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, at.x, at.y, 0, owner, null()) as u32;
    DestroyMenu(menu);
    ACTIVE.with(|active| { active.borrow_mut().take(); });
    // Required for tray right-click menus to behave correctly on repeated opens.
    PostMessageW(owner, WM_NULL, 0, 0);
    chosen
}

/// Forward from the existing owner window before borrowing the App. These
/// messages are synchronous while TrackPopupMenu is running its native loop.
pub unsafe fn message(message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
    if (message != WM_MEASUREITEM && message != WM_DRAWITEM) || wparam != 0 || lparam == 0 { return None }
    ACTIVE.with(|active| {
        let active = active.borrow();
        let style = active.as_ref()?;
        match message {
            WM_MEASUREITEM => {
                let item = &mut *(lparam as *mut MEASUREITEMSTRUCT);
                if item.CtlType != ODT_MENU { return None }
                let row = style.row(item.itemData)?;
                item.itemWidth = row.width;
                item.itemHeight = row.height;
            }
            WM_DRAWITEM => {
                let item = &*(lparam as *const DRAWITEMSTRUCT);
                if item.CtlType != ODT_MENU { return None }
                let row = style.row(item.itemData)?;
                style.draw(item, row);
            }
            _ => return None,
        }
        Some(1)
    })
}
