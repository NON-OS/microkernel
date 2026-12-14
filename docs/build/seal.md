# The seal

See what turns the unsigned artifacts of the build into a bootable image, what it signs and writes, and how to get an image you can boot without the release keys.

## What the seal is

The [seal](../overview/glossary-rollback-index.md#seal) is the one step between the reproducible build and a bootable image. It adds what only the keys can add, and it compiles nothing itself: every artifact it seals comes from a `nix build` of the tree, and the build never holds a key (`seal`, `Makefile:11-14`).

```
make seal
make seal PROFILE=hardened SEAL_ARGS=--release
nix run .#seal -- --profile hardened --release
```

Not tested in this release.

`make seal` runs `nix run .#seal`, which runs `tools/nonos-seal` with the flake tools on `PATH` (`seal`, [`tools/nix/apps.nix:41`](../../tools/nix/apps.nix#L41 "seal")). Run any other way, it stops and says to run it as `nix run .#seal` from the checkout (`preflight`, [`tools/nonos_seal/preflight.py:40-42`](../../tools/nonos_seal/preflight.py#L40-L42 "preflight")).

| option | effect |
|---|---|
| `--profile P` | seals profile `P` instead of the one `nonos.toml` names |
| `--release` | a release: refuses a dirty tree and a development loader, and, for a profile whose [loader policy](../overview/glossary-linux-personality.md#loader-policy) is `production`, a missing [Secure Boot](../overview/glossary-rollback-index.md#secure-boot) db key |
| `--out DIR` | where the sealed image goes, `target/release` by default |
| `--mirror URL` | the NONOS model repository the model catalogue names |

The options are defined in `main` ([`tools/nonos_seal/__main__.py:30-37`](../../tools/nonos_seal/__main__.py#L30-L37 "main")).

## Who runs it

The maintainers run the release seal on their own machine, where the release keys are. The kernel private signing keys are not committed; the seal copies only their public halves into the tree for the loader to compile in (`kernelKeys`, [`tools/nix/image.nix:252-259`](../../tools/nix/image.nix#L252-L259 "kernelKeys")). The `release` bundle CI publishes is unsigned, and the workflow that builds it holds no key (`release`, `.github/workflows/ci-release-artifacts.yml:3-5`); the `release` workflow then signs build provenance over the release assets (`attest-build-provenance`, `.github/workflows/release.yml:110-113`). CI jobs in production trust mode read an Ed25519 seed from the `SIGNING_KEY_BASE64` repository secret and stop without it (`SIGNING_KEY_BASE64`, [`nonos-ci/setup-signing-key.sh:8-10`](../../nonos-ci/setup-signing-key.sh#L8-L10 "SIGNING_KEY_BASE64")). What that secret holds is a repository setting, not visible in the tree.

With `--release`, the seal refuses a tree that differs from the commit outside `nonos-data/trust/`, `nonos-data/market/` and `nonos-data/models/`, where it writes its own output (`preflight`, [`tools/nonos_seal/__main__.py:45-49`](../../tools/nonos_seal/__main__.py#L45-L49 "work")), and refuses any profile with the development loader (`release`, [`tools/nonos_seal/preflight.py:40-41`](../../tools/nonos_seal/preflight.py#L40-L41 "preflight")).

## The six phases

```mermaid
flowchart LR
    inputs --> capsules
    capsules --> kernel
    kernel --> bootloader
    bootloader --> image
    image --> verify
```

The seal runs six phases in the order the trust chain needs them (`say`, [`tools/nonos_seal/__main__.py:63-95`](../../tools/nonos_seal/__main__.py#L63-L95 "say")):

1. inputs: the market index and the model catalogue, which the market capsule and the model fetcher embed, signed with the market operator key (`INDEX`, [`tools/nonos_seal/market.py:33-47`](../../tools/nonos_seal/market.py#L33-L47 "INDEX")). Without that key the seal stops here for every image except one with the development loader, because the image would ship an empty Marketplace and no Qwen tier to fetch (`required`, [`tools/nonos_seal/market.py:33-43`](../../tools/nonos_seal/market.py#L33-L43 "INDEX"), [`tools/nonos_seal/__main__.py:64-66`](../../tools/nonos_seal/__main__.py#L64-L66 "required")).
2. capsules: each [capsule](../overview/glossary-boot-root-record.md#capsule) [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate) and signed [manifest](../overview/glossary-linux-personality.md#manifest), then one STARK [enrollment](../overview/glossary-dma-pool.md#enrollment) of the whole set under the [policy root](../overview/glossary-peer-list.md#policy-root). When git shows no capsule source changed since the commit the set was enrolled at, the seal checks the enrollment already in the tree against what was built and keeps it (`current_capsules`, [`tools/nonos_seal/enrolled.py:51-72`](../../tools/nonos_seal/enrolled.py#L51-L72 "current_capsules")).
3. kernel: the kernel, built by the flake against that [trust set](../overview/glossary-stark-proof.md#trust-set), enrolled under its own root.
4. bootloader: the loader, built against the kernel root and public keys, enrolled under its own root.
5. image: the kernel signed with its [trailer](../overview/glossary-amnesic-boot.md#trailer) embedded, the boot records, Secure Boot signing of the loader when the db key is present, then the ESP, the package store, the USB image and the ISO. Without the device policy key there is no `kernel.approval`, and the [TPM](../overview/glossary-stark-proof.md#tpm) keeps the [device secret](../overview/glossary-claim-epoch.md#device-secret) sealed (`records`, [`tools/nonos_seal/chain.py:77-94`](../../tools/nonos_seal/chain.py#L77-L94 "records")).
6. verify: every check the boot will make, run against what was written, then a fresh build of the tree compared with what was sealed.

Each phase writes only public files into `nonos-data/` and stages them with `git add` through `stage`, which first refuses to run if git would track a private key (`stage`, [`tools/nonos_seal/keys.py:87-89`](../../tools/nonos_seal/keys.py#L87-L89 "stage")). The next phase then asks the flake to build its artifact from the tree as it now stands.

## What it signs

The build receipt lists what a seal signs (`signs`, `tools/nonos-receipt:156-161`):

| what | signed with |
|---|---|
| every capsule certificate and manifest | Ed25519 and ML-DSA-65, with the [publisher](../overview/glossary-peer-list.md#publisher) keys |
| the kernel, at the [rollback index](../overview/glossary-rollback-index.md#rollback-index) | Ed25519 and ML-DSA-65 |
| `boot_root.approval` and `kernel.approval` | the device policy key |
| `BOOTX64.EFI` | the Secure Boot db key, when the seal has one |

On top of the signatures, the capsules, the kernel and the loader each carry a STARK membership trailer. A [development image](../overview/glossary-claim-epoch.md#development-image) carries only the Merkle path in each trailer, with no [STARK proof](../overview/glossary-stark-proof.md#stark-proof), which only its own gates accept (`path_only`, [`tools/nonos_seal/__main__.py:56-63`](../../tools/nonos_seal/__main__.py#L56-L63 "path_only")). [Boot chain and signatures](../security/boot-chain-and-signatures.md) and [STARK attestation](../security/stark-attestation.md) describe how the boot checks them.

## What it writes

Everything goes to `target/release/<name>/`, where the name is that of the profile, with `-dev` or `-live` when they apply (`out`, [`tools/nonos_seal/__main__.py:37-44`](../../tools/nonos_seal/__main__.py#L37-L44 "args")):

| output | what it is |
|---|---|
| `esp/` | the ESP the image boots from |
| `nonos.img` | the USB image |
| `nonos.iso` | a UEFI ISO of the same ESP |
| `build-receipt.json` | the roots, the loader, the kernel and the media by hash (`build_receipt`, [`tools/nonos_seal/__main__.py:105-107`](../../tools/nonos_seal/__main__.py#L105-L107 "build_receipt")) |
| `nonos-release.json` | the configuration, the build manifest and every sealed file by sha256 (`record`, [`tools/nonos_seal/verify.py:99-111`](../../tools/nonos_seal/verify.py#L99-L111 "record")) |
| `IMAGE-SHA256SUMS`, `IMAGE-BLAKE3SUMS` | the SHA-256 and BLAKE3 of `nonos.img` and `nonos.iso`, one line per file by its name, which `sha256sum -c` and `b3sum -c` check; the release notes tell users to run both (`write`, [`tools/nonos_seal/sums.py:38-55`](../../tools/nonos_seal/sums.py#L38-L55 "write")) |
| `logs/` | one log per command the seal ran |
| `work/` | the files in between: the kernel ELF, the trailers, the signed kernel and the loader |
| `packages/` | the Linux packages for the mirror, when `linux_packages` is set |

The [ESP](../overview/glossary-dma-pool.md#esp) holds `EFI/BOOT/BOOTX64.EFI`, and under `EFI/nonos/` the signed `kernel.bin`, `bootloader.trailer`, `boot_root.approval`, `boot.cfg` and, when the seal made one, `kernel.approval`, with `startup.nsh` at its root (`esp`, [`tools/nonos_seal/media.py:59-74`](../../tools/nonos_seal/media.py#L59-L74 "esp")). The description of the seal says these are the files the installer writes to a disk, so the stick and the installed disk boot the same files (`tools/nonos_seal/media.py`).

The USB image starts as a 384 MiB GPT disk with one EFI partition named `NONOS-ESP` from 128 MiB, and the [package store](../overview/glossary-linux-personality.md#package-store) written from LBA 256 (`USB_MB`, [`tools/nonos_seal/media.py:30-31`](../../tools/nonos_seal/media.py#L30-L31 "USB_MB"), `usb`, [`tools/nonos_seal/media.py:59-70`](../../tools/nonos_seal/media.py#L59-L70 "USB_MB")). The seal then lays the files of the pinned `qwen3-0.6b` Qwen tier past the ESP and moves the backup of the partition table to the new end of the disk (`stick_tier`, [`tools/nonos_seal/media.py:81-94`](../../tools/nonos_seal/media.py#L81-L94 "stick_tier")). That step downloads the tier from huggingface.co unless its files are already in `target/models/files` and match their pins (`fetch`, [`tools/nonos_qwen_tier/download.py:59-86`](../../tools/nonos_qwen_tier/download.py#L59-L86 "fetch")).

The FAT serial and every timestamp on the media are pinned, so the media carry no clock (`IMAGE_DATE`, [`tools/nonos_seal/media.py:43-45`](../../tools/nonos_seal/media.py#L43-L45 "IMAGE_DATE")).

After a seal, commit the files it staged under `nonos-data/`, so the next `nix build` of the tree gives exactly the sealed kernel and loader (`say`, [`tools/nonos_seal/__main__.py:102-104`](../../tools/nonos_seal/__main__.py#L102-L104 "say")).

## The checks at the end

Phase 6 stops the seal on the first failure (`checks`, [`tools/nonos_seal/verify.py:51-86`](../../tools/nonos_seal/verify.py#L51-L86 "checks")):

| check | what it holds |
|---|---|
| A | the trust ledger, every file of the trust set by sha256 |
| B | every manifest signature, Ed25519 and ML-DSA-65, under the [trust anchor](../overview/glossary-stark-proof.md#trust-anchor) policy |
| C | the declared capabilities of each binary against its signed manifest |
| D | every STARK membership proof, by the same verifier the kernel and the loader run |
| E | the capsules a fresh build gives against the ones signed |
| F | the kernel and loader a fresh `nix build` gives against the ones sealed |

Check F ties a sealed image to its source even though the seal itself is not reproducible: the unsigned kernel and loader inside it must be byte for byte what `nix build` gives from the tree the seal leaves, once its staged files are committed. [reproducible-builds.md](reproducible-builds.md) has the rest.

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

`make dev-image` copies the source of the checkout into `target/dev/tree`, leaving out key directories, `target/` and `result` (`KEEP_OUT`, `tools/nonos-dev-image:43-45`). It makes that copy its own git repository, makes the CI throwaway keys there and a throwaway market operator key, and seals the development twin of the profile with them (`keys`, `tools/nonos-dev-image:117-143`). The release keys beside a real checkout are never read. The image lands in `target/dev/tree/target/release/<profile>-dev/nonos.img`, and `make dev-boot` boots it (`DEV_ATTR`, `Makefile:73-78`).

The other way is the older make build in `mk/`, which signs with local development keys it generates when none are there; [make-targets.md](make-targets.md) lists its targets. Neither image is a release, and the seal refuses a development twin for one.

The CI boot smoke test seals the full qemu profile, not its development twin, with scratch keys that exist only on the runner, then boots it (`Seal`, `.github/workflows/ci-boot-smoke.yml:82-89`). Those scratch keys include no market operator key, and the seal refuses any image without the development loader when that key is missing, so as the workflow stands at this commit its seal step stops in phase 1 (`required`, `tools/nonos_seal/market.py:71-81`). `make dev-image` makes a throwaway operator key for this reason (`seed`, `tools/nonos-dev-image:127-138`).

## See also

- [Profiles](profiles.md)
- [Reproducible builds](reproducible-builds.md)
- [Host tools](host-tools.md)
- [Device secrets and keys](../security/device-secrets-and-keys.md)
- [Signing and publisher keys](../userland/signing-and-publisher-keys.md)
- [Boot chain and signatures](../security/boot-chain-and-signatures.md)
