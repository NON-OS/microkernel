# Migration

The design system is built first, in the toolkit: roles, sizes, then the version 1 widgets. [`roles/table.rs:25`](../../../../userland/toolkit/src/theme/roles/table.rs#L25 "bg") [`widgets/mod.rs:22`](../../../../userland/toolkit/src/widgets/mod.rs#L22 "pub") Apps
then move over one per commit, in this order.

| Step | Apps | Why there |
|---|---|---|
| 1 | Settings | most version 1 widgets come from it |
| 2 | App Store | square cards become the shared round ones; drops its own text, wrap and scrollbar |
| 3 | Process Manager | its sidebar is nearly Settings' own; its tables moved to `Table` in round 2 |
| 4 | About, Snake, hello, qrgen, mdview, prove, gui_demo, egui_proof | roles only, little to move |
| 5 | the other `app_skeleton` apps, one per commit | file manager, calculator, clock and the rest |
| 6 | Browser, Text Editor, Terminal, Audio player | own palettes; the first three gain "System" |
| 7 | desktop shell | its own loop, translucent glass and raw fills; needs a boot |

Steps 1 to 7 are done, one commit per app, and need a boot to confirm on screen: each migrated
folder is in the literal check. [`scripts/check_ui_literals.py:36`](../../../../scripts/check_ui_literals.py#L36 "SCOPES") The literals left are listed in its baseline, a list that may only shrink. [`scripts/check_ui_literals.py:22`](../../../../scripts/check_ui_literals.py#L22 "shrink")

The installer, the wallet and `boot_splash` keep their own brand look and are not migrated. The
setup wizard keeps its own constants: it runs before any choice exists.

## Moving one app

1. Map each colour constant to a role. A constant that only shapes one widget goes away with that
   widget. The commit carries the mapping table.
2. Replace each hand-drawn widget with the shared one, and delete the private file.
3. Delete the `theme.rs` and `metrics.rs` entries left unused.
4. Run `cargo check` for the user target. The app proofs crate must still pass.
5. Record the UI line count before and after.

## Settings, mapped

| Settings | Role |
|---|---|
| `WINDOW_BG` | `bg` [`roles/table.rs:25`](../../../../userland/toolkit/src/theme/roles/table.rs#L25 "bg") |
| `SIDEBAR_BG` | `sunken` [`ui/sidebar.rs:36`](../../../../userland/capsule_settings/src/settings/ui/sidebar.rs#L36 "sunken") |
| `CARD_BG` | `surface` |
| `PILL_BG`, `SEARCH_BG` | `raised` |
| `CARD_BORDER`, `ROW_LINE`, `SIDEBAR_LINE` | `border` |
| `PILL_BORDER`, `SEARCH_BORDER` | `border_strong` |
| `TITLE_FG`, `CARD_TITLE_FG`, `LABEL_FG`, `SEARCH_FG` | `text` |
| `VALUE_FG` | `text_2` |
| `NAV_FG`, `SUBTITLE_FG`, `CARD_NOTE_FG`, `IDLE` | `muted` |
| `SUBLABEL_FG`, `SEARCH_PLACEHOLDER` | `quiet`, which also fixes its 4.26:1 [`roles/table.rs:36`](../../../../userland/toolkit/src/theme/roles/table.rs#L36 "quiet") |
| `ACCENT`, `OK`, `WARN` | `accent`, `ok`, `warn` |
| `NAV_FG_ACTIVE`, `NAV_BG_ACTIVE`, `NAV_BORDER_ACTIVE` | `accent_text`, `accent_wash`, `accent_edge` |
| `FOCUS_RING`, `ROW_HOVER_BG` | `focus_ring`, `hover_wash` [`roles/table.rs:44`](../../../../userland/toolkit/src/theme/roles/table.rs#L44 "hover_wash") |
| `SWITCH_*`, `TRACK_BG` | inside `Switch` and `Slider` [`widgets/mod.rs:50`](../../../../userland/toolkit/src/widgets/mod.rs#L50 "switch") [`widgets/mod.rs:47`](../../../../userland/toolkit/src/widgets/mod.rs#L47 "slider") |

## Per-app choices

- The Browser, the Text Editor and the Terminal keep their own theme picker, and each
  gains "System", which follows the OS theme and is the default. The Text Editor and the
  Terminal list it first [`theme/active.rs:57`](../../../../userland/capsule_text_editor/src/editor/theme/active.rs#L57 "System") [`prefs/types.rs:1`](../../../../userland/capsule_terminal/src/term/prefs/types.rs#L1 "System"); the Browser lists it after Light and Dark, and a
  saved choice with no appearance reads as System. [`settings/caption.rs:23`](../../../../userland/capsule_browser/src/browser/paint/settings/caption.rs#L23 "APPEARANCE") [`store/decode.rs:32`](../../../../userland/capsule_browser/src/browser/shell/store/decode.rs#L32 "System")
- Colours shift slightly where an app value and the shared formula differ. For example, the
  cards of the App Store become round. A migration accepts that shift; it does not add a role to
  match one app.

## Keeping it clean

- `scripts/check_ui_literals.py`, beside `check_allows.py`, fails on a new ARGB literal under
  `toolkit/src/widgets/` and in each migrated app UI folder, against
  `scripts/baselines/ui-literals.txt`. An app joins its `SCOPES` as it moves. [`scripts/check_ui_literals.py:32`](../../../../scripts/check_ui_literals.py#L32 "BASELINE") [`scripts/check_ui_literals.py:20`](../../../../scripts/check_ui_literals.py#L20 "ARGB")
- `theme_proofs` and the check are proposed for CI in a separate change, since that binds everyone.

## Done when

- Every version 1 widget is in `widgets/`, with its tests passing in `theme_proofs`.
- Every migrated app draws only with widgets and roles, and the literal check passes over them.
- On a boot, changing the theme in Settings restyles every migrated app and the shell within
  about a second. The boot needs two `make nonos-mk-run` runs, and the staged `kernel.bin` is
  checked for a changed capsule before the screen is trusted.
- Every role meets its floor in all 10 schemes and in high contrast. [`schemes/table.rs:38`](../../../../userland/toolkit/src/theme/schemes/table.rs#L38 "SCHEMES")
- Each defect in [Current state](current-state.md) is fixed, or is filed as an issue.
- `docs/userland/writing-an-app.md` builds its example screen from widgets.
