# Windows desktop docking

The macOS reference (`macos/Widgets.swift`) advertises an actual free widget tile
with an outline only next to a system desktop widget. Its 16-point alignment
reach is otherwise local to existing edges. Windows Widgets does not expose
equivalent desktop tiles; inventing a desktop grid or tracing a complete
destination rectangle whenever one edge matches implies fake slots.

- Keep the 16-point working-area inset and 16-point reach, converted at the
  destination monitor's DPI (not the widget's zoom). A mid-screen drop is
  unchanged; there is no grid lock and no auto-arrangement.
- Preview only the matching edge(s): a slim, faded line on each captured edge.
  A one-axis alignment does not move or advertise a target on the other axis.
  When recovering an off-screen card, independently keep the panel within the
  work area; boundary recovery alone is not an advertised magnetic target.
- Ctrl is the equivalent of Mac Command: it bypasses magnetic alignment,
  including when held while the pointer is stationary. A fully off-screen
  release still recovers to a reachable place. Escape returns the drag to its
  start. Existing free placement, default placement, and settings remain.
- Use the user's preferred zoom when calculating destination-scale geometry.
  On drop, resize at that same scale, preserve the logical point under the
  pointer, and remember the monitor chosen by the pointer even if the previous
  frame straddled another monitor. Dragging between DPI settings is not resizing
  the user's preference. The existing persistence scheme stores distances from
  the nearest work-area edges in logical points and restores onto the original
  named screen when available (the main monitor is its temporary stand-in).
- Considered and rejected: forcing every card into four corner presets, which
  removes useful free placement; global grid snapping, which has no desktop
  widget source on Windows and is hard to predict; complete outlines for every
  alignment, which make every point along a screen edge look like a slot.
