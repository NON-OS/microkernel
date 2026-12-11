# Building an app with the toolkit

A screen drawn entirely with the design system, followed through the real `capsule_clock`: its window, its controls, hover and press, the theme and the display scale. [Writing an app](../writing-an-app.md) covers the capsule itself, its manifest and its build; this page covers what it draws.

## What you build

The Clock is four tabs, Clock, Stopwatch, Timer and Set, over a tab strip, with a row of buttons under each. It is 23 files and depends on three crates: `nonos_libc`, `nonos_app_skeleton` and `nonos_toolkit` (`userland/capsule_clock/Cargo.toml`). It writes no colour and no pixel size of its own.

| Piece | Where | What it does |
|---|---|---|
| Entry | [`userland/capsule_clock/src/main.rs`](../../../userland/capsule_clock/src/main.rs) | `run(clock::Clock::new)` hands the app to the skeleton |
| App | [`userland/capsule_clock/src/clock/app.rs`](../../../userland/capsule_clock/src/clock/app.rs) | the `App` trait of the skeleton: manifest, events, paint, tick |
| Manifest | [`userland/capsule_clock/src/clock/manifest.rs`](../../../userland/capsule_clock/src/clock/manifest.rs) | the window: title, logical size, input |
| Controls | [`userland/capsule_clock/src/clock/controls.rs`](../../../userland/capsule_clock/src/clock/controls.rs) | the logical rect of every button and the one hit test |
| Hover | [`userland/capsule_clock/src/clock/hover.rs`](../../../userland/capsule_clock/src/clock/hover.rs) | the `Pointer`, what is under it and how each control looks |
| Paint | `src/clock/paint*.rs` | widgets drawn into the controls' rects |

## 1. The window, in logical pixels

The manifest asks for 360 by 440 ([`userland/capsule_clock/src/clock/manifest.rs:19-38`](../../../userland/capsule_clock/src/clock/manifest.rs#L19-L38 "WIDTH")). Those are [logical pixels](sizes.md): the skeleton multiplies them by the [display scale](scaling.md) before it opens the window, so the Clock gets 720 by 880 of content on a 2x panel without saying anything about it ([`userland/app_skeleton/src/runner/fit_display.rs:52-54`](../../../userland/app_skeleton/src/runner/fit_display.rs#L52-L54 "scale")). It also asks for pointer moves and button presses, which hover needs.

## 2. Controls: one rect, one hit test

The buttons of each tab are constant logical rects, the two of the Stopwatch at `(40, 300)` and `(190, 300)`, 130 by 46 ([`userland/capsule_clock/src/clock/controls.rs:71-76`](../../../userland/capsule_clock/src/clock/controls.rs#L71-L76 "target_at")). `keys(tab)` turns them into screen rects through `scale().px`, and `target_at` answers what is at a point, the tab strip first and then the keys ([`userland/capsule_clock/src/clock/controls.rs:71-76`](../../../userland/capsule_clock/src/clock/controls.rs#L71-L76 "target_at")). The painter draws into `keys()` and the click handler asks `target_at`, which asks `keys()`: one function, so a click always lands on the control drawn there.

## 3. Drawing with widgets

`paint` clears the window to the `bg` role of the theme, draws the tab in force, then the strip ([`userland/capsule_clock/src/clock/paint.rs:41-50`](../../../userland/capsule_clock/src/clock/paint.rs#L41-L50 "paint")). The buttons of the Stopwatch are two widgets:

```rust
let k = keys(Tab::Stopwatch);
Button::new(label).kind(Kind::Primary).state(look(state, Target::Key(0))).draw(fb, k[0]);
Button::new("Reset").state(look(state, Target::Key(1))).draw(fb, k[1]);
```

([`userland/capsule_clock/src/clock/paint_stopwatch.rs:38-44`](../../../userland/capsule_clock/src/clock/paint_stopwatch.rs#L38-L44 "roles")). The strip is `Tabs::new(&LABELS, index)` drawn into `bar(width)`, a rect whose top and height go through `scale().px` ([`userland/capsule_clock/src/clock/tabs.rs:45-52`](../../../userland/capsule_clock/src/clock/tabs.rs#L45-L52 "bar"); [`userland/capsule_clock/src/clock/paint_tabbar.rs:24-30`](../../../userland/capsule_clock/src/clock/paint_tabbar.rs#L24-L30 "paint")). Colour comes only from `roles()`, inside the widgets or, for the readout, as `roles().text`.

## 4. Hover and press

The Clock keeps a toolkit `Pointer` and the control under it in its state ([`userland/capsule_clock/src/clock/state.rs:46-48`](../../../userland/capsule_clock/src/clock/state.rs#L46-L48 "Pointer")). `on_pointer` passes each move, release and leave to the pointer, then `rehover` names the control under it again and asks for a repaint only if that changed ([`userland/capsule_clock/src/clock/hover.rs:42-56`](../../../userland/capsule_clock/src/clock/hover.rs#L42-L56 "rehover")). `look(t)` gives a control its `State`, asking the pointer only for the control under it ([`userland/capsule_clock/src/clock/hover.rs:50-56`](../../../userland/capsule_clock/src/clock/hover.rs#L50-L56 "State")). A press is recorded in `on_event` before the click is handled ([`userland/capsule_clock/src/clock/app.rs:40-54`](../../../userland/capsule_clock/src/clock/app.rs#L40-L54 "on_event")).

## 5. Theme and scale, for free

Nothing in the Clock reads the theme setting or the display. The loop of the skeleton follows the theme the person picks ([Themes](themes.md)) and sets the scale from the display ([Display scale](scaling.md)); the widgets and `scale().px` pick both up on the next paint.

## 6. Proving it

`apps_proofs` mounts the source of the Clock itself and runs it at 1x, 1.25x, 1.5x and 2x. It checks that the tab bar and every button are their 1x rects through `scale().px`, that a click or a hover names the control drawn there, and that the buttons of one tab never overlap ([`userland/apps_proofs/tests/clock_controls_scale.rs:24-33`](../../../userland/apps_proofs/tests/clock_controls_scale.rs#L24-L33 "apps_proofs"); `:86-87`, `the_controls_scale_and_still_name_what_is_drawn_at_every_scale`). It is its own test binary, so moving the process-wide scale races no other test.

## What the Clock does not show

- Keyboard focus. The Clock has none; Settings keeps a focus cursor per page ([Widgets](widgets.md#hover-press-and-focus)).
- A scrolled pane. A list longer than its window draws through `Scrolled` and hit-tests at the y of the pointer plus the scroll.
- `Controls`, which packs the pointer and the hit boxes into one value. The Clock keeps the two apart, which reads more plainly at this size.
