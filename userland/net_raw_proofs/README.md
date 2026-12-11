# net_raw_proofs

Host proofs for net.raw ([capsule_net_raw](../capsule_net_raw/README.md)),
the lab card raw frame service, and for lab.probe, its client. The
the files of capsule are mounted by path.

## Tests

```
cargo test --manifest-path userland/net_raw_proofs/Cargo.toml
```

14 tests:

| File | Tests | What it shows |
|---|---|---|
| `src/manifest/checks.rs` | 2 | the calls of each raw capsule, held against its manifest |
| `src/tests/arp.rs` | 1 | ARP heard on the lab segment, and the lab addresses the ARP tests share |
| `src/tests/clients.rs` | 2 | The sockets: held, closed, run out and lapsed |
| `src/tests/frames.rs` | 1 | The frames net.raw puts on the lab card |
| `src/tests/lab.rs` | 1 | The lab, read from its settings and from a spawn arguments |
| `src/tests/neigh.rs` | 1 | The neighbour table |
| `src/tests/probe_tests/answers.rs` | 1 | What lab.probe hears back, read |
| `src/tests/probe_tests/mod.rs` | 1 | lab.probe against net.raw: what it sends is admitted, what it hears read |
| `src/tests/protocol.rs` | 2 | A request on the wire, both ways |
| `src/tests/reply.rs` | 1 | A reply layout |
| `src/tests/ring.rs` | 1 | The capture ring and its readers |

Every `*_proofs` crate with a Cargo.lock runs in the flake checks
(`tools/nix/checks.nix`).
Fuzz targets are in [fuzz/](fuzz/README.md).

## Limits

The lab card is a model on the host: no frame reaches a wire. The manifest
checks read the committed manifest of each raw capsule.
