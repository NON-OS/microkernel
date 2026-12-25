# Widgets, version 2

Version 1 holds the widgets in [Widget list](../widget-list.md). Apps still draw these others
by hand, so version 2 adds them, to the same contract: `new`, builders, `.state(State)`, `size`,
`draw` into a `Rect`, `hit`, and one geometry function shared by `draw` and `hit`
([Widgets](../widgets.md)). Each gets tests in `theme_proofs/src/widget_tests/` [`widget_tests/mod.rs:48`](../../../../userland/theme_proofs/src/widget_tests/mod.rs#L48 "menu") for bounds, hit and
readability in every scheme and state, the same as version 1.

| Widget | `new` | Builders | `hit` returns | Draws | Replaces, in |
|---|---|---|---|---|---|
| `Column` | `(at)` [`widgets/column.rs:31`](../../../../userland/toolkit/src/widgets/column.rs#L31 "new") | `.gap(u32)` | none | hands out `Rect`s down a box: `next(h)`, `rest()` [`widgets/column.rs:43`](../../../../userland/toolkit/src/widgets/column.rs#L43 "next") [`widgets/column.rs:52`](../../../../userland/toolkit/src/widgets/column.rs#L52 "rest") | hand-stacked layouts everywhere |
| `Checkbox` | `(on)` [`checkbox/build.rs:31`](../../../../userland/toolkit/src/widgets/checkbox/build.rs#L31 "new") | `.label(&str)` | `bool` | a box with a tick | File manager `list_check.rs` |
| `Radio` | `(selected)` [`radio/build.rs:32`](../../../../userland/toolkit/src/widgets/radio/build.rs#L32 "new") | `.label(&str)` | `bool` | a ring with a dot | option groups drawn as chips |
| `IconButton` | `(IconId)` [`icon_button/build.rs:35`](../../../../userland/toolkit/src/widgets/icon_button/build.rs#L35 "new") | `.kind(Kind)`, `.label(&str)` | `bool` | an icon, with an optional label | toolbars in Browser, Terminal, Text Editor |
| `Tooltip` | `(text)` [`tooltip/build.rs:33`](../../../../userland/toolkit/src/widgets/tooltip/build.rs#L33 "new") | `.below()` [`tooltip/build.rs:47`](../../../../userland/toolkit/src/widgets/tooltip/build.rs#L47 "below") | none | a small label box by an anchor | Browser `bubble.rs` |
| `Toast` | `(text)` [`toast/build.rs:36`](../../../../userland/toolkit/src/widgets/toast/build.rs#L36 "new") | `.tone(Tone)`, `.action(&str)` | `bool`, the action [`toast/paint.rs:56`](../../../../userland/toolkit/src/widgets/toast/paint.rs#L56 "hit") | a notice panel | shell `toasts.rs`, Browser `short_notice.rs` |
| `Menu` | `(&[Item])` [`userland/toolkit/src/widgets/menu/build.rs:36`](../../../../userland/toolkit/src/widgets/menu/build.rs#L36 "new") | `.hovered(Option<usize>)` | `Option<usize>` | a panel of rows, with separators and shortcuts | shell menus, Text Editor menus, Terminal palette, Browser `select_list.rs` |
| `Dialog` | `(title)` [`dialog/build.rs:42`](../../../../userland/toolkit/src/widgets/dialog/build.rs#L42 "new") | `.body(&str)`, `.buttons(&[(&str, Kind)])`, `.focus(usize)` [`dialog/lit.rs:27`](../../../../userland/toolkit/src/widgets/dialog/lit.rs#L27 "focus") | `Option<usize>`, the button [`userland/toolkit/src/widgets/dialog/paint.rs:68`](../../../../userland/toolkit/src/widgets/dialog/paint.rs#L68 "hit") | a panel over a scrim | the four prompts of the shell |
| `Table` | `(&[Col])` [`table/build.rs:39`](../../../../userland/toolkit/src/widgets/table/build.rs#L39 "new") | `.rows(&[&[&str]])`, `.sort(col, up)`, `.selected(Option<usize>)` [`table/build.rs:63`](../../../../userland/toolkit/src/widgets/table/build.rs#L63 "sort") [`table/lit.rs:23`](../../../../userland/toolkit/src/widgets/table/lit.rs#L23 "selected") | `Option<Cell>`, a row or a header [`table/hit.rs:26`](../../../../userland/toolkit/src/widgets/table/hit.rs#L26 "Cell") | a header and rows of cells | Process Manager `table*.rs`, Video player `table.rs`, both moved |

## Rules particular to these

- **Menu and Tooltip draw inside the window of the app itself,** over what is already painted.
  The skeleton also has a popup window kind (`WindowKind::Popup`), placed by the window manager
  against an anchor on a window of the app. [`app/window_kind.rs:23`](../../../../userland/app_skeleton/src/app/window_kind.rs#L23 "Popup") [`wm/popup.rs:17`](../../../../userland/app_skeleton/src/clients/wm/popup.rs#L17 "OP_POPUP_OPEN")
  - `Menu::place(anchor, bounds)` returns the `Rect` to draw at. It opens below the anchor, and
    flips above or shifts left to stay inside `bounds`. [`menu/place.rs:31`](../../../../userland/toolkit/src/widgets/menu/place.rs#L31 "place")
  - The app closes the menu when a press lands outside that `Rect`.
- **Tooltip:** the app decides when to show it, after a pause it times itself with `on_tick`;
  the widget only draws it, placed inside `bounds` on whichever side of the anchor fits. [`tooltip/place.rs:32`](../../../../userland/toolkit/src/widgets/tooltip/place.rs#L32 "place") [`runner/frame_loop.rs:56`](../../../../userland/app_skeleton/src/runner/frame_loop.rs#L56 "on_tick")
- **Dialog:** the app keeps the focused button. Its buttons are `Button`s, so they press and
  focus like any other. The scrim is the `scrim` role, drawn with a blend. [`dialog/build.rs:22`](../../../../userland/toolkit/src/widgets/dialog/build.rs#L22 "scrim") [`roles/table.rs:50`](../../../../userland/toolkit/src/theme/roles/table.rs#L50 "scrim")
- **Table:** it draws only the rows it is given, so a long list passes the visible slice with
  `.first(k)`, the index of the slice in the whole list, and scrolls by whole rows under a header
  that stays put. Drawn through `Scrolled`, the whole table scrolls, header too. A `Col` is a title and a width, fixed or a share of what is left
  (`rect::share`). `Cell` says which row and column were hit, or which header, for sorting. [`table/build.rs:56`](../../../../userland/toolkit/src/widgets/table/build.rs#L56 "first") [`table/col.rs:50`](../../../../userland/toolkit/src/widgets/table/col.rs#L50 "share") [`widgets/rect.rs:76`](../../../../userland/toolkit/src/widgets/rect.rs#L76 "share")
- **Toast:** it draws the tones that `Pill` already has: `Plain`, `Accent`, `Ok`, `Warn`,
  `Danger`. [`widgets/ink.rs:55`](../../../../userland/toolkit/src/widgets/ink.rs#L55 "Tone") The shell Info, Warn and Error map to `Accent`, `Warn` and `Danger`.
- **Column:** it is not a layout engine. It hands out rectangles in order, so a screen stops
  adding up `y` by hand. [`widgets/column.rs:24`](../../../../userland/toolkit/src/widgets/column.rs#L24 "Column")

## Still later

- Menus drawn in a popup window, for those that must leave the app window, such as the shell menu bar.
- Text selection inside `Field`; editing stays those of the app.
- Drag and drop, and animation.
