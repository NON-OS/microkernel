# Host tools: what the gates run

The host tools that the local gate, the static checks, the flake and the image
build call by themselves, so a contributor meets them in a log before reading
about them; part of [Host tools](host-tools.md).

| Tool | What it does | Who runs it |
|---|---|---|
| `tools/nonos_proofs_affected` | finds every directory named `*_proofs` with a `Cargo.toml`, works out which crates a change reaches by their path dependencies and the files they mount, and builds and tests those ([README](../../tools/nonos_proofs_affected/README.md)) | the `proofs` step of `nonos-ci/local-checks.sh` on each change ([`nonos-ci/local-checks.sh:74-76`](../../nonos-ci/local-checks.sh#L74-L76 "nonos_proofs_affected")), and with `--all` the nightly run of every crate |
| `tools/nonos_capsule_check` | runs `cargo check` for x86_64-nonos-user, side by side, on every capsule a change reaches through its own tree, a path dependency or a file it embeds, with the flags the flake builds it with; a capsule that needs an input only the image build makes, a file it embeds, a variable the build sets or the NONOS std platform layer, is named as unchecked and not counted as passed (`verdict`, [`tools/nonos_capsule_check/check.py:120`](../../tools/nonos_capsule_check/check.py#L120 "verdict")); one stopped only by a build script that wants such a variable for a release build alone, as `nonos_linux_policy` does for `linux` and `linux_box`, is checked again in the debug profile and its line says "checked in the debug profile" (`release_only`, [`tools/nonos_capsule_check/check.py:139`](../../tools/nonos_capsule_check/check.py#L139 "release_only")) | the `capsules build for their target` step of `nonos-ci/local-checks.sh` on each change ([`nonos-ci/local-checks.sh:158`](../../nonos-ci/local-checks.sh#L158 "nonos_capsule_check")), and with `--all` every capsule of the catalogue |
| `tools/nonos_tcb` | measures ring 0 per module and per shipped profile ([README](../../tools/nonos_tcb/README.md)) | `local-checks.sh`, which prints the ring 0 source a change adds or removes ([`nonos-ci/local-checks.sh:193`](../../nonos-ci/local-checks.sh#L193 "delta")), and the static checks, which run its tests ([`nonos-ci/run-static-checks.sh:5436`](../../nonos-ci/run-static-checks.sh#L5436 "nonos_tcb")) |
| `tools/nonos_egress_audit` | holds every place the image can reach off the machine to the list in [Privacy](../security/privacy.md): a capsule that gains Network, or an address or host in the source of a networked capsule, fails until the list names it ([`tools/nonos_egress_audit/__init__.py`](../../tools/nonos_egress_audit/__init__.py)) | the static checks ([`nonos-ci/run-static-checks.sh:6279-6280`](../../nonos-ci/run-static-checks.sh#L6279-L6280 "nonos_egress_audit")) |
| `tools/zk_root_cache` | proves the capsule STARK policy root once per set of inputs and verifies a cached root before it is used, since proving the whole set takes more than an hour ([`tools/zk_root_cache/__main__.py`](../../tools/zk_root_cache/__main__.py)) | the build, which calls it before enrollment ([`mk/20-build.mk:938`](../../mk/20-build.mk#L938 "zk_root_cache")), and the static checks, which run its tests ([`nonos-ci/run-static-checks.sh:5423`](../../nonos-ci/run-static-checks.sh#L5423 "zk_root_cache")) |
| `tools/nonos-kernel-link` | records the final link of the kernel once and replays it, so a change to a capsule relinks the kernel in seconds without a new compile | the image build of the flake ([`tools/nix/image.nix:192`](../../tools/nix/image.nix#L192 "nonos-kernel-link")) |
| `tools/nonos_sbom` | finishes the bill of materials at build time with what the pins alone cannot say, such as licences ([`tools/nix/sbom.nix:7`](../../tools/nix/sbom.nix#L7 "nonos_sbom")); [SBOM](sbom.md) describes the file | the flake, which builds it and runs its tests ([`tools/nix/checks.nix:399`](../../tools/nix/checks.nix#L399 "nonos_sbom")) |
| `tools/nonos-image-twice` and `tools/nonos_image_twice` | build a development image twice from one checkout, with every derivation of it this machine built made again by Nix between the two seals (`again`, [`tools/nonos-image-twice:158`](../../tools/nonos-image-twice#L158 "again")), and say whether the two are the same bytes, naming each output, file or region that differs | `make twice`, and the flake, which runs its tests ([`tools/nix/checks.nix:392`](../../tools/nix/checks.nix#L392 "nonos_image_twice")) |

Each row was read from the tool and the line that calls it on 2026-12-20. None
was run for this page.

## See also

- [Host tools](host-tools.md)
- [Runtime suites and build steps](host-tools-suites.md)
- [CI](ci.md)
- [Reproducible builds](reproducible-builds.md)
