# Current state

Paths are under `userland/`. This page set out from a survey of how apps drew before the shared
widgets, taken with ADR 0001 in place; the counts of that survey are not kept in the tree, so
this page keeps what the tree still shows, and the defects found, with where each stands now.

## How apps draw today

- Settings keeps its own panel metrics, read once at the display scale in force, no longer a
  fixed 1x. [`ui/metrics.rs:19`](../../../../userland/capsule_settings/src/settings/ui/metrics.rs#L19 "scale")
- The house colours a hand-written app types again live once in the toolkit palette:
  `0xFF35C4E2` is `ACCENT` and `0xFF0B1319` is `BACKGROUND`. [`theme/palette.rs:49`](../../../../userland/toolkit/src/theme/palette.rs#L49 "ACCENT") [`theme/palette.rs:37`](../../../../userland/toolkit/src/theme/palette.rs#L37 "BACKGROUND")

## What the toolkit already has

| Module | Holds |
|---|---|
| `theme/schemes/` | 10 schemes, one for each of the 10 `THEME_LABELS`, and `HIGH_CONTRAST` [`schemes/table.rs:38`](../../../../userland/toolkit/src/theme/schemes/table.rs#L38 "SCHEMES") [`src/theme_labels.rs:17`](../../../../userland/policy_proto/src/theme_labels.rs#L17 "THEME_LABELS") [`schemes/contrast.rs:38`](../../../../userland/toolkit/src/theme/schemes/contrast.rs#L38 "HIGH_CONTRAST") |
| `theme/select.rs` | `theme_of`, the scheme for a label index and the high-contrast flag [`theme/select.rs:24`](../../../../userland/toolkit/src/theme/select.rs#L24 "theme_of") |
| `theme/derive.rs`, `legible.rs`, `contrast.rs` | `mix`, `with_alpha`, `muted`, `quiet`, contrast floors [`theme/derive.rs:33`](../../../../userland/toolkit/src/theme/derive.rs#L33 "mix") [`theme/legible.rs:45`](../../../../userland/toolkit/src/theme/legible.rs#L45 "quiet") [`theme/contrast.rs:47`](../../../../userland/toolkit/src/theme/contrast.rs#L47 "BODY") |
| `theme/store/` | the theme in force in this process, with a revision [`store/theme.rs:34`](../../../../userland/toolkit/src/theme/store/theme.rs#L34 "revision") |
| `theme/palette.rs` | fixed house colours [`theme/palette.rs:40`](../../../../userland/toolkit/src/theme/palette.rs#L40 "SURFACE") |
| `decorations/metrics.rs` | window-frame sizes [`decorations/metrics.rs:19`](../../../../userland/toolkit/src/decorations/metrics.rs#L19 "BORDER_PX") |

`theme_proofs` checks every scheme against its name. [`src/scheme_tests.rs:24`](../../../../userland/theme_proofs/src/scheme_tests.rs#L24 "every_theme_name_has_a_scheme")
`theme_proofs` already checks every scheme against the WCAG floors; its 28 tests pass.

## How a theme choice travels today

The policy store keeps `Field::Theme` (0x0106, a u8 over the `THEME_LABELS`) and
`Field::HighContrast` (0x0111, a bool). [`src/field.rs:25`](../../../../userland/policy_proto/src/field.rs#L25 "Theme") [`src/field.rs:36`](../../../../userland/policy_proto/src/field.rs#L36 "HighContrast") Settings shows the theme in its
appearance block. [`blocks/appearance.rs:28`](../../../../userland/capsule_settings/src/settings/schema/blocks/appearance.rs#L28 "Theme") Every app built on `app_skeleton` reads both at most once a second
and takes a change into the theme store of its process. [`runner/theme_follow.rs:17`](../../../../userland/app_skeleton/src/runner/theme_follow.rs#L17 "once") [`runner/theme_follow.rs:59`](../../../../userland/app_skeleton/src/runner/theme_follow.rs#L59 "HighContrast")

## Defects found

| Where | Defect | Now |
|---|---|---|
| `app_skeleton` toolkit theme client | `mk_ipc_call` with no timeout | gone with the handshake: the theme is read from the policy store [`runner/theme_follow.rs:53`](../../../../userland/app_skeleton/src/runner/theme_follow.rs#L53 "Theme") |
| `app_skeleton/src/runner/paint_frame.rs` | the damage path skipped the theme check, so a new theme waited for a full paint | `theme_follow` takes the change [`runner/theme_follow.rs:51`](../../../../userland/app_skeleton/src/runner/theme_follow.rs#L51 "store") |
| `toolkit/src/theme/schemes/mod.rs` | its comment named a test that is `every_theme_name_has_a_scheme` in `theme_proofs` | fixed [`src/scheme_tests.rs:24`](../../../../userland/theme_proofs/src/scheme_tests.rs#L24 "every_theme_name_has_a_scheme") |
| `toolkit/src/theme/legible.rs` | the doc comment on `MUTED_TARGET` stopped mid-sentence | fixed [`theme/legible.rs:25`](../../../../userland/toolkit/src/theme/legible.rs#L25 "MUTED_TARGET") |
| the toolkit service wire | not described in `docs/userland/ipc-services.md` or `abi/` | in the service pages [`userland/ipc-services.md:61`](../../ipc-services.md#L61 "toolkit") |
