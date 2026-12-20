# capsule_recon_probe: authority, placement and tests

This page covers the authority the probe holds, where it runs, and its tests.

## Authority

`CAPSULE_REQUIRED_CAPS := 0x5D`: CoreExec, Network (its sockets, through
`net.sockets`), IPC, Memory and FileSystem (scope, signature, trust root and
audit log, through `vfs`). `CAPSULE_OPTIONAL_CAPS := 0x100`, Debug, asked only
by the lab run of a test image. The kernel copy of the grant is `CAPS` in
`src/userspace/capsule_recon_probe/mod.rs`; the tool registry spawns it with
exactly that, and refuses to run it for a caller that does not itself hold
those bits (`src/userspace/tool_capsules/bound.rs`). It reaches the kernel through the std layer `Mk*` calls; it
starts no process and touches no device. Its traffic goes in the clear: there
is no TLS.

## Where it runs

Feature `nonos-capsule-recon-probe`, service
`service:5210:tool.recon-probe`, reply
`reply:5211:endpoint.tool.recon-probe.reply`. No feature set in the root
`Cargo.toml` turns the feature on; an image has the probe only when its build
names it. A `vfs` built without `seed-recon-lab` seeds no trust root, and no
client can write one, so in such an image every run ends with exit code 5.

A test image built with `nonos-recon-probe-lab` runs it once at boot
(`src/userspace/capsule_recon_probe/lab.rs`) against `http://10.0.2.2:18082/`
with `--esegui --conferma --json`, using the scope, signature and trust root
that a development `vfs` seeds from `userland/capsule_vfs/testassets/recon-lab`
(scope `10.0.2.2/32` only). The `traccia` feature, on in a development image,
prints each stage of a run on stderr.

## Tests

Unit tests in `src/` cover dates, targets, scope parsing, signature checks,
the audit chain and response parsing. `tests/fine_a_fine.rs` runs the binary
end to end on loopback with real `ssh-keygen` signatures and an HTTP listener
on 127.0.0.1, and has the Python core read the log it writes. It needs the
`radice-di-prova` feature (which lets the trust root come from
`NONOS_RECON_PROBE_TEST_TRUST_ROOT` and says so on every run), `ssh-keygen`,
`python3`, and the Python core at `NONOS_RECON_CORE` or `../../core`; without
the core the test fails.
