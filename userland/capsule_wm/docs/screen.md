# capsule_wm: notifications, tiling and the band

How notifications are shown, how tiling works so far, and the band at the foot of the screen.

## Notifications

Lifecycle subscribers receive an `NWMV` envelope (8-byte header +
20-byte payload: `event_kind u32, owner_pid u32, window_id u32, x u32, y u32`)
on `OP_WINDOW_OPEN` and `OP_WINDOW_CLOSE`. Event kinds: 0 = opened, 1 = closed,
2 = full screen, with `x` 1 when the window now covers the band of the dock and
0 when it no longer does, 3 = focused.

Kind 3 is sent whenever the focused window after a request, or after the
sweep of dead processes, is not the one before it, whatever moved it: a
click, a launch, a chord, a new window, a close. `owner_pid` and
`window_id` name the window focused now, both 0 when nothing has focus
(`focus/notice.rs`, `server/focus_notify.rs`). The desktop shell names the
focused app in its menu bar from it.

`OP_WINDOW_MAXIMIZE` `flags` word was padding. Bit 0
(`MAXIMIZE_FLAG_FULL_SCREEN`) makes the window full screen: the client
green button, a rect from the foot of the menubar to the bottom edge. The
window covers the band of the dock while it is full screen and not minimised
(`window/full_screen.rs`), and kind 2 is sent each time that changes: on a
maximise or restore with or without the flag, a resize, a minimise, a
restore of a minimised window, and a window opened again. A close or the end of the
process is the closed event, which ends it too. A client that sends zero
there maximises as before, and a subscriber that knows only kinds 0 and 1
drops kind 2, so the envelope keeps version 1.

## Tiling (in progress)

`src/tile/` is the layout engine for the keyboard-driven desktop. The capsule does not
declare the module yet, so it changes no image; `wm_proofs` holds it.

- The tiled windows of a workspace form a split tree (`node.rs`). A split lays
  its children out across or down, and a floating set sits beside the tree
  (`workspace.rs`, `workspace_float.rs`).
- A window opens beside the focused one: in its split when that splits the
  same way, in a new split of the two otherwise (`insert.rs`). Closing one
  collapses any split left with a single child (`remove.rs`).
- Placement: the outer gap comes off every edge. Each split shares its
  length equally, with the inner gap between children; the pixels that do
  not divide go one each to the first children (`place.rs`).
- Focus by direction goes to the nearest window wholly beyond the focused
  the edge of the one, the most in line first (`neighbour.rs`).
- There are nine workspaces (`desk.rs`, `desk_send.rs`):
  - switching says which windows to hide and which to show;
  - a window sent to another workspace keeps floating if it floated.

Proofs: `tile_*_tests.rs` in `wm_proofs`; mutants 26 of 26 caught.

## The band at the foot of the screen

New windows open in the work area, from the foot of the menu bar down to a
band at the foot of the screen that the desktop shell keeps for its dock
(`state/bottom_band.rs`). The shell sets the band (`OP_BOTTOM_BAND_SET`) only
when it is built with its dock (`desktop-dock`), which no image turns on
(`userland/capsule_desktop_shell/Capsule.mk:33-40`); with none set the band is nil and the work area runs to the bottom edge. The band is held with the pid that
set it, so a shell that ended leaves none behind. The cascade
(`server/handlers/window_open/cascade.rs`) scales it as it scales the bar, and
apps ask for it (`OP_BOTTOM_BAND`) to size their first window to the same work
area (app_skeleton `runner/fit_display.rs`).
