# Reproducible builds: compare two builds

How to compare a build against the committed receipt, between two machines, as CI does, and against a published release; part of [Reproducible builds](reproducible-builds.md).

## Compare two builds

### Against the committed receipt

`make build` ends with the build receipt: every artifact by sha256, the toolchain, and every pinned input by hash. The receipt is then held to the one committed for the same profile. When none is committed yet, it says so and compares nothing; otherwise it gives one of three verdicts (`compare`, `tools/nonos-receipt:167-183`):

| verdict | meaning |
|---|---|
| `REPRODUCED` | every artifact is byte for byte the committed one |
| `CHANGED` | artifacts differ, and so does the commit, a pinned input or a toolchain store path; commit the new receipt once the change is meant |
| `NOT REPRODUCED` | the same commit and inputs gave different bytes |

Every other outcome writes the new receipt in place of the committed one in your checkout. A `NOT REPRODUCED` build never replaces the receipt it failed: it is written beside it as `<profile>.rejected.json`, and `make` exits with an error ([`tools/nonos-receipt:213-218`](../../tools/nonos-receipt#L213-L218 "rejected"), [`tools/nonos-receipt:233-234`](../../tools/nonos-receipt#L233-L234 "exit")). The header says `(uncommitted changes)` when the tree is dirty ([`tools/nonos_receipt_kit/show.py:31`](../../tools/nonos_receipt_kit/show.py#L31 "uncommitted changes")); only a receipt written from a clean tree is one to commit.

### Between two machines

Build the same commit on both machines, from a clean checkout, then compare the `artifacts` sections of the two manifests:

```
nix build .#default
nix develop --command jq -S .artifacts result/nonos-build.json > artifacts-this-machine.json
diff artifacts-this-machine.json artifacts-other-machine.json
```

Not tested in this release.

Compare `artifacts`, not the whole file. The `config` section also names each toolchain by its Nix store path, and those paths differ from one host system to another (`toolchain_paths`, [`tools/nix/artifacts.nix:31-39`](../../tools/nix/artifacts.nix#L31-L39 "config")). The kernel embeds the short commit, and Nix gives a tree with uncommitted changes another one, so a dirty checkout does not match a clean one (`rev`, [`tools/nix/image.nix:29-32`](../../tools/nix/image.nix#L29-L32 "rev")).

### What CI compares

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    a[Linux x86_64 build] --> cmp[nonos-verify reproducible]
    b[Linux aarch64 build] --> cmp
    c[macOS build] --> cmp
```

The `ci-reproducible` workflow builds the default package on Linux x86_64, Linux aarch64 and macOS, with no binary cache, so no machine can take the output of another (`matrix`, [`.github/workflows/ci-reproducible.yml:40-44`](../../.github/workflows/ci-reproducible.yml#L40-L44 "matrix")). It hands the three `nonos-build.json` files to `nonos-verify reproducible`, which fails unless every manifest names the same files with the same hashes and the same `config` (`compare`, [`nonos-verify/src/reproducible/manifests.rs:26-51`](../../nonos-verify/src/reproducible/manifests.rs#L26-L51 "compare")). `ci.yml` runs it on every pull request and on pushes to `main` and `develop`, and the nightly and release workflows run it too.

### A published release

A release carries `SHA256SUMS` and `BLAKE3SUMS` over its assets, `nonos-build.json` and the bill of materials (`assets`, `.github/workflows/ci-release-artifacts.yml:60-64`), and a signed build provenance statement for every asset, which `gh attestation verify` checks with no key from NONOS (`uses`, `.github/workflows/release.yml:106-112`):

```
gh attestation verify nonos.cdx.json --repo NON-OS/microkernel
```

Not tested in this release.
