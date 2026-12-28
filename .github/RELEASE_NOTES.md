# NONOS 0.9.4 (pre-release, not yet gated)

0.9.4 is a pre-release. Next to the microkernel and its boxes it adds Tide, a CPU inference
engine, agents that build software against sealed tests, the City, the Memory and the Mesh, the
NOX contracts behind the Agora, and native ports of twenty languages
([changelog](https://github.com/NON-OS/microkernel/blob/main/CHANGELOG-0.9.4.md)). It ships only when every row of
[the release gates](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-gates.md) has passed on one booted image, and today 3 of
323 rows have passed. Read [Known limitations](#known-limitations) before you install it on a
machine you care about.

## Gate status

As [the gates page](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-gates.md) gives it on this tree:

- Passed: 3 rows, S1 (`make dev-image` builds with development keys), S3 (the static checks,
  0 errors) and A1 (the Rust standard library tests on a booted image, 502 of 504, 0 failed).
  The other 320 rows have not passed; each is listed by part, with its status, in
  [`docs/release/0.9.4/`](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4/README.md).
- Last gate run: main 39738e2553 on an x86-64 KVM host, 2026-12-05 10:54-15:21 UTC, 16,023 s,
  `tools/kvm-host/gate.sh`: static, image, city image and city passed; selftest failed
  ([gates](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-gates.md)).
- S2 (`make selftest`) is failing: the Linux lane reached its time bound before the personality
  escape attacks, and the attest lane exited 2 on a fixture fixed in dcba856969, rerun pending.
  BOOT is open: main 12ace95192 booted to a black screen
  ([gates](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-gates.md)).

Unless a line of the deeper pages says otherwise, the runs behind 0.9.4 are development images
under QEMU or KVM, or host tests ([changelog](https://github.com/NON-OS/microkernel/blob/main/CHANGELOG-0.9.4.md)).

## What you download

The release job publishes exactly the files the `release-artifacts` lane uploads
([`release.yml:134`](https://github.com/NON-OS/microkernel/blob/main/.github/workflows/release.yml#L134 "files")), after every lane named in its
`needs` passed ([`release.yml:98`](https://github.com/NON-OS/microkernel/blob/main/.github/workflows/release.yml#L98 "needs")), and marks the release a
pre-release ([`release.yml:137`](https://github.com/NON-OS/microkernel/blob/main/.github/workflows/release.yml#L137 "prerelease")). CI holds no signing
key and signs nothing ([`ci-release-artifacts.yml:5`](https://github.com/NON-OS/microkernel/blob/main/.github/workflows/ci-release-artifacts.yml#L5 "signs")).

| File | What it is |
|---|---|
| `nonos-release-bundle.tar.gz` | `bundle/build/`: the whole output of `nix build .#standard` (kernel ELF, UEFI loader, capsule catalogue, bill of materials, build record); `bundle/nonos-data/trust/`: the public trust roots and the committed enrollment of every capsule ([`release.rs:14`](https://github.com/NON-OS/microkernel/blob/main/nonos-verify/src/release.rs#L14 "BUILT"), [`release.rs:34`](https://github.com/NON-OS/microkernel/blob/main/nonos-verify/src/release.rs#L34 "PROOF_DIRS")) |
| `BUNDLE-SHA256SUMS`, `BUNDLE-BLAKE3SUMS` | sums over each file inside the bundle, by its path under `bundle/` ([`ci-release-artifacts.yml:64`](https://github.com/NON-OS/microkernel/blob/main/.github/workflows/ci-release-artifacts.yml#L64 "BUNDLE-SHA256SUMS")) |
| `provenance.json` | schema `nonos.release.provenance.v2`: commit, ref, run id, source date and every bundle file with its size and digests ([`release.rs:182`](https://github.com/NON-OS/microkernel/blob/main/nonos-verify/src/release.rs#L182 "schema")) |
| `nonos.cdx.json`, `nonos-build.json` | the bill of materials and the build record, copied from the build output ([`ci-release-artifacts.yml:66`](https://github.com/NON-OS/microkernel/blob/main/.github/workflows/ci-release-artifacts.yml#L66 "nonos.cdx.json")) |
| `verifier.wasm` | the STARK verifier the boot gates link, built by `nix build .#verifier-wasm` ([`ci-release-artifacts.yml:51`](https://github.com/NON-OS/microkernel/blob/main/.github/workflows/ci-release-artifacts.yml#L51 "verifier-wasm")) |
| `proof-verify-web.tar.gz` | the page of `nonos-proof-verify` in wasm, built by `nix build .#proof-verify-web`, packed with order and times fixed ([`ci-release-artifacts.yml:55`](https://github.com/NON-OS/microkernel/blob/main/.github/workflows/ci-release-artifacts.yml#L55 "proof-verify-web")) |
| `SHA256SUMS`, `BLAKE3SUMS` | sums over exactly the eight files above ([`ci-release-artifacts.yml:68`](https://github.com/NON-OS/microkernel/blob/main/.github/workflows/ci-release-artifacts.yml#L68 "assets")) |

The workflow builds no bootable image. The sealed image is made apart from it, with keys CI does
not hold ([`release.yml:6`](https://github.com/NON-OS/microkernel/blob/main/.github/workflows/release.yml#L6 "keys")); for 0.9.4 the signed release image
and its recorded run do not exist yet (REL-5, REL-6 open in
[security.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4/security.md)). What the next seal must take in is in
[next-seal.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/next-seal.md).

## Verify it

| File | How to check it |
|---|---|
| the eight assets | `sha256sum -c SHA256SUMS` and `b3sum -c BLAKE3SUMS` |
| `nonos.img`, when a release carries it | the signature of the release key holder over `IMAGE-SHA256SUMS`, then the sums, by the command of [Check the image](https://github.com/NON-OS/microkernel/blob/main/docs/install/get-an-image.md#check-the-image); the image comes from the seal, not this workflow, so neither `SHA256SUMS` nor the attestation covers it |
| every asset | `gh attestation verify <file> --repo NON-OS/microkernel`: the publish job signs build provenance over every file it uploads ([`release.yml:130`](https://github.com/NON-OS/microkernel/blob/main/.github/workflows/release.yml#L130 "subject-path")) |
| the bundle contents | `tar -xzf nonos-release-bundle.tar.gz && (cd bundle && sha256sum -c ../BUNDLE-SHA256SUMS && b3sum -c ../BUNDLE-BLAKE3SUMS)` |
| `bundle/build/`, `nonos.cdx.json`, `nonos-build.json` | at the tag, `nix build .#standard`, then `diff -r result bundle/build`; any difference is a finding |
| `verifier.wasm` | at the tag, `nix build .#verifier-wasm` and compare `verifier.wasm` byte for byte |
| `proof-verify-web.tar.gz` | at the tag, `nix build .#proof-verify-web` and compare its files with the unpacked tarball |
| `provenance.json` | its `artifacts` digests match `BUNDLE-SHA256SUMS`; its `commit` is the commit of the tag |

The `reproducible` lane builds `.#default` with no binary cache on Linux x86_64 and on macOS
on Apple silicon and fails unless both build records name the same bytes
([`ci-reproducible.yml:42`](https://github.com/NON-OS/microkernel/blob/main/.github/workflows/ci-reproducible.yml#L42 "linux-x86_64"),
[`ci-reproducible.yml:83`](https://github.com/NON-OS/microkernel/blob/main/.github/workflows/ci-reproducible.yml#L83 "reproducible")). A second machine
rebuilding the image to the same digest is row SC-4, open: two image builds of cb91f77aab
differ in 136 bytes ([security.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4/security.md)).

## What is new since 0.9.3.5

One line per area; each page gives the code behind every claim and the status of its rows.

| Area | Page |
|---|---|
| Tide: GGUF models on nine kernel classes, waves, drafting, replayable receipts | [tide.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/tide.md) |
| Agents: `forge`, sealed acceptance tests, the flight recorder | [agents.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/agents.md) |
| The City: a desktop folded from the event log, rewind, fork and replay | [the-city.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/the-city.md) |
| Memory and the Mesh: records sealed one key each, pairing over X-Wing | [memory-and-mesh.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/memory-and-mesh.md) |
| NOX and the Agora: thirteen Vyper contracts, reviews, the install gate | [nox-and-the-agora.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/nox-and-the-agora.md) |
| The wallet of the shielded pool, Node.js | [nodes-and-wallets.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/nodes-and-wallets.md) |
| Runtimes and compilers, native ports | [runtimes-and-compilers.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/runtimes-and-compilers.md) |
| Kernel: the capability object core, new system calls and bits, capsule admission | [kernel-and-boot.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/kernel-and-boot.md) |
| Hardware, aarch64 and the Apple M5 drivers | [hardware-and-drivers.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/hardware-and-drivers.md) |
| Linux personality, network and privacy, desktop, developer tools | [the index](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/README.md) |
| Proofs, security, build and release | [formal-and-proofs.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/formal-and-proofs.md), [security-build-release.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/security-build-release.md) |

Capsules are admitted by a v5 path (`NZKPATH2`) folded to the root of the kernel, with no proof
checked per capsule ([`path.rs:17`](https://github.com/NON-OS/microkernel/blob/main/src/security/capsule_attest/path.rs#L17 "NZKPATH2")); the
kernel and the loader keep their STARK proofs ([changelog](https://github.com/NON-OS/microkernel/blob/main/CHANGELOG-0.9.4.md)).

## Known limitations

- 320 of 323 release rows have not passed; S2 fails and BOOT is open (above).
- No Agora contract is deployed on any network, and the Vyper set has not been audited
  ([nox-and-the-agora.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/nox-and-the-agora.md)).
- The City is a development capsule that no release image carries
  ([the-city.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/the-city.md)).
- No run from the MacBook Air M5 itself is filed yet ([m5-runs.md](https://github.com/NON-OS/microkernel/blob/main/docs/apple/m5-runs.md)).
- The kernel and loader gates verify at 80 provable bits, below the 100 set (SC-9), and the
  image is not yet rebuilt to one digest (SC-4)
  ([security-build-release.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4-what-is-new/security-build-release.md)).
- The signed release image, its receipts and its recorded run do not exist yet (REL-5, REL-6;
  [security.md](https://github.com/NON-OS/microkernel/blob/main/docs/release/0.9.4/security.md)).

## Check it yourself

```
grep -n 'Passed today' docs/release/0.9.4-gates.md
cargo run --release --manifest-path nonos-verify/Cargo.toml -- release
```

Every release page, gate page and evidence directory: [docs/release/](https://github.com/NON-OS/microkernel/blob/main/docs/release/README.md).
