# Interaction: hover, press and focus

Every widget draws five states through `State`: hovered, focused, pressed, selected and disabled. [`widgets/state.rs:21`](../../../../userland/toolkit/src/widgets/state.rs#L21 "State")
Each app gains hover and press as it moves onto the shared widgets; see [Migration, round 2](migration-2.md).

## What already arrives

The skeleton subscribes every app to absolute pointer moves, button down and up, wheel and touch,
whatever its manifest asks for. [`setup/input_mask.rs:27`](../../../../userland/app_skeleton/src/setup/input_mask.rs#L27 "input_mask") Positions arrive
in content coordinates. [`widgets/pointer.rs:35`](../../../../userland/toolkit/src/widgets/pointer.rs#L35 "content") No new wiring is needed to see the pointer.

## The design

The toolkit has `widgets::Pointer`: plain data the app keeps, one per window. [`widgets/pointer.rs:23`](../../../../userland/toolkit/src/widgets/pointer.rs#L23 "Pointer") The toolkit
cannot see `InputEvent`, which lives in `app_skeleton`, so the app passes in the fields.

```rust
pub struct Pointer { /* where it is, where a held press began, and whether a finger */ }

impl Pointer {
    pub fn moved(&mut self, x: i32, y: i32);
    pub fn pressed(&mut self, x: i32, y: i32);
    pub fn touched(&mut self, x: i32, y: i32);
    pub fn released(&mut self);
    pub fn left(&mut self);
    pub fn position(&self) -> Option<(i32, i32)>;
    pub fn state(&self, hit: impl Fn(i32, i32) -> bool) -> State;
}
```

- **Hovered:** the pointer is where the widget `hit` answers. [`widgets/pointer.rs:70`](../../../../userland/toolkit/src/widgets/pointer.rs#L70 "state")
- **Pressed:** hovered, with the button down, and the press began on the same widget. A press
  dragged off a button and released there does not click it. [`widgets/pointer.rs:72`](../../../../userland/toolkit/src/widgets/pointer.rs#L72 "began_on")
- **Hovered target:** the app names what is under the pointer with its own small enum, and asks
  for a repaint only when that changes. Moving across one row repaints nothing; crossing to the
  next row repaints once.
- **Touch:** a touch is a press without a hover. [`widgets/pointer.rs:73`](../../../../userland/toolkit/src/widgets/pointer.rs#L73 "touch")
- **Disabled:** a disabled widget ignores both; `State` draws it that way. [`widgets/state.rs:31`](../../../../userland/toolkit/src/widgets/state.rs#L31 "disabled")
- **Layout:** hover and press change how a widget looks, never where it is.

## Keyboard focus

The app keeps a focus index over its controls; Tab and Shift-Tab move it, wrapping round the
ends, as the dialog buttons do. [`dialog/keys.rs:29`](../../../../userland/toolkit/src/widgets/dialog/keys.rs#L29 "next_focus") The focused widget gets `focused: true` and draws the
`focus_ring` colour of its roles. [`widgets/state.rs:25`](../../../../userland/toolkit/src/widgets/state.rs#L25 "focused") [`roles/table.rs:43`](../../../../userland/toolkit/src/theme/roles/table.rs#L43 "focus_ring")

## Tests

- `Pointer`, in `theme_proofs`: hover, a press that counts only on the widget it began on, a
  touch, and leaving the window. [`lists/pointer.rs:42`](../../../../userland/theme_proofs/src/widget_tests/lists/pointer.rs#L42 "hover_follows_the_pointer") [`lists/pointer.rs:51`](../../../../userland/theme_proofs/src/widget_tests/lists/pointer.rs#L51 "a_press_counts_only_on_the_widget_it_began_on") [`lists/pointer.rs:74`](../../../../userland/theme_proofs/src/widget_tests/lists/pointer.rs#L74 "leaving_the_window_clears_hover_and_press")
- Each app that gains hover: its proofs crate shows that a move inside one target asks for no
  repaint and a move to the next asks for one, where the app has a proofs crate.

## Open

- Open: whether the window manager tells an app the pointer left its window. If it does not, the
  last hover stays lit until the next event; a focus-loss frame could clear it. `Pointer::left`
  clears hover and press when an app is told. [`widgets/pointer.rs:59`](../../../../userland/toolkit/src/widgets/pointer.rs#L59 "left")
