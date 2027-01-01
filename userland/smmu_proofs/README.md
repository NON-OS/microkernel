# smmu_proofs

Host tests for the aarch64 SMMUv3 driver, its files mounted by `#[path]`
from `src/arch/aarch64/iommu/smmu/`. The encodings, in `encode/`:

- `idr.rs`: which units the driver programs. The SMMUv3 of QEMU decodes, and each
  missing feature (stage 1, AArch64 tables, a two-level stream table,
  little-endian walks, coherency, the 4 KiB granule) is refused by name.
- `queue.rs`: PROD and CONS with their wrap bit, swept over every position of
  small queues: empty, full, advancing, and whether the unit has consumed up
  to a given command.
- `cmd.rs`, `ste.rs`, `cd.rs`, `pte.rs`: the command, stream table entry,
  context descriptor and stage 1 page table encodings, field by field
  against the layouts of the architecture, including that a write-only grant
  maps read-write and that an address past 39 bits is refused.

The rest of the driver, from bring-up to the end of a domain, runs behind the
`IommuDomain` of the kernel over `src/bench.rs`, a model of the unit: it takes
commands while the driver waits, keeps translations in a TLB until told to
drop them, and can stop answering. `src/driver_tests.rs` and
`src/domain_end_tests.rs` hold what a device reaches after each step, and the
frames left out after one that failed. `wait.rs` alone is replaced.

Run with `RUST_TEST_THREADS=1 cargo test --release --config
profile.release.overflow-checks=true` from this directory. `nix flake check`
runs the same as `proofs-smmu_proofs`, with clippy.
