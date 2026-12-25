# Supply chain

Every byte in a NØNOS image traces to a source and a hash, and anyone can
rebuild the image to the same digest. Rows SC-1 to SC-6 in
[the release rows](../release/0.9.4/security.md).

## Dependencies

- Every Rust, C and Python dependency is pinned by hash and vendored; the
  image builds offline from the tree and the Nix store
  ([tools/nix](../../tools/nix)).
- cargo-audit and cargo-deny run on every change; an advisory or a banned
  licence fails the build.
- No binary enters the tree without a recorded source, version and hash;
  firmware blobs list their upstream and licence.
- The list of every input a build reads is generated and checked
  (`python3 tools/nix/inputs.py --check`).

## Reproducibility

The release image is rebuilt from the tagged source on a second machine,
and the two digests must match before the release signer signs it. A
mismatch blocks the release until the difference is found.

## Bill of materials and licences

Each release ships an SBOM listing every component with its version, hash
and licence. Third-party licences are collected into the image and the
source release, and the source obligations of the AGPL are met by the source
release that accompanies each image.
