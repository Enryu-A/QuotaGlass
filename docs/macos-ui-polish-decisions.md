# Mac typography polish

The existing native glass, deep-blue backdrop, rings, colors, animations,
native NSMenu, layouts, and quota model remain unchanged. The actual Mac hero
image shows a beautiful unified material; this is refinement, not a redesign.

Three local inconsistencies were worth addressing:

- The reset footer previously used a fixed 16-point gap and gave up the
  second entry when it did not fit. Measure in the same AppKit font; reduce
  decorative spacing down to 8 points, then try the shorter heading, and
  preserve both already-authoritative entries if possible. If there is
  genuinely no room, prioritize the first real reset rather than showing a
  clipped or invented time. Label and times share the numeric baseline;
  the thin footer divider aligns with the detail inset.
- The detail header's last control exceeded the content edge by 8 points.
  Keep the 28-point targets, align both to the existing outer margin,
  reserve measured room for status and title, and use matching native SF
  Symbols. The native menu itself is preserved.
- The window rows previously measured each title separately and started
  the percentage and time using a fixed 49-point offset. One set of measured
  columns now aligns percentages on the right, preserves the full measured
  numeric field, and keeps the countdown from painting over the value.
  Shorter gutters and a readable caption size handle real long strings.
  The existing note and group rows are unchanged.

The tests use actual AppKit font measurements, including compact-width
footers, wide/narrow detail, 100% and short numbers, long countdowns and
headers. Use the existing offscreen `--state --render` path for identical
synthetic before/after fixtures; it uses the real native PanelView painter
on a fixed gradient, not the user's wallpaper nor live quotas. No new
runtime or dependency is introduced.
