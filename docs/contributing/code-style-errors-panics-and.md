# Code style: Errors, panics and admissions

Part of [Code style](code-style.md).

## Errors, panics and admissions

Shipping code does not panic. The same scan fails on every pattern in
`CODE_PATTERNS`: `.unwrap(`, `.expect(`, `panic!`, `todo!(`, `unimplemented!(`,
`unreachable!(` and `#[allow(dead_code)]`
([`nonos-verify/src/hygiene/patterns.rs:18-26`](../../nonos-verify/src/hygiene/patterns.rs#L18-L26 "CODE_PATTERNS")). Shipping means the trees in
`root_dirs`, the kernel, `userland` and four boot and attestation crates, less
what `skip` leaves out: build output, [proof
crates](../overview/glossary-peer-list.md#proof-crate), tests, vendored and
upstream sources, and `build.rs` files
([`nonos-verify/src/hygiene/roots.rs:5-31`](../../nonos-verify/src/hygiene/roots.rs#L5-L31 "root_dirs")). Return an error the caller can act
on, and when bring-up cannot go on, say on the console why. The scan failed on
6 October 2026; [Tests and
proofs](tests-and-proofs-state-of-the.md#state-of-the-checks-on-6-october-2026) says where.

Three gates hold sites against a
[baseline](../overview/glossary-amnesic-boot.md#baseline) that may only shrink:

- Lint switches: `MARK` finds every `#[allow(` and `#![allow(` in `src` and
  `userland`, and each one must be listed in `scripts/baselines/allows.txt`
  ([`scripts/check_allows.py:38-41`](../../scripts/check_allows.py#L38-L41 "userland")).
- Admissions: `MARK` finds words such as stub, unsupported and not implemented
  in shipping Rust, and each site must be listed in
  `scripts/baselines/stubs.txt` ([`scripts/check_stubs.py:30-32`](../../scripts/check_stubs.py#L30-L32 "BASELINE")). The gate
  matches words, not intent: a refusal that names the chip it will not drive
  passes, and one that says "not implemented" is listed.
- Unreachable exports: `unreachable` finds every kernel `pub fn` that no other
  file mentions outside an import, and each one must be listed in
  `scripts/baselines/unreachable.txt` (`scripts/check_unreachable.py:26-35`).
  Its docstring gives the reason: a mechanism with no caller can be reviewed,
  merged and shipped without one line of it running.

Every proof crate must pass `cargo clippy` with `-D warnings` over all its
targets, except the crates named in `lintLib` and `lintNone`, two lists that
only shrink and that a new crate never joins ([`tools/nix/checks.nix:85-103`](../../tools/nix/checks.nix#L85-L103 "lintNone")).
Three proof crates failed that on 6 October 2026; [Tests and
proofs](tests-and-proofs-state-of-the.md#state-of-the-checks-on-6-october-2026) names them.

## Architecture boundaries

Shared kernel code reaches the CPU through the `ArchOps` trait and the `Arch`
alias, not through `crate::arch::x86_64` paths ([`src/arch/abi.rs:36-55`](../../src/arch/abi.rs#L36-L55 "ArchOps")). Two
counts are meant only to shrink:

- `cfg(target_arch` sites outside `src/arch`, counted into `cfg_count` against
  217 in `nonos-ci/baselines/cfg-target-arch-count.txt`
  ([`nonos-ci/run-static-checks.sh:60-61`](../../nonos-ci/run-static-checks.sh#L60-L61 "cfg_count")).
- `crate::arch::x86_64::` paths outside `src/arch`, counted into
  `arch_leak_count` against 91 in `nonos-ci/baselines/arch-x86_64-uses.txt`
  ([`nonos-ci/run-static-checks.sh:73-78`](../../nonos-ci/run-static-checks.sh#L73-L78 "arch_leak_count")).

The same `grep` the script runs counts 217 and 91 on 2026-12-20, each at its
baseline, so one more site fails `static-tree`. Do not add to either.

[Architectures](../architectures/README.md) describes the boundary.
