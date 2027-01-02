# nonos-proof-verify

The proof verifier anyone can run. It checks those of a kernel, a loader or a
the v4 attestation trailer of capsule against a policy root the way the gates
check it: a strict parse, the Merkle path folded by `nonos-attest-path`, then
the STARK proof of the same slot verified by `nox_verify`. The context comes
from the image itself. `nonos-stark-enroll` re-checks every trailer it writes
with this crate `check_v4`, so enrolling and verifying share one check.

```sh
cargo build --release
target/release/nonos-proof-verify transcript \
  ../nonos-data/trust/policy/zk_capsule_policy_root.bin.transcript \
  ../nonos-data/trust/capsules/*.zk_trailer.bin
```

| Command | Checks |
|---|---|
| `capsule --root R --image ELF --caps HEX TRAILER...` | the check of the spawn gate |
| `kernel --root R --image IMAGE TRAILER...` | the loader check of the kernel; a whole `kernel.bin` off the boot medium, as image or trailer, is cut by its footer |
| `bootloader --root R --image EFI TRAILER...` | the kernel check of its loader (Authenticode) |
| `device [--boot-root R] [--kernel-root R] [--nonce HEX] ENTRY...` | an NZKDPRF1 device STARK proof and any supplied roots or context |
| `transcript FILE [--root R] TRAILER...` | the root rebuilt from its transcript, each trailer in the slot it opens |
| `boot FILE [--image IMAGE] [--root R]` | the NBEX1 file a machine exports of its kernel or loader slot ([nonos-boot-check](../nonos-boot-check/README.md)): its words against its root and measurement, then its trailer as that gate checks it; `--image` measures the `kernel.bin` or loader here, `--root` holds the root to a file |

Options: `--json` (the v1 report; `boot` prints a document of its own), `--allow-dev` (accept path-only
development trailers, never as a release), `--help`, `--version`.

Exit 0 verified, 1 failed, 2 could not check. A run that could not check
something never exits 0. A root other than the release roots committed in
`nonos-data/trust/policy` is reported as `development root, not a release`.

Device reports include the boot, kernel and registry roots, depth, scope,
context and tag. Roots supplied on the command line are 32-byte files.
The nonce is 64 hex digits and must match the encoded context byte for byte.
A successful raw check proves admission under the roots in the entry.
The raw result carries no release verdict because the registry root comes
from the entry.

A `boot` report prints the facts the file carries under `facts stated by the
machine, not proven`; without `--image` the measurement is the one the machine
stated.

The full page, with the codes and the JSON schema, is
[docs/security/checking-the-claims-attestation-proofs.md](../docs/security/checking-the-claims-attestation-proofs.md).

## In a browser

`wasm/` compiles this crate to a WebAssembly module with no imports and no
bindings. It runs the `cli` of the command line over files the page hands it,
so for the same arguments and files it prints the same report and exit code.
`web/` is the page: pick or drop the files, and it shows the verdict, the root,
each trailer, the v1 JSON and the equivalent command, and saves the report
byte for byte as the command line prints it. The module runs in a worker, so
a long STARK check never freezes the tab. Nothing leaves the tab: the page
loads only its own files, with no inline script or style.

```sh
nix build .#proof-verify-web     # the module and the page, ready to serve
# or by hand:
(cd wasm && cargo build --release --target wasm32-unknown-unknown)
node web/smoke.mjs wasm/target/wasm32-unknown-unknown/release/nonos_proof_verify_wasm.wasm \
  target/release/nonos-proof-verify
```

`web/smoke.mjs` drives the module through the loader of the page. It checks
every committed capsule trailer, the fixture cases and flipped trailers,
and compares each report byte for byte with the command line. Supply a
capsule-produced entry as the third argument to check successful device
verification and a context mismatch in both builds.

## Verification

- Tests: `cargo test --release`, against the committed material and real
  fixture enrollments (`tests/fixture/README.md`).
- Run the `device`, `trailer` or `transcript` parser with `cargo fuzz run`
  from `fuzz/`.
- The browser build: `cd wasm && cargo test --release`, then `web/smoke.mjs`.
