# nonos-verify

The verification engine the CI workflows call. Each check is a subcommand
in typed Rust; a workflow only runs `nonos-verify <subcommand>`, so a check
behaves the same in CI and on a developer machine. Given a file in place of
a subcommand, it checks a receipt or proof bundle against the receipt chain
of [`abi/receipt_chain.md`](../abi/receipt_chain.md), with the same no_std
code NONOS runs.

## Subcommands

| Subcommand | What it checks | Code |
|---|---|---|
| `build` | the compile profile, section sizes and a symbol scan of the binary | [`src/build.rs`](src/build.rs) |
| `evidence` | the benchmark and evidence tools and the production bootloader gate | [`src/evidence.rs`](src/evidence.rs) |
| `hygiene` | no panic path, stub or open marker in production code, held to `hygiene-baseline.txt` | [`src/hygiene/`](src/hygiene/) |
| `trust-chain` | every capsule decoded and verified against the baked anchor, through `nonos-sign` | [`src/trust_chain.rs`](src/trust_chain.rs) |
| `adversarial` | valid artifacts tampered, and the verifier made to refuse each | [`src/adversarial.rs`](src/adversarial.rs) |
| `runtime` | a bounded QEMU boot and the serial markers it must print | [`src/runtime.rs`](src/runtime.rs) |
| `reproducible` | two builds from a clean worktree hash the same | [`src/reproducible/`](src/reproducible/) |
| `release` | the release bundle: manifest, checksums, provenance | [`src/release.rs`](src/release.rs) |
| `supply-chain` | advisories, licence policy, submodule pins, SBOM | [`src/supply_chain.rs`](src/supply_chain.rs) |
| `attest` | every module report fused into one attestation | [`src/attest.rs`](src/attest.rs) |

The dispatch is in [`nonos-verify/src/main.rs:8`](src/main.rs#L8 "build"); a path
that names a file goes to the receipt check
([`nonos-verify/src/main.rs:17`](src/main.rs#L17 "receipt")).

## Exit codes and reports

Each subcommand writes its report under `ci-reports/`, or the folder
`NONOS_VERIFY_REPORTS` names ([`nonos-verify/src/main.rs:32`](src/main.rs#L32 "NONOS_VERIFY_REPORTS")).
It exits 0 when the check passes, 1 when it fails
([`nonos-verify/src/main.rs:78`](src/main.rs#L78 "Fail")), 2 for an unknown subcommand
and 3 on an I/O error ([`nonos-verify/src/main.rs:82`](src/main.rs#L82 "exit(3)")).

## Limits

- `runtime` boots under QEMU only; it is no run on real hardware.
- CI holds no key: `release` checks a bundle and signs nothing.

## Check it yourself

```
cargo test --manifest-path nonos-verify/Cargo.toml
cargo run --manifest-path nonos-verify/Cargo.toml -- --help
```
