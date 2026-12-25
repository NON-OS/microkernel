# Attestation proofs verify, and altered ones are refused

`nonos-proof-verify` repeats, off the machine, the decision the gates make at
boot and at spawn: is this kernel, loader or capsule a slot of the policy tree
whose root the gate holds? It checks a v4 trailer the way the gates do
([`check_v4`](../../nonos-proof-verify/src/check.rs#L82 "check_v4")), with the same two crates:
[`nonos-attest-path`](../../nonos-proof-verify/Cargo.toml#L64 "nonos") folds the Merkle path, and
[`nox_verify`](../../nonos-proof-verify/Cargo.toml#L67 "nox_verify") checks the STARK proof of the
same slot. It builds the context itself from the image, so a trailer passes
only for the bytes, capabilities and epoch it was enrolled for
([`context`](../../nonos-proof-verify/src/measure.rs#L58 "context"), [`measure`](../../nonos-proof-verify/src/run/image.rs#L28 "measure")).
`nonos-stark-enroll` re-checks every trailer it writes with this same check
([`check_v4`](../../nonos-stark-enroll/src/stark/check.rs#L24-L25 "check_v4"),
[after proving](../../nonos-stark-enroll/src/stark/prove.rs#L46 "check_v4")), so
enrolling and verifying are one implementation.

## Build

```sh
cd nonos-proof-verify && cargo build --release
# target/release/nonos-proof-verify
```

The same verifier runs in a browser: `nix build .#proof-verify-web`
([`tools/nix/default.nix:121`](../../tools/nix/default.nix#L121 "proof"))
gives the page and the module (`nonos-proof-verify/web`). The module runs the code of the command line over the files the page is handed, and the page
shows its report. Nothing leaves the tab.

## Parts

- [Commands, what a pass and a failure print, exit status](checking-the-claims-attestation-proofs-commands.md)
- [The JSON report, what it does not check, evidence](checking-the-claims-attestation-proofs-report.md)
