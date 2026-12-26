# demo_screen_proofs libc_shim

A host stand-in for `nonos_libc`, built under that crate name, answering the kernel calls the demo apps make from one fixed machine whose display mode and driver a test sets, so every screen is drawn with values as long as those of a real boot ([`Cargo.toml:26`](Cargo.toml#L26 "nonos_libc"), [`src/lib.rs:17`](src/lib.rs#L17 "machine")). Its user is [`demo_screen_proofs`](../README.md) ([`userland/demo_screen_proofs/Cargo.toml:44`](../Cargo.toml#L44 "demo_screen_proofs_libc_shim")).

Libc files that make no call (the procstat header, the worker handoff, the deadline) are mounted as they ship ([`userland/demo_screen_proofs/libc_shim/src/lib.rs:43`](src/lib.rs#L43 "handoff")).

| File | Stands in for |
|---|---|
| [`src/machine.rs`](src/machine.rs) | the machine the demo is recorded on: processes, display mode |
| [`src/calls.rs`](src/calls.rs), [`src/time.rs`](src/time.rs) | who and when, capabilities, lookups, the display; wall clock and deadlines |
| [`src/proc.rs`](src/proc.rs), [`src/proc_types.rs`](src/proc_types.rs) | `MkProcStat` over the fixed machine, rows as the kernel writes them |
| [`src/attest.rs`](src/attest.rs), [`src/boot_attest.rs`](src/boot_attest.rs) | attestation answers, and a loader verdict of measured, as on a TPM machine |
| [`src/surface.rs`](src/surface.rs), [`src/user_mem.rs`](src/user_mem.rs) | surface registry, input kinds and memory; the kernel side of pointer checks |
| [`src/app.rs`](src/app.rs), [`src/dev.rs`](src/dev.rs), [`src/jobs.rs`](src/jobs.rs), [`src/seat.rs`](src/seat.rs), [`src/objects.rs`](src/objects.rs), [`src/quiet.rs`](src/quiet.rs) | installs, `nonos dev`, processes, worker seats, notifications and every other call, each refused or empty |
| [`src/safe_forms.rs`](src/safe_forms.rs) | the safe wrappers under the names libc gives them |

## Limits

The values are fixed, not measured: the attestation and boot verdicts here are what the screens are drawn with, not evidence of any machine ([`src/boot_attest.rs:17`](src/boot_attest.rs#L17 "measured")). No installer, process or capability grant exists on the host.
