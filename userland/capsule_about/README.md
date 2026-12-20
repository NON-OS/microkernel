# capsule_about

## Role

`capsule_about` is the "About" window: the machine account of itself. It is a
GUI app on `nonos_app_skeleton`, a 1000 by 680 surface (`WIN_W`/`WIN_H` in
`src/about/ui/metrics.rs`), with seven sections: Overview, Proofs, System,
Trust, Verify, Display and Licenses (`src/about/section.rs`). It reads the records of the kernel and draws conclusions from them; it reaches no transport.
The capsule catalog is
[docs/using/apps.md](../../docs/using/apps.md),
and the system apps page is
[docs/using/apps.md](../../docs/using/apps.md).

```text
nonos_app_skeleton::run  (window, input, frame loop)
    |
    v
About -- MkCapCheck / MkProcStat / MkGetPid      --> Trust, System, Runtime
      -- MkAttestStatus / MkAttestEntries        --> boot verdicts, measured capsules
      -- MkAttestDoc (fresh challenge, on open)   --> TPM attestation document
      -- MkServiceLookup + MkIpcCall (policy, attest) --> Proofs board, route
      -- MkServiceLookup driver.virtio_gpu0        --> Display present path
      -- MkTimeMillis / MkTimeMonotonic            --> clock, uptime
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, failures, surface, wire, state, rules and release](docs/runtime.md)

## Explicit non-goals today

The window settles only the claims it can read directly. It reaches no
transport, runs no network or filesystem access, and the claims it cannot settle
are named on their own card with where each is settled instead
(`src/about/data/proofs/`). It is not a configuration UI and changes nothing.

## Verification

- Build: `make nonos-mk-about`; sign: `make nonos-mk-about-sign`. The kernel
  mirror is `src/userspace/capsule_about`.
- Host proofs: `userland/apps_proofs` (`about_tests`) and
  `userland/attest_doc_proofs`.
- Static gate: `bash nonos-ci/run-static-checks.sh`.
