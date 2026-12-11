# netvsc_proofs

Host proofs for the netvsc driver. The files of the driver are the shipping
source, included by path; only the libc under them is that of the shim, and the
host is a model.

The code under test is [capsule_driver_netvsc](../capsule_driver_netvsc/README.md).

## Tests

```
cargo test --manifest-path userland/netvsc_proofs/Cargo.toml
```

49 tests:

| File | Tests | What it shows |
|---|---|---|
| `src/tests/discover.rs` | 3 | The channel record in the device table: those of Microsoft, on the virtual bus, the network interface, its relid in `irq_source` |
| `src/tests/frames.rs` | 18 | Frames both ways: out through a send buffer section behind an RNDIS header, in from the receive buffer; each receive completed so the host has its ranges back; sections freed by the host completions |
| `src/tests/messages.rs` | 11 | The messages byte by byte against OpenVMM netvsp_protocol and the rndis_filter.c of Linux, and the DISCOVER against the egress rules |
| `src/tests/pass.rs` | 2 | One service pass takes a bounded number of packets, and a channel the host broke is left as a device present that failed, not an absent one |
| `src/tests/start.rs` | 9 | The start in the order of netvsp: INIT, the NDIS configuration from version 2, the NDIS version, the two buffers, then RNDIS; each version fallback, and what the driver learns |
| `src/tests/station.rs` | 6 | The station address: the drawn address first; the host-assigned one when the host refuses it, or when nothing answers it within the bounded wait; never silently, never before the wait |

Every `*_proofs` crate with a Cargo.lock runs in the flake checks
(`tools/nix/checks.nix`).
The libc under the mounted files is [libc_shim/](libc_shim/README.md).

## Limits

The Hyper-V host is a model built from OpenVMM netvsp and Linux netvsc
as their sources lay out the messages; no test runs under Hyper-V.
