# power_proofs

Host proofs for the wiped power-off from the desktop. It mounts the rule, the sender check, the wire and the request protocol of `capsule_power` and the request frame of the desktop shell by `#[path]` ([`lib.rs:24`](src/lib.rs#L24 "frame")), and reads the kernel, shell and installer sources as text for the glue between them. It shows that only the shell can power the machine off, that the installers may restart it and nothing more, and that only the `Off` of the rule reaches `AdminShutdown` in the kernel. No other crate depends on it; the flake runs it as the check `proofs-power_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it holds

| File | Role |
|---|---|
| [`lib.rs`](src/lib.rs#L28 "rule") | mounts `frame.rs`, `protocol/`, `rule.rs`, `who.rs` and `wire.rs` from the two capsules |
| [`protocol_tests.rs`](src/protocol_tests.rs#L33 "a_request_reads_to_its_op_id_and_payload") | the capsule's own request frame, read and answered |
| [`off_wire_tests.rs`](src/off_wire_tests.rs#L34 "only_the_exact_header_is_well_formed") | the 20-byte request header |
| [`userland/power_proofs/src/rule_tests.rs:28`](src/rule_tests.rs#L28 "only_a_well_formed_request_from_the_shell_powers_off") | the rule, and the shell frame against the capsule frame |
| [`who_tests.rs`](src/who_tests.rs#L37 "an_installer_may_restart_and_may_not_power_off") | telling the shell from the installers by the kernel-stamped sender |
| [`glue_tests.rs`](src/glue_tests.rs#L32 "a_poff_frame_goes_to_power_off_with_the_senders_standing"), [`kernel_glue_tests.rs`](src/kernel_glue_tests.rs#L34 "the_kernel_registers_power_off_at_spawn_on_the_declared_port"), [`userland/power_proofs/src/installer_glue_tests.rs:40`](src/installer_glue_tests.rs#L40 "the_installers_send_the_power_ports_reboot") | source-text checks across capsule, kernel, shell and installers |

## What it proves

| Property | Test |
|---|---|
| Exactly the 20-byte header is well formed; any change to magic, version, op, flags, reserved or length is not; a refusal echoes the header with the status at offset 20 | [`off_wire_tests.rs:34`](src/off_wire_tests.rs#L34 "only_the_exact_header_is_well_formed"), [`:56`](src/off_wire_tests.rs#L56 "a_refusal_echoes_the_header_and_its_status") |
| A request reads to its op, flags, id and stated payload; one short of the header, under another magic or version, or stating more payload than it carries is refused with its cause and its id; a reply is the header around a status | [`protocol_tests.rs:33`](src/protocol_tests.rs#L33 "a_request_reads_to_its_op_id_and_payload"), [`:45`](src/protocol_tests.rs#L45 "each_refusal_names_its_cause_and_the_request"), [`:63`](src/protocol_tests.rs#L63 "a_reply_carries_its_status_after_the_header") |
| Reboot is open to the shell and installers, shutdown and power-off to the shell only | [`userland/power_proofs/src/rule_tests.rs:37`](src/rule_tests.rs#L37 "reboot_is_the_shells_and_the_installers_and_shutdown_the_shells"), [`who_tests.rs:37`](src/who_tests.rs#L37 "an_installer_may_restart_and_may_not_power_off") |
| The request the shell sends is the frame the capsule accepts, and a refusal reads back as one | [`userland/power_proofs/src/rule_tests.rs:48`](src/rule_tests.rs#L48 "the_shells_request_is_the_frame_the_capsule_accepts"), [`userland/power_proofs/src/rule_tests.rs:61`](src/rule_tests.rs#L61 "a_refusal_reads_back_as_a_refusal_to_the_same_request") |
| The kernel list that may address `power.off` names the shell and both installers only | [`who_tests.rs:63`](src/who_tests.rs#L63 "the_kernels_list_names_the_shell_and_both_installers_only") |
| Only the `Off` of the rule reaches `AdminShutdown`, which is the zerostate terminate | [`glue_tests.rs:40`](src/glue_tests.rs#L40 "only_the_rules_off_reaches_admin_shutdown"), [`kernel_glue_tests.rs:57`](src/kernel_glue_tests.rs#L57 "admin_shutdown_is_zerostates_terminate") |
| The kernel registers `power.off` at spawn on the port `Capsule.mk` declares | [`kernel_glue_tests.rs:34`](src/kernel_glue_tests.rs#L34 "the_kernel_registers_power_off_at_spawn_on_the_declared_port") |
| The installers restart through the `power` port and hold no `Admin` | [`userland/power_proofs/src/installer_glue_tests.rs:40`](src/installer_glue_tests.rs#L40 "the_installers_send_the_power_ports_reboot"), [`userland/power_proofs/src/installer_glue_tests.rs:56`](src/installer_glue_tests.rs#L56 "neither_installer_holds_admin") |

## Run it

```sh
cargo test --manifest-path userland/power_proofs/Cargo.toml
```

Run on 2026-12-14: 20 passed, 0 failed.

The frames are also fuzzed: [`fuzz/`](fuzz/README.md) holds the
`power_frames` target, run nightly from `fuzz/targets.json`.

## Limits

- The glue tests match source text, not running code; a rewrite that keeps behaviour but changes the text fails them, and one that keeps the text but changes behaviour passes.
- Nothing here wipes a disk or powers off a machine; that path is exercised only on an image.
