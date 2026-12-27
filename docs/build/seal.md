# The seal

See what turns the unsigned artifacts of the build into a bootable image, what it signs and writes, and how to get an image you can boot without the release keys.

## What the seal is

The [seal](../overview/glossary-rollback-index.md#seal) is the one step between the reproducible build and a bootable image. It adds what only the keys can add, and it compiles nothing itself: every artifact it seals comes from a `nix build` of the tree, and the build never holds a key (`seal`, [`Makefile:11-14`](../../Makefile#L11-L14 "seal")).

```
make seal
make seal PROFILE=hardened SEAL_ARGS=--release
nix run .#seal -- --profile hardened --release
```

Not tested in this release.

`make seal` runs `nix run .#seal`, which runs `tools/nonos-seal` with the flake tools on `PATH` (`seal`, [`Makefile:11-14`](../../Makefile#L11-L14 "seal")). Run any other way, it stops and says to run it as `nix run .#seal` from the checkout (`preflight`, [`tools/nonos_seal/preflight.py:40-42`](../../tools/nonos_seal/preflight.py#L40-L42 "preflight")).

| option | effect |
|---|---|
| `--profile P` | seals profile `P` instead of the one `nonos.toml` names |
| `--release` | a release: refuses a dirty tree and a development loader, and, for a profile whose [loader policy](../overview/glossary-linux-personality.md#loader-policy) is `production`, a missing [Secure Boot](../overview/glossary-rollback-index.md#secure-boot) db key |
| `--out DIR` | where the sealed image goes, `target/release` by default |
| `--mirror URL` | the NONOS model repository the model catalogue names |
| `--toolchain NAME=TREE[,PART...]` | packs `TREE` as the toolchain `NAME` into the `NONOS-TOOLS` region of the stick; repeatable, none by default |

The options are defined in `main` ([`tools/nonos_seal/__main__.py:30-37`](../../tools/nonos_seal/__main__.py#L30-L37 "main")), and `--toolchain` in `option` ([`tools/nonos_seal/toolchains.py:35-39`](../../tools/nonos_seal/toolchains.py#L35-L39 "option")).

## Who runs it

The maintainers run the release seal on their own machine, where the release keys are. The kernel private signing keys are not committed; the seal copies only their public halves into the tree for the loader to compile in (`kernelKeys`, [`tools/nix/image.nix:296-303`](../../tools/nix/image.nix#L296-L303 "kernelKeys")). The `release` bundle CI publishes is unsigned, and the workflow that builds it holds no key (`release`, `.github/workflows/ci-release-artifacts.yml:3-5`); the `release` workflow then signs build provenance over the release assets (`attest-build-provenance`, `.github/workflows/release.yml:110-113`). CI jobs in production trust mode read an Ed25519 seed from the `SIGNING_KEY_BASE64` repository secret, and the enroll key from `ENROLL_KEY_BASE64`, and stop without them; the `production-build` lane of `ci` checks that refusal and, without both secrets, builds as a development build with keys made for the run (`SIGNING_KEY_BASE64`, [`nonos-ci/setup-signing-key.sh:8-10`](../../nonos-ci/setup-signing-key.sh#L8-L10 "SIGNING_KEY_BASE64")). What that secret holds is a repository setting, not visible in the tree.

With `--release`, the seal refuses a tree that differs from the commit outside `nonos-data/trust/`, `nonos-data/market/` and `nonos-data/models/`, where it writes its own output (`preflight`, [`tools/nonos_seal/__main__.py:63-67`](../../tools/nonos_seal/__main__.py#L63-L67 "work")), and refuses any profile with the development loader (`release`, [`tools/nonos_seal/preflight.py:40-41`](../../tools/nonos_seal/preflight.py#L40-L41 "preflight")).

## The six phases

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    inputs --> capsules
    capsules --> kernel
    kernel --> bootloader
    bootloader --> image
    image --> verify
```

The seal runs six phases in the order the trust chain needs them (`say`, [`tools/nonos_seal/__main__.py:63-95`](../../tools/nonos_seal/__main__.py#L63-L95 "say")):

1. inputs: the market index and the model catalogue, which the market capsule and the model fetcher embed, signed with the market operator key (`INDEX`, [`tools/nonos_seal/market.py:33-47`](../../tools/nonos_seal/market.py#L33-L47 "INDEX")). Without that key the seal stops here for every image except one with the development loader, because the image would ship an empty Marketplace and no Qwen tier to fetch (`required`, [`tools/nonos_seal/market.py:33-43`](../../tools/nonos_seal/market.py#L33-L43 "INDEX"), [`tools/nonos_seal/__main__.py:89-91`](../../tools/nonos_seal/__main__.py#L89-L91 "required")).
2. capsules: each [capsule](../overview/glossary-boot-root-record.md#capsule) [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate) and signed [manifest](../overview/glossary-linux-personality.md#manifest), then one STARK [enrollment](../overview/glossary-dma-pool.md#enrollment) of the whole set under the [policy root](../overview/glossary-peer-list.md#policy-root). When git shows no capsule source changed since the commit the set was enrolled at, the seal checks the enrollment already in the tree against what was built and keeps it (`current_capsules`, [`tools/nonos_seal/enrolled.py:51-72`](../../tools/nonos_seal/enrolled.py#L51-L72 "current_capsules")). With `--release` it first lists every capsule and sealed Linux program the committed trust set no longer proves: built bytes that do not measure to the payload the committed manifest binds, capabilities that differ, or a manifest that is missing or no longer verifies. It stops with the whole list unless `NONOS_SEAL_RESIGN` names that exact list by the digest the message gives (`release`, [`tools/nonos_seal/enrolled.py:76-77`](../../tools/nonos_seal/enrolled.py#L76-L77 "release"); `refuse_unacknowledged`, [`tools/nonos_seal/stale.py:101`](../../tools/nonos_seal/stale.py#L101 "refuse_unacknowledged")). `python3 -m tools.nonos_seal.stale` prints the same list and writes nothing.
3. kernel: the kernel, built by the flake against that [trust set](../overview/glossary-stark-proof.md#trust-set), enrolled under its own root.
4. bootloader: the loader, built against the kernel root and public keys, enrolled under its own root.
5. image: the kernel signed with its [trailer](../overview/glossary-amnesic-boot.md#trailer) embedded, the boot records, Secure Boot signing of the loader when the db key is present, then the ESP, the package store, the USB image and the ISO. Without the device policy key there is no `kernel.approval`, and the [TPM](../overview/glossary-stark-proof.md#tpm) keeps the [device secret](../overview/glossary-claim-epoch.md#device-secret) sealed (`records`, [`tools/nonos_seal/chain.py:77-94`](../../tools/nonos_seal/chain.py#L77-L94 "records")).
6. verify: every check the boot will make, run against what was written, then a fresh build of the tree compared with what was sealed.

## Toolchains

Each `--toolchain` tree is packed into a bundle before the first phase, held to the budget the packer keeps for its name, and the records of the bundles are compared, byte for byte, with the records file the kernel bakes ([`tools/nonos_seal/toolchains.py:29`](../../tools/nonos_seal/toolchains.py#L29 "RECORDS"), [`tools/nonos_seal/toolchains.py:69-94`](../../tools/nonos_seal/toolchains.py#L69-L94 "pack")). A difference stops the seal before anything is built, and the seal never writes that file: the message names the command that does. In phase 5 the packer lays the region past the ESP and the store, before the model tier, and adds its GPT entry ([`tools/nonos_toolchain/src/stick.rs:43`](../../tools/nonos_toolchain/src/stick.rs#L43 "stick")). With no `--toolchain` the image has no region, and a records file that names bundles stops the seal. The layout is [ADR 0024](../../adr/0024-toolchains-in-a-verified-region-region.md).

Each phase writes only public files into `nonos-data/` and stages them with `git add` through `stage`, which first refuses to run if git would track a private key (`stage`, [`tools/nonos_seal/keys.py:119-121`](../../tools/nonos_seal/keys.py#L119-L121 "stage")). The next phase then asks the flake to build its artifact from the tree as it now stands.

## Parts

- [What it signs, what it writes, and the checks at the end](seal-output.md)

## Without the release keys

Without them you cannot make a release image, but two ways give an image you can boot.

The supported way is a development image:

```
make dev-image
make dev-boot
make dev-image PROFILE=standard
make dev-boot PROFILE=standard
```

Not tested in this release.

`make dev-image` copies the source of the checkout into `target/dev/tree`, leaving out key directories, `target/` and `result` (`KEEP_OUT`, `tools/nonos-dev-image:43-45`). It makes that copy its own git repository, makes the CI throwaway keys there and a throwaway market operator key, and seals the development twin of the profile with them (`keys`, `tools/nonos-dev-image:117-143`). The release keys beside a real checkout are never read. The image lands in `target/dev/tree/target/release/<profile>-dev/nonos.img`, and `make dev-boot` boots it (`DEV_ATTR`, [`mk/top/dev.mk:24-25`](../../mk/top/dev.mk#L24-L25 "DEV_ATTR")).

The other way is the older make build in `mk/`, which signs with local development keys it generates when none are there; [make-targets.md](make-targets.md) lists its targets. Neither image is a release, and the seal refuses a development twin for one.

The CI boot smoke test runs the release seal of the full qemu profile with scratch keys that exist only on the runner and requires it to refuse media without `floor.approval` ([`.github/workflows/ci-boot-smoke.yml:94-131`](../../.github/workflows/ci-boot-smoke.yml#L94-L131 "The release seal refuses")), then seals the development twin of the profile with `tools/nonos-dev-image` and boots that ([`.github/workflows/ci-boot-smoke.yml:136-160`](../../.github/workflows/ci-boot-smoke.yml#L136-L160 "Seal the development twin")). The scratch keys of the release seal leave the market operator key the one in the tree (`NONOS_SCRATCH_OPERATOR=0`, [`.github/workflows/ci-boot-smoke.yml:105-114`](../../.github/workflows/ci-boot-smoke.yml#L105-L114 "NONOS_SCRATCH_OPERATOR")). A seal with no operator seed signs nothing and keeps the index and model catalogue the operator signed, when both still verify under that key ([`tools/nonos_seal/market.py:41-48`](../../tools/nonos_seal/market.py#L41-L48 "kept")); only when they do not does it refuse an image for use ([`tools/nonos_seal/market.py:58-60`](../../tools/nonos_seal/market.py#L58-L60 "required")). The tree records no run of this workflow. On GitHub, the last run that passed was on 30 November 2026, at ecf7b41895; of the latest 100 runs to finish before 23:00 UTC on 2026-12-20, 74 were cancelled and 26 failed. `make dev-image` makes a throwaway operator key instead, so it signs a fresh index (`seed`, `tools/nonos-dev-image:127-138`).

## See also

- [Profiles](profiles.md)
- [Reproducible builds](reproducible-builds.md)
- [Host tools](host-tools.md)
- [Device secrets and keys](../security/device-secrets-and-keys.md)
- [Signing and publisher keys](../userland/signing-and-publisher-keys.md)
- [Boot chain and signatures](../security/boot-chain-and-signatures.md)
