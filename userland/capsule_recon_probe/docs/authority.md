# capsule_recon_probe: authority, placement and tests

This page covers the authority the probe holds, where it runs, and its tests.

## Authority

`CAPSULE_REQUIRED_CAPS := 0x5D`: CoreExec, Network (its sockets, through `net.sockets`), IPC,
Memory and FileSystem (scope, signature, trust root and audit log, through `vfs`)
([Capsule.mk](../Capsule.mk#L40 "CAPSULE_REQUIRED_CAPS"),
[Capsule.mk](../Capsule.mk#L46 "CAPSULE_IPC_PEERS")). `CAPSULE_OPTIONAL_CAPS := 0x100`, Debug
([Capsule.mk](../Capsule.mk#L41 "CAPSULE_OPTIONAL_CAPS")). The kernel copy of the grant is `CAPS`
in `src/userspace/capsule_recon_probe/mod.rs`
([`mod.rs:45`](../../../src/userspace/capsule_recon_probe/mod.rs#L45 "CAPS")); the tool registry
spawns it with that, and refuses to run it for a caller that does not itself hold those bits
([`src/userspace/tool_capsules/run.rs:65`](../../../src/userspace/tool_capsules/run.rs#L65 "check"),
[`bound.rs:6`](../../../src/userspace/tool_capsules/bound.rs#L6 "SpawnWindow")). It reaches the
kernel through the std layer; it starts no process and touches no device. Its traffic goes in
the clear: there is no TLS ([`bersaglio.rs:9`](../src/bersaglio.rs#L9 "https")).

## Where it runs

Feature `nonos-capsule-recon-probe`, service `service:5210:tool.recon-probe`, reply
`reply:5211:endpoint.tool.recon-probe.reply`
([Capsule.mk](../Capsule.mk#L29-L32 "CAPSULE_FEATURE")). No feature set in the root `Cargo.toml`
turns the feature on but `nonos-recon-probe-lab`
([`Cargo.toml:228-231`](../../../Cargo.toml#L228-L231 "nonos")); an image has the probe only when
its build names one of them. A `vfs` built without `seed-recon-lab` seeds no trust root
([`seed.rs:78-87`](../../capsule_vfs/src/store/fdtable/seed.rs#L78-L87 "seed")), and no client can
write one ([`userland/capsule_vfs/src/server/handlers/path/is_read_only.rs:21`](../../capsule_vfs/src/server/handlers/path/is_read_only.rs#L21 "READ_ONLY_ROOTS")),
so in such an image every run ends with exit code 5
([`errors.rs:10`](../src/errors.rs#L10 "ASSENTE")).

A test image built with `nonos-recon-probe-lab` runs it once at boot
(`src/userspace/capsule_recon_probe/lab.rs`) against port 18082 of the QEMU host with
`--esegui --conferma --json`
([`lab.rs:38-48`](../../../src/userspace/capsule_recon_probe/lab.rs#L38-L48 "LAB_ARGV")), using the
scope, signature and trust root that a development `vfs` seeds from
`userland/capsule_vfs/testassets/recon-lab` ([scope.toml](../../capsule_vfs/testassets/recon-lab/scope.toml)),
a scope of that one host. The `traccia` feature, on in a development image
([Capsule.mk](../Capsule.mk#L44 "CAPSULE_DEV_CARGO_FEATURES")), prints each stage of a run on
stderr ([`main.rs:39`](../src/main.rs#L39 "traccia")).

## Tests

Unit tests in `src/` cover dates, targets, scope parsing, signature checks, the audit chain and
response parsing. `tests/fine_a_fine.rs` runs the binary end to end on loopback with real
`ssh-keygen` signatures and an HTTP listener, and has the Python core read the log it writes
([`fine_a_fine.rs:2-7`](../tests/fine_a_fine.rs#L2-L7 "core")). It needs the `radice-di-prova`
feature ([Cargo.toml](../Cargo.toml#L18 "radice")), which lets the trust root come from
`NONOS_RECON_PROBE_TEST_TRUST_ROOT` and says so on every run
([`firma.rs:33-37`](../src/firma.rs#L33-L37 "NONOS_RECON_PROBE_TEST_TRUST_ROOT")), `ssh-keygen`,
`python3`, and the Python core at `NONOS_RECON_CORE` or `../../core`; without the core the test
fails.
