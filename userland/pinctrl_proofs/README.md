# pinctrl_proofs

`pinctrl_proofs` is the host test crate of [nonos_pinctrl](../nonos_pinctrl/README.md): it holds which controller model each `_HID` picks, pin resolution over a synthetic layout, and the Intel and AMD register arithmetic at its edges ([`lib.rs:17`](src/lib.rs#L17 "pinctrl")). It is used by no other crate; it exists to be run.

## What it proves

| Test | Property | Cite |
|---|---|---|
| `amd_ids_and_unknown_ids` | the AMD bank is picked by its ids, seven characters with a trailing zero or eight; unknown ids pick nothing | [`controller_tests.rs:24`](src/controller_tests.rs#L24 "amd_ids_and_unknown_ids") |
| `intel_controllers_are_refused_without_a_published_layout` | every Intel id is refused while no published layout exists | [`controller_tests.rs:34`](src/controller_tests.rs#L34 "intel_controllers_are_refused_without_a_published_layout") |
| `intel_stride_follows_the_revision` | pad stride is 8 bytes when the upper half of REVID is below 0x092, 16 from it (a recalled value) | [`regs_tests.rs:22`](src/regs_tests.rs#L22 "intel_stride_follows_the_revision") |
| `intel_padcfg0_offsets_and_refusals` | PADCFG0 offsets; an all-ones revision or zero PADBAR is `Absent`; past the window is `OutsideWindow` | [`regs_tests.rs:30`](src/regs_tests.rs#L30 "intel_padcfg0_offsets_and_refusals") |
| `amd_pin_registers` | pin n is at 4n inside the window, pin 256 of a 0x400 window is refused, an all-ones dword is `Absent` | [`regs_tests.rs:40`](src/regs_tests.rs#L40 "amd_pin_registers") |
| `numbers_resolve_to_their_community_and_pad` | a firmware number maps to its community and pad counted from that community | [`resolve_tests.rs:45`](src/resolve_tests.rs#L45 "numbers_resolve_to_their_community_and_pad") |
| `the_first_group_holding_a_number_wins` | overlapping groups resolve to the first | [`resolve_tests.rs:52`](src/resolve_tests.rs#L52 "the_first_group_holding_a_number_wins") |
| `gaps_and_unnumbered_groups_are_refused` | a gap or an unnumbered group refuses the pin | [`resolve_tests.rs:59`](src/resolve_tests.rs#L59 "gaps_and_unnumbered_groups_are_refused") |

The layout in `resolve_tests.rs` is made up for the proof and named after no platform ([`resolve_tests.rs:17`](src/resolve_tests.rs#L17 "synthetic")).

## Run it

```
cargo test --manifest-path userland/pinctrl_proofs/Cargo.toml
```

Run here on 2026-12-14: 8 tests passed, 0 failed.

## Limits

- The expected register values are the recalled, unverified facts of `nonos_pinctrl`; the tests hold the arithmetic, not the hardware.
- No real Intel layout exists to test.
