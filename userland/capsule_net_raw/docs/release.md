# capsule_net_raw: operating rules, release and verification

This page covers the rules the capsule runs by, its release target, evidence
and checklist, what it does not do, and how it is verified.

## Operating rules

- A socket is used, renewed and closed only by the pid that opened it.
- The raw bits are checked with the kernel on every open, send and receive, so
  a revoked bit stops the next request.
- The mark is shown before any socket exists; no mark, no socket.
- Every packet is admitted against the lab before it is framed; the client
  cannot set the Ethernet header.
- A socket whose holder ends, or that is idle for 10 s, is closed.

## Release target

None. `CAPSULE_DEV_ONLY := 1`, and the kernel feature it depends on is refused
in a release or production build. It exists for development images built with
the `lab` profile.

## Release evidence

- `userland/net_raw_proofs` mounts the `clients` of the capsule, `lab`, `neigh`
  and `ring` files and the wire crate, and tests them on the host; it also
  checks each syscall the capsule makes against its manifest. Two fuzz targets,
  `net_raw_wire` and `net_raw_hear`, are under its `fuzz/`.
- `userland/kernel_proofs` (`lab_net`, `lab_cards`) checks that a non-lab
  kernel withholds the raw bits, that only this capsule and `lab.probe`
  manifests and spawns name them, and that only a lab build spawns and pins the
  the driver of lab card.
- The attack capsule (`userland/capsule_attack/src/raw_net`) opens `net.raw`
  without the raw bits and expects `E_PERM` in a lab image, and no `net.raw` in
  any other.
- `userland/capsule_lab_probe` scans the host of the lab through `net.raw` at boot
  of a lab image and reports on the serial line.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` in `Capsule.mk` and the mirror `requested_caps`
      agree (`scripts/check_mirror_caps.py`).
- [ ] `net_raw_proofs` and the `lab_net` and `lab_cards` tests in
      `kernel_proofs` pass.
- [ ] No profile other than `lab` turns on `nonos-lab-raw-net`.
- [ ] A lab boot shows `lab.probe` `done: the lab segment only` line.

## Explicit non-goals today

- No IPv6, and no packet that is not TCP, UDP or non-error ICMP.
- No sending with a source other than the address of the lab card, or to anything
  outside the lab networks.
- No capture filter: a capturing socket gets every frame the card hears.
- No access to the card of the person, and no release build.
- No re-lookup of the driver of the lab card if it restarts after the first open.

## Verification

The cap masks are in `Capsule.mk` and `src/userspace/capsule_net_raw/spawn.rs`;
the wire in `userland/nonos_raw_wire`; admission and rate in
`userland/nonos_raw_packet`. The `MkIpc*` calls (`mk_ipc_recv_from`,
`mk_ipc_reply`, `mk_ipc_call`, `mk_ipc_call_timeout`) and `mk_service_lookup`
are its IPC surface, alongside `mk_args`, `mk_cap_check`, `mk_pid_alive`,
`mk_time_millis`, `mk_debug` and `mk_exit`. Host tests: `cargo test` in
`userland/net_raw_proofs`. See
[the frame path](../../../docs/drivers/ethernet/frame-path.md) and
[the capability bits](../../../docs/kernel/capabilities-what-each-bit.md).
