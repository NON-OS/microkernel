# Phases 14 to 17: the large apps, scale, and the end

## Phase 14: the terminal, the text editor and the browser

Each keeps its own named themes beside System and keeps its content
painters: the VT grid, the document canvas, the web page. The named themes are fixed colours by
choice, and the literal check skips them. [`scripts/check_ui_literals.py:71`](../../../../scripts/check_ui_literals.py#L71 "SKIP") The widgets the steps name are the toolkit
modules of the same names. [`widgets/mod.rs:52`](../../../../userland/toolkit/src/widgets/mod.rs#L52 "tabs") [`widgets/mod.rs:31`](../../../../userland/toolkit/src/widgets/mod.rs#L31 "icon_button") [`widgets/mod.rs:35`](../../../../userland/toolkit/src/widgets/mod.rs#L35 "menu") [`widgets/mod.rs:54`](../../../../userland/toolkit/src/widgets/mod.rs#L54 "toast") [`widgets/mod.rs:55`](../../../../userland/toolkit/src/widgets/mod.rs#L55 "tooltip")

| Step | App | Change |
|---|---|---|
| 14.1 | Terminal | Tabs replaces `tab_pill` and `tab_chip`. IconButton replaces `toolbar` and `tool_icon`. Menu replaces the command palette. Row and Field replace the header, footer, rails and find bar. The search highlight gets its own floor, which fixes 2.58:1 in Solarized. |
| 14.2 | Text Editor | Menu replaces the menu bar, the ribbon drops and the sidebar menu. IconButton replaces ribbon cells. Tabs replaces the tab bar. Switch, Row and NavItem replace `widget/*`. Card and Row make up the settings screen. The theme picker shows the name of the current theme. |
| 14.3 | Browser: toolbar | IconButton and Pill replace `toolbar/buttons`, `pill`, `route`. |
| 14.4 | Browser: tab bar and sidebar | Tabs, NavItem and SectionHeader. |
| 14.5 | Browser: settings page | Button, Field, Separator, Row. |
| 14.6 | Browser: pop-ups | `select_list` becomes Menu, `bubble` Tooltip, `short_notice` Toast. |
| 14.7 | Browser: pages, start and reader chrome | Row, SectionHeader, Card, Pill, Button. |
| 14.8 | Browser: helpers | Its `wrap.rs`, `fit_text.rs` and both `Rect`s give way to those of the toolkit. `paint/tokens/` keeps only what the named Light and Dark need. |

Each Browser step is one commit with `capsule_browser_proofs`, `capsule_browser_html_proofs` and
`browser_http_proofs` passing. [`capsule_browser_proofs/Cargo.toml:8`](../../../../userland/capsule_browser_proofs/Cargo.toml#L8 "name") [`capsule_browser_html_proofs/Cargo.toml:9`](../../../../userland/capsule_browser_html_proofs/Cargo.toml#L9 "name") [`browser_http_proofs/Cargo.toml:10`](../../../../userland/browser_http_proofs/Cargo.toml#L10 "name")

## Phase 15: the last screens, the helpers and the gate

The login screen and the input probe are in the literal check. [`scripts/check_ui_literals.py:63`](../../../../scripts/check_ui_literals.py#L63 "capsule_login") [`scripts/check_ui_literals.py:64`](../../../../scripts/check_ui_literals.py#L64 "capsule_input_probe")

| Step | Change | Commit |
|---|---|---|
| 15.1 | Login screen: `LOCKED_BG` and `BAR_COLOR` become roles, and it follows the theme | `refactor(login): take its colours from the theme` |
| 15.2 | Input probe: the same | `refactor(input_probe): take its colours from the theme` |
| 15.3 | Each wrap or truncate left in an app gives way to `widgets::text`, and the `Rect` of each app to those of the toolkit, where the types agree | one commit per app |
| 15.4 | `check_ui_literals.py` baseline is emptied of every closed site, and each migrated folder is in `SCOPES` | `chore(scripts): close the literal baseline` |
| 15.5 | The builders the app moves asked for, each with proofs, then the apps that worked round them use them: `Table` per-column ink and cell rects; `Row` icon and label ink; `NavItem` and `Button` glyph slots; `Card` icon and figure; `Progress` steps; `Pill` min width and filled tone; a tonal `Button` kind; `text::fit` and mono helpers; chevron, close and app glyph `IconId`s | `feat(toolkit): ...`, one per builder |

## Phase 16: display scale

These steps follow [Display scale](../scaling.md). The toolkit keeps one scale in quarters,
read through `scale().px` [`design/scale.rs:43`](../../../../userland/toolkit/src/design/scale.rs#L43 "px") and set by `set_scale` [`design/scale.rs:71`](../../../../userland/toolkit/src/design/scale.rs#L71 "set_scale"); the skeleton now
passes the quarters it works out from the window [`runner/chrome.rs:83`](../../../../userland/app_skeleton/src/runner/chrome.rs#L83 "set_scale"), and fits the window to the display at
start. [`runner/boot.rs:72-73`](../../../../userland/app_skeleton/src/runner/boot.rs#L72-L73 "fit_to_display")

| Step | Change | Boot |
|---|---|---|
| 16.1 | The skeleton calls `set_scale`, still passing 4 | no |
| 16.2 | Each app `metrics.rs` turns logical, read through `scale().px`, one app per commit, with its proofs at 4, 5, 6 and 8 quarters | no |
| 16.3 | `fit_display` grows the content area by the scale | yes |
| 16.4 | The skeleton passes the real quarters | yes, on a 1× panel and on a large one |

## Phase 17: retire, verify and boot

| Step | Change |
|---|---|
| 17.1 | Retire `theme/chrome/`, `components/` and `design/color.rs`, each in its own commit, once nothing reads them |
| 17.2 | The toolkit service unused theme operations, and `component_render`: a wire change, proposed to the maintainers first |
| 17.3 | The start-up wait for the toolkit service: the maintainers decide |
| 17.4 | Verification: every proofs crate, every touched crate `cargo check` against its baseline, `make nonos-mk-static` |
| 17.5 | On a machine with the full toolchain: `make nonos-mk-verify`, `nix flake check`, and the boot |

## Done when

[Migration, round 2](migration-2.md) lists the conditions. One pull request follows, if the
maintainers ask for one.
