# Writing an app: painting and controls

The rest of step 2: how an app paints its window, and how its controls take the pointer; part of [Writing an app](writing-an-app.md).

## Painting

`paint` gets a `PaintBuffer` over the window pixels, 32-bit ARGB words with a stride, a width and a height ([`userland/toolkit/src/paint/buffer.rs:17-22`](../../userland/toolkit/src/paint/buffer.rs#L17-L22 "PaintBuffer"), `PaintBuffer`). An app draws on it with the toolkit shared widgets and takes its colours from the roles of the theme, so the screen follows the theme chosen in Settings and the display scale without code of its own.

- The widgets are in `nonos_toolkit::widgets`: `Label`, `Card`, `Row`, `Button`, `Switch`, `Slider`, `Field`, `Tabs` and the rest, each built with `new` and builder calls, measured with `size` and drawn with `draw` into a `Rect` ([`userland/toolkit/src/widgets/mod.rs:64-86`](../../userland/toolkit/src/widgets/mod.rs#L64-L86 "Field"), `Label`). [The widget list](design-system/widget-list.md) says what each one is for.
- The colours are `nonos_toolkit::theme::roles()`: the ground `bg`, `surface`, `text`, `muted`, `accent` and the other roles, with the text roles checked to read on every ground in every scheme. [Colours](design-system/colours.md) lists them. An app names a role, never an ARGB value; `scripts/check_ui_literals.py` fails on a new one in a migrated app drawing code.
- The sizes are `nonos_toolkit::design::size`: the spacing scale `SPACE` and the shared heights and radii, scaled with `scale().px`. [Sizes](design-system/sizes.md) lists them.

hello paints its ground and an accent bar, then stacks four labels from the top, each as tall as its own line:

```rust
pub fn paint(fb: &mut PaintBuffer) {
    let (r, s) = (roles(), scale());
    let space = |gap: u16| s.px(u32::from(gap));
    fb.clear(r.bg.argb());
    fb.fill_rect(0, 0, fb.width, space(SPACE.xs), r.accent.argb());
    let lines = [
        Label::new("hello, NONOS").role(TextRole::Headline).ink(Ink::Accent),
        Label::new("a signed, attested capsule"),
        Label::new("built from the quickstart"),
        Label::new("press Esc to close").ink(Ink::Quiet),
    ];
    let (x, w) = (space(SPACE.xl), fb.width.saturating_sub(space(SPACE.xl) * 2));
    let mut y = x;
    for label in lines {
        let h = label.size().1;
        label.draw(fb, Rect { x, y, w, h });
        y += h + space(SPACE.sm);
    }
}
```

The skeleton reads the chosen theme from the policy store at most once a second and repaints the whole window when it changes ([`userland/app_skeleton/src/runner/theme_follow.rs:45-65`](../../userland/app_skeleton/src/runner/theme_follow.rs#L45-L65 "follow"), `follow`), so `paint` needs no theme handling. A widget the toolkit lacks is added to the shared list, not kept in the app: a folder under `userland/toolkit/src/widgets/` and its two lines in `mod.rs`, as [Widgets](design-system/widgets.md) describes.

## Controls that take the pointer

An app with buttons, switches or anything else to click keeps one `Controls<A>` from `nonos_toolkit::widgets`, where `A` is the enum of actions the app defines ([`userland/toolkit/src/widgets/mod.rs:62`](../../userland/toolkit/src/widgets/mod.rs#L62 "Controls"), `Controls`). It owns the pointer and the box of every control, so hover, press, leave and the click all come from the boxes the paint laid out, and the app writes no hit test of its own. `capsule_gui_demo` is the reference: two buttons, a switch, a checkbox and a status line, built from nothing but shared widgets.

In `paint`, `clear` the boxes, then give each control its box and action with `place`, which returns the `State` the widget draws with. `place_disabled` adds a control that draws unavailable and never acts ([`userland/toolkit/src/widgets/controls/place.rs:34-38`](../../userland/toolkit/src/widgets/controls/place.rs#L34-L38 "place_disabled"), `place`):

```rust
let c = &mut d.controls;
c.clear();
let count = Button::new("Count").kind(Kind::Primary);
let at = Rect { w: count.size().0, ..col.next(count.size().1) };
count.state(c.place(at, Action::Count)).draw(fb, at);
```

In `on_event`, hand every event to `feed` from `nonos_app_skeleton`, which maps pointer moves, presses, releases and the router leave onto `Controls` ([`userland/app_skeleton/src/input/feed.rs:28`](../../userland/app_skeleton/src/input/feed.rs#L28 "Controls"), `feed`). It answers `Step::Act(action)` for a click, `Step::Repaint` when what is lit changed, and `Step::Idle` otherwise ([`userland/capsule_gui_demo/src/gui_demo/event.rs:28-32`](../../userland/capsule_gui_demo/src/gui_demo/event.rs#L28-L32 "Repaint"), `on_event`):

```rust
match feed(&mut demo.controls, &event) {
    Step::Act(a) => demo.act(a),
    Step::Repaint => {}
    Step::Idle => return EventOutcome::Idle,
}
EventOutcome::Repaint
```

A click acts on release over the control the press began on, so a press dragged onto another control acts on nothing. An app whose controls act the moment they are pressed builds `Controls::acting_on_press()` instead. Where boxes overlap, the one placed last is on top, and a disabled box still covers what lies under it. `apps_proofs` mounts gui_demo to prove each control acts where it is drawn; a new app proof crate does the same.
