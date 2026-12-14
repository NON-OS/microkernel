# reserved_dma_proofs

Host proofs for reserved DMA ranges: the memory a device must keep reaching through the IOMMU (firmware buffers named by the device tree) and how the kernel admits, maps and avoids it. The kernel files are mounted side by side so their `super::` paths resolve ([`lib.rs:8`](src/lib.rs#L8 "admit")). It shows admission against reserved memory, held spans and granted IOVAs; IOVA placement that steps over every reserved range; the lookup of the ranges of a device; and the order a claim keeps. No other crate depends on it; the flake runs it as `proofs-reserved_dma_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it holds

| File | Role |
|---|---|
| [`lib.rs`](src/lib.rs#L12 "avoid") | mounts `memory/iommu/reserved`, `hardware/broker/confine` (`avoid`, `held`, `iova_space`), `arch/fdt/find` and the aarch64 lookup |
| [`admit_tests.rs`](src/admit_tests.rs#L10 "rule") | `admit` against the ruling written out over generated ranges on a small page grid |
| [`avoid_tests.rs`](src/avoid_tests.rs#L10 "a_grant_never_meets_a_reserved_range"), [`edge_tests.rs`](src/edge_tests.rs#L9 "the_edges") | placement, and the edges the ruling names |
| [`held_tests.rs`](src/held_tests.rs#L18 "a_range_is_mapped_exactly_while_an_attached_device_names_it") | a domain against a model over generated attach, failed-attach and detach orders |
| [`lookup_tests.rs`](src/lookup_tests.rs#L16 "each_device_gets_what_names_it"), [`order_tests.rs`](src/order_tests.rs#L21 "ranges_go_in_before_the_device_and_come_out_after_it") | lookup from tree entries; claim order read from source |

## What it proves

| Property | Test |
|---|---|
| A new range is admitted only if well formed, inside one reserved-memory region, and clear of every held span and of the others; all or nothing | [`admit_tests.rs:47`](src/admit_tests.rs#L47 "admit_follows_the_ruling"), [`edge_tests.rs:9`](src/edge_tests.rs#L9 "the_edges") |
| A placed IOVA run never meets a reserved span, and exists whenever any clear run does | [`avoid_tests.rs:10`](src/avoid_tests.rs#L10 "a_grant_never_meets_a_reserved_range") |
| Only the top run given back lowers the bump pointer | [`avoid_tests.rs:52`](src/avoid_tests.rs#L52 "only_the_top_run_given_back_lowers_the_pointer") |
| A range is mapped exactly while some attached device names it, once, and unmapped at the detach of the last | [`held_tests.rs:18`](src/held_tests.rs#L18 "a_range_is_mapped_exactly_while_an_attached_device_names_it") |
| A device gets its own ranges and those of its host bridge; a bad entry or too many refuses the lot | [`lookup_tests.rs:16`](src/lookup_tests.rs#L16 "each_device_gets_what_names_it"), [`:35`](src/lookup_tests.rs#L35 "a_bad_entry_or_too_many_refuses_the_lot") |
| Ranges are admitted and mapped before the device leaves the identity domain, taken back if attach fails, and every grant is placed past them | [`order_tests.rs:21`](src/order_tests.rs#L21 "ranges_go_in_before_the_device_and_come_out_after_it"), [`:62`](src/order_tests.rs#L62 "every_grant_is_placed_past_them") |

## Run it

```sh
cargo test --manifest-path userland/reserved_dma_proofs/Cargo.toml
```

Run on 2026-12-14: 9 passed, 0 failed.

## Limits

- The order tests read source text with comments removed; they do not run the claim path.
- Lookup covers PCI segment 0 only ([`lookup_tests.rs:4`](src/lookup_tests.rs#L4 "segment")).
- No IOMMU hardware is exercised; see [aarch64](../../docs/architectures/aarch64.md) for where the SMMU stands.
