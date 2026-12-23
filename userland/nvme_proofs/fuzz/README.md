# nvme_proofs fuzz

cargo-fuzz targets for the requests driver.nvme0 takes off its wire, and for what an NVMe
controller answers the driver at bring-up: the Identify
Controller and Identify Namespace pages, the SMART log, and the host memory buffer it asks for,
read by the driver files [nvme_proofs](../README.md) mounts
([`Cargo.toml:17`](Cargo.toml#L17 "identify pages"), [`lib.rs:4`](../src/lib.rs#L4 "admin")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`nvme_wire`](fuzz_targets/nvme_wire.rs#L57 "assert_eq") | Any bytes as a request and as the body of a read or write: the header is taken only with its magic and version, its fields read from their offsets; the body gives exactly what a plain model of the rule gives, at least one sector and at most the most a command moves, ending inside a namespace of any size with nothing wrapped. | nightly ([list](../../../fuzz/targets.json)) |
| [`nvme_identify`](fuzz_targets/nvme_identify.rs#L85 "DATA_BYTES") | Any controller answers: a geometry accepted has a nonzero namespace and size, a 512- or 4096-byte block and a transfer that fits the 32 KiB data buffer; a host memory buffer offered is at most 128 MiB, at least the minimum asked, and cut into pieces one map and one descriptor page hold. | nightly ([list](../../../fuzz/targets.json)) |
| [`nvme_completion`](fuzz_targets/nvme_completion.rs#L95 "another command") | Any completion queue a hostile controller writes, rewritten between reads, and any deadline: the wait ends only on an entry of this pass naming the queue and id of this command, its status deciding, or at the deadline; the head never leaves the queue, and no more than one look follows the deadline. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nvme_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run nvme_wire
cargo +nightly-2026-01-16 fuzz run nvme_identify
cargo +nightly-2026-01-16 fuzz run nvme_completion
```

CI names the target in `fuzz/targets.json` as crate `userland/nvme_proofs` plus each target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from the list. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs it through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run").

## Seeds and corpus

No seed script and no committed corpus. The page parsers have no branches, so the input leads with
the fields the driver decides on, written where the pages hold them: MDTS, the HMB ask, the size,
NLBAF, FLBAS and the LBA formats ([`check.rs:31`](../../capsule_driver_nvme/src/nvm/geometry/check.rs#L31 "check"),
[`plan.rs:27`](../../capsule_driver_nvme/src/admin/hmb/plan.rs#L27 "CEILING_PAGES")). The rest of
the input fills the pages.

## Limits

- Run for 120 s on 2026-12-21, about 9 million inputs, no failure. Two planted faults, MDTS let
  take a transfer past the buffer and the HMB minimum let pass the ceiling, each failed within 150 s.
- `nvme_wire` run for 300 s on 2026-12-23, about 87 million inputs, no failure. With a zero
  sector count let through as a planted fault, it failed within 150 s.
- `nvme_completion` run for 300 s on 2026-12-23, about 4 million inputs, no failure. With the
  command id left out of the match as a planted fault, it failed within seconds.
- The admin and I/O queues and recovery are not fuzzed here, nor completions beyond the wait for
  one command; the proof crate drives them against its fake controller.
