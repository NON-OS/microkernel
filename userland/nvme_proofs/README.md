# nvme_proofs

Host-runnable proofs for the NVMe driver untrusted-input parsers and for
its initialisation and completion waits against a hostile controller. The
real driver source is included through `#[path]` and run on the host.

## Parts

- [Block I/O bounds, the parsers, doorbells and the waits](docs/parsers.md)
- [Namespace geometry, hostile controllers, bring-up, sector mapping and what stays unproven](docs/hardware.md)

## Run

```sh
cd userland/nvme_proofs
cargo test --release
cargo kani                # all-input totality and bounds (requires Kani)
```

See [drivers](../../docs/drivers/README.md) and
[proofs](../../docs/overview/proving-the-kernel.md).
