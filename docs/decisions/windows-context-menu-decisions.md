# Windows context menu alignment

The Mac menu is the reference for pace, grouping and contrast. The Windows
version retains the native popup's input/keyboard, submenu placement and
accessibility state; no independent popup window, focus hook or polling loop
was added. At each opening the Windows menu is measured at the pointer's
monitor DPI and custom-painted with a matte navy surface, subtle inset hover,
wide label spacing and a single check gutter. The system menu font follows
accessibility size settings; names are exposed through MSAA and Windows retains
each command's checked/disabled state. The standard system menu is used for
high contrast or when the OS reports a screen reader. No wallpaper-derived
translucency is imitated in the narrow command list, since it only hurts
legibility; the card itself is where the glass belongs.

The previous flat menu had more than twenty competing directions. The new
root has nine choices (including quit), independent of the number of connected
services or saved personal themes:

- Refresh, update: unchanged, first and second.
- Layout: existing equal full circles, half-circle gauges, large/small layout.
- Appearance: widget size, presets/personal themes/save, background, glass,
  font size/color under Font, provider ring colors.
- Display: pin to desktop, keep above windows, rings/numbers only, show
  unconnected services, which provider is hidden when all four connect, and
  temporarily display seconds.
- Preferences: quota notification mute, launch at sign-in, conditional Claude
  Code status-bar connection, automatic updates.
- Reset announcements: the three provider links. Update notes and Quit remain
  directly available.

All command IDs, serialized preferences, personal theme slots and confirmation
of overwriting a slot remain unchanged. The original “隐藏时钟” menu entry was
a misleading name for showing seconds for ten seconds; the new name describes
its actual behavior. Real desktop acceptance now opens from the card edge,
checks both menu levels and actual drawn background pixels, traverses the
layout/appearance/font groups using arrows (including Left and Escape), and
confirms actual persisted settings. The existing update menu smoke remains on
the original second row.

## Revision: native command tree, real glass

The v0.6.17 owner-drawn rows still inherited an OS rectangle, gray outer border,
legacy sharp text and near-black native submenu arrows. That was a paint job,
not a suitable companion to the glass quota widget. The command structure was
useful, so preserve it rather than redesigning the user's settings.

Reference and decisions:

- [Windows Acrylic](https://learn.microsoft.com/en-us/windows/apps/design/style/acrylic):
  temporary context menus benefit from background depth. Reuse QuotaGlass's
  shrunken, blurred desktop capture **once**, before creating the popup; blend
  it gently into a desaturated cool-dark tint. No stacked acrylic, no animated
  wallpaper sampling, no WinUI or DirectComposition runtime. This is software
  frosted glass, not a claim to use Microsoft's acrylic API.
- [Windows Geometry](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/geometry):
  rounded outer containers and consistent nested rounding provide calm hierarchy.
  Here the panel's own continuous outline uses an 18-point radius, rather than
  merely painting square system rows; the hover backs use 8-point corners, with
  a fine directional one-pixel rim and an offset alpha shadow extending beyond
  the menu's real body.
- [Windows Typography](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography):
  legibility is the reason for the refreshed Segoe UI Variable family. Render
  Latin segments in Segoe UI Variable Text where installed and Chinese segments
  in Microsoft YaHei UI; fall back only if the named face cannot be selected.
  The existing four-times supersampled font rendering gives smooth glyph edges.
  Body 15 logical pixels, 32-point rows, shortcuts 12.5 and headings 14.5.
- [Raycast's keyboard-first design](https://www.raycast.com/raycast-vs-alfred):
  use a single compact command surface with progressive disclosure. Nine root
  actions stay unchanged and submenus replace the current page with a clear
  back affordance. No extra settings, search box, logo, brand assets, or cascade
  of overlapping windows; the original line icons merely distinguish root
  actions. Arrows/checkmarks have actual strokes rather than Windows bitmaps.

Native HWND `QuotaGlassMenu` is created only during the menu session. Its
per-pixel alpha includes completely transparent outer corners and a shadow,
with a predominantly cool-neutral body independent of the blue quota card.
The card supplies the same continuous-outline and glyph renderer; no rendering
changes are made to its own font, quota colors, or layout. DPI/monitor work area
sets the menu bounds; tall option lists scroll on wheel or focus navigation.
No global input hook or animation/polling timer is introduced.

The untouched HMENU remains the command source and high-contrast/screen-reader
fallback (also available for diagnostics with `QUOTAGLASS_NATIVE_MENU=1`).
Navigation exposes exactly the existing command IDs, enabled and checked
attributes. Right/Enter opens a submenu, Left/Backspace returns with previous
focus, Escape closes entirely, Enter activates an enabled leaf. Click outside,
loss of capture/focus, monitor or settings change dismisses without executing a
row. A queued wake ensures synchronous cancel messages cannot strand capture
inside the modal loop. Mouse action is accepted only on a matching press and
release on the same row. The original card's popup does not interpret temporary
menu activation as an external focus change.

Source tests cover navigation, disabled and checked actions, scroll bounds,
multiple DPI/negative monitor origin, and real premultiplied surface corners.
The desktop acceptance script checks the visible same-window page transition,
root/child placement, actual composed neutral pixels, mouse and keyboard paths,
outside-click cancellation, immediate cancellation with no further mouse input,
and the same persisted layout/font/background commands.

## v0.6.19: compact, readable glass after eight cumulative iterations

Eight successive native GDI painter comparisons used the same synthetic dark,
light and colorful backgrounds, command tree, and current/hovered rows. The
seventh refinement was retained: the eighth's further reduction in secondary
contrast hurt clarity. Preserve its 236-point menu width, 30-point row height,
5-point group gaps, stronger 15.5-point child title and quieter rim/shadow.
A more visible neutral highlight and cool check distinguish current choice
without making the menu compete with the quota rings.

Use Noto Sans SC Regular for CJK when it is actually installed and supports
the menu's glyphs. Segoe UI Variable Text remains the Latin face. If the
selected CJK family is unavailable or incomplete, try DengXian and YaHei UI
locally. If no verified face can draw a required script or weight, the unchanged system menu is the fallback rather than displaying a substituted family. GDI verifies the actual selected family and
the deduplicated glyph set from the command tree when creating each cached
font, not by enumerating all installed fonts. No font files, new dependencies,
lab parameters or painter test entry points are shipped. The quota card's font
selection and the menu's commands, accessibility fallback and input behavior
remain intact.
