# PQClean vendored snapshot

This directory holds a vendored snapshot of [PQClean](https://github.com/PQClean/PQClean),
the reference C implementations of post-quantum cryptographic primitives.

Upstream commit: `3730b32aa50ba9e712592c1476bdd048f5f6ed7e`. Every file here
other than this one is byte-identical to that commit, and the upstream `test/`
directory (129 files) is left out. The directories compiled below are also
identical to the last upstream commit, `0586a824fc0d49df0b6b6e9179d8d15d06d0974f`;
the 20 upstream CI workflow files under `.github/workflows` are the ones that
differ between the two. Checked file by file against a clone of upstream for
NKA-2026-017.

## Why it is vendored

Upstream PQClean enters read-only archive status in July 2026. The kernel
build cannot depend on a moving target, and we need byte-stable inputs to
the signing pipeline. The snapshot is committed in full so the trust chain
audit can replay any past kernel build without external network access.

## What we actually compile

Only the algorithms used by NONOS:

- `crypto_sign/ml-dsa-65/clean/` -- hybrid manifest + cert signatures
- `crypto_kem/ml-kem-512/clean/`, `crypto_kem/ml-kem-768/clean/` or
  `crypto_kem/ml-kem-1024/clean/`: `build.rs` compiles one of the three per
  kernel build
- `common/fips202.c`, `common/randombytes.c`, `common/aes.c` (as needed)

All other algorithm directories (Falcon, HQC, McEliece, SPHINCS+, ML-DSA-44,
ML-DSA-87) are present on disk but never compiled by `build.rs` (kernel) or
`nonos-sign/build.rs` (host signer). Cargo features in the root
`Cargo.toml` and `nonos-sign/Cargo.toml` gate the per-algorithm build steps.

## Tamper detection

A hash of the committed listing of the vendored tree is pinned: every path under
this directory with its git object id, this file left out, hashed with
`git hash-object`. `nonos-ci/check-pqclean-pin.sh` computes it from `HEAD`
and compares; `nonos-ci/run-static-checks.sh` runs it, and CI runs that
through the `static-tree` flake check (`tools/nix/checks.nix`). It hashes
`HEAD`, so it checks committed state, which is what CI builds. Any committed change
to a file under this directory changes the hash and fails the check. The
`static-tree` check commits a throwaway copy whose `.gitattributes` has its
`[attr]` line commented out (git 2.55 refuses that macro below the top
level), so the script lists `.gitattributes` with the hash of its text with
that one edit undone; any other change to it still moves the hash. It pins
the bytes vendored here, and says nothing of upstream by itself; the upstream
commit above is what ties them to PQClean.

Current pin:

```
PQCLEAN_TREE_SHA=0fd27931b0d2587e95c0715c2d9065a07dcc7304
```

To intentionally update the snapshot:

1. Replace the tree contents.
2. Run `git add third_party/pqclean`.
3. Commit, then run `nonos-ci/check-pqclean-pin.sh`; on drift it prints
   the hash it computed for the committed files.
4. Update `PQCLEAN_TREE_SHA` above and in `nonos-ci/check-pqclean-pin.sh`.
5. Re-run the host-signer test suite (`cd nonos-sign && cargo test
   --release --test artifacts`) and confirm the manifest verifier still
   round-trips every baked capsule under the new C implementation.

## Build flags

Kernel build (`build.rs`):

```
-ffreestanding -fno-builtin -fno-stack-protector -fno-pic -mno-red-zone -mcmodel=kernel
```

Host signer build (`nonos-sign/build.rs`):

Default Rust toolchain `cc` defaults; no kernel-only flags.

## Compliance note

The upstream PQClean SECURITY.md does not make explicit security claims and
recommends an expert review before production use. The NONOS production
posture requires hybrid Ed25519 + ML-DSA-65 so the trust chain never
relies on PQClean alone -- classical signatures act as a defense-in-depth
backstop for any latent issue in the C implementation.
