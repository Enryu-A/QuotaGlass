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
