# Phases 9 and 10: interaction and the version 2 widgets

## Phase 9: hover, press and focus

| Step | Change | Files | Proof | Commit |
|---|---|---|---|---|
| 9.1 | `Pointer`, as [Interaction](interaction.md) specifies | [`widgets/pointer.rs:23`](../../../../userland/toolkit/src/widgets/pointer.rs#L23 "Pointer") [`widgets/mod.rs:38`](../../../../userland/toolkit/src/widgets/mod.rs#L38 "pointer") | [`lists/pointer.rs:51`](../../../../userland/theme_proofs/src/widget_tests/lists/pointer.rs#L51 "a_press_counts_only_on_the_widget_it_began_on"): hover, a press begun and ended on one widget, touch | `feat(toolkit): a Pointer apps feed, and the State it gives` |
| 9.2 | Settings: hover and press on rows, switches, sliders, sidebar and search; the focus ring on its cursor | `capsule_settings/src/settings/ui/`, its event path | `capsule_settings_proofs`: a move inside one row asks for no repaint, and a move to the next asks for one | `feat(settings): rows and controls answer the pointer` |
| 9.3 | App Store: the same for cards, tabs and buttons; fix the tab highlight 4 px narrower than its click area | `capsule_app_store/src/store/ui/` | its proofs, and a test that the highlight of each tab equals its hit box | `feat(app_store): cards and tabs answer the pointer` |
| 9.4 | Process Manager: the same for the sidebar and its controls | `capsule_process_manager/src/pm/ui/` | `apps_proofs` or its own crate | `feat(process_manager): controls answer the pointer` |

## Phase 10: the version 2 widgets

Each widget is one folder under `toolkit/src/widgets/`, plus its two lines in `widgets/mod.rs`
and its row moved from "Later" to a table in [Widget list](../widget-list.md). Each gets
`theme_proofs/src/widget_tests/<name>.rs` and `<name>_read.rs`: bounds in every state at three
scales and four box sizes, hit agreeing with draw, and ink read back from pixels at its floor in
every scheme.

| Step | Widget | Needs first | Commit |
|---|---|---|---|
| 10.1 | `Column` [`widgets/column.rs:24`](../../../../userland/toolkit/src/widgets/column.rs#L24 "Column") | none | `feat(toolkit): a Column that hands out rectangles` |
| 10.2 | `Checkbox` and `Radio` [`widgets/mod.rs:24`](../../../../userland/toolkit/src/widgets/mod.rs#L24 "checkbox") [`widgets/mod.rs:40`](../../../../userland/toolkit/src/widgets/mod.rs#L40 "radio") | none | `feat(toolkit): Checkbox and Radio widgets` |
| 10.3 | `IconButton` [`icon_button/build.rs:26`](../../../../userland/toolkit/src/widgets/icon_button/build.rs#L26 "IconId") | `Button` kinds and the `icons` API | `feat(toolkit): an IconButton widget` |
| 10.4 | `Tooltip`, with its placement [`tooltip/place.rs:32`](../../../../userland/toolkit/src/widgets/tooltip/place.rs#L32 "place") | `rect` helpers | `feat(toolkit): a Tooltip widget` |
| 10.5 | `Toast` [`toast/build.rs:59`](../../../../userland/toolkit/src/widgets/toast/build.rs#L59 "tone") | `Tone` | `feat(toolkit): a Toast widget` |
| 10.6 | `Menu`, with `place` and separators [`menu/place.rs:31`](../../../../userland/toolkit/src/widgets/menu/place.rs#L31 "place") | `Pointer` | `feat(toolkit): a Menu widget drawn in the app window` |
| 10.7 | `Dialog` [`dialog/build.rs:78`](../../../../userland/toolkit/src/widgets/dialog/build.rs#L78 "buttons") | `Button`, `scrim` | `feat(toolkit): a Dialog widget` |
| 10.8 | `Table`, with `Col` widths and `Cell` hits [`table/col.rs:29`](../../../../userland/toolkit/src/widgets/table/col.rs#L29 "Col") [`table/hit.rs:26`](../../../../userland/toolkit/src/widgets/table/hit.rs#L26 "Cell") | `rect::share`, `Scrolled` | `feat(toolkit): a Table widget` |

Particular proofs:

- **Menu:** `place` keeps the menu inside `bounds`, and a heading or dead row is never hit.
  [`menus/menu_place.rs:67`](../../../../userland/theme_proofs/src/widget_tests/menus/menu_place.rs#L67 "menu_stays_inside_bounds_with_no_room_by_the_anchor") [`menus/menu_dead.rs:51`](../../../../userland/theme_proofs/src/widget_tests/menus/menu_dead.rs#L51 "menu_hit_is_never_a_dead_row_padding_or_off_the_menu")
- **Dialog:** the hit of each button is that of its `Button`, and the scrim covers the whole `at`. [`widget_tests/dialog_hit.rs:60`](../../../../userland/theme_proofs/src/widget_tests/dialog_hit.rs#L60 "dialog_hit_is_each_buttons_own_hit_and_nothing_else") [`dialogs/dialog_scrim.rs:55`](../../../../userland/theme_proofs/src/widget_tests/dialogs/dialog_scrim.rs#L55 "dialog_scrim_covers_its_box_round_a_centred_panel")
- **Table:** the head rects tile the top over their cells; a hit lands inside the rect of what
  it names; a cell stays in its own column. [`lists/table_place_head.rs:58`](../../../../userland/theme_proofs/src/widget_tests/lists/table_place_head.rs#L58 "table_head_rects_tile_the_top_over_their_cells") [`lists/table_place_hit.rs:50`](../../../../userland/theme_proofs/src/widget_tests/lists/table_place_hit.rs#L50 "table_hit_lands_inside_the_rect_of_what_it_names") [`lists/table_cells.rs:40`](../../../../userland/theme_proofs/src/widget_tests/lists/table_cells.rs#L40 "table_cells_stay_in_their_own_column")
- **Tooltip:** placed inside `bounds` whichever side of the anchor it opens on. [`dialogs/tooltip_place.rs:67`](../../../../userland/theme_proofs/src/widget_tests/dialogs/tooltip_place.rs#L67 "tooltip_stays_inside_bounds_with_no_room_by_the_anchor")

## Done when

- `widgets/mod.rs` lists every version 2 widget and `Pointer`. [`widgets/mod.rs:55`](../../../../userland/toolkit/src/widgets/mod.rs#L55 "tooltip")
- `theme_proofs` passes with every new test.
- `docs/userland/design-system/widget-list.md` shows them as built.
- Settings, App Store and Process Manager show hover, press and focus.
