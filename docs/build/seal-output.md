# The seal: what it signs, what it writes, and the checks at the end

What the seal signs, the files it writes, and the checks it runs before it finishes; part of [The seal](seal.md).

## What it signs

The build receipt lists what a seal signs (`signs`, `tools/nonos-receipt:156-161`):

| what | signed with |
|---|---|
| every capsule certificate and manifest | Ed25519 and ML-DSA-65, with the [publisher](../overview/glossary-peer-list.md#publisher) keys |
| the kernel, at the [rollback index](../overview/glossary-rollback-index.md#rollback-index) | Ed25519 and ML-DSA-65 |
| `boot_root.approval` and `kernel.approval` | the device policy key |
| `BOOTX64.EFI` | the Secure Boot db key, when the seal has one |

On top of the signatures, the capsules, the kernel and the loader each carry a STARK membership trailer. A [development image](../overview/glossary-claim-epoch.md#development-image) carries only the Merkle path in each trailer, with no [STARK proof](../overview/glossary-stark-proof.md#stark-proof), which only its own gates accept (`path_only`, [`tools/nonos_seal/__main__.py:76-83`](../../tools/nonos_seal/__main__.py#L76-L83 "path_only")). [Boot chain and signatures](../security/boot-chain-and-signatures.md) and [STARK attestation](../security/stark-attestation.md) describe how the boot checks them.

## What it writes

Everything goes to `target/release/<name>/`, where the name is that of the profile, with `-dev` or `-live` when they apply (`out`, [`tools/nonos_seal/__main__.py:51-58`](../../tools/nonos_seal/__main__.py#L51-L58 "args")):

| output | what it is |
|---|---|
| `esp/` | the ESP the image boots from |
| `nonos.img` | the USB image |
| `nonos.iso` | a UEFI ISO of the same ESP |
| `build-receipt.json` | the roots, the loader, the kernel and the media by hash (`build_receipt`, [`tools/nonos_seal/__main__.py:137-139`](../../tools/nonos_seal/__main__.py#L137-L139 "build_receipt")) |
| `nonos-release.json` | the configuration, the build manifest and every sealed file by sha256 (`record`, [`tools/nonos_seal/verify.py:99-111`](../../tools/nonos_seal/verify.py#L99-L111 "record")) |
| `IMAGE-SHA256SUMS`, `IMAGE-BLAKE3SUMS` | the SHA-256 and BLAKE3 of `nonos.img` and `nonos.iso`, one line per file by its name, which `sha256sum -c` and `b3sum -c` check; the release notes tell users to run both (`write`, [`tools/nonos_seal/sums.py:38-55`](../../tools/nonos_seal/sums.py#L38-L55 "write")) |
| `logs/` | one log per command the seal ran |
| `work/` | the files in between: the kernel ELF, the trailers, the signed kernel and the loader |
| `packages/` | the Linux packages for the mirror, when `linux_packages` is set |

The [ESP](../overview/glossary-dma-pool.md#esp) holds `EFI/BOOT/BOOTX64.EFI`, and under `EFI/nonos/` the signed `kernel.bin`, `bootloader.trailer`, `boot_root.approval`, `boot.cfg` and, when the seal made one, `kernel.approval`, with `startup.nsh` at its root (`esp`, [`tools/nonos_seal/media.py:59-74`](../../tools/nonos_seal/media.py#L59-L74 "esp")). The description of the seal says these are the files the installer writes to a disk, so the stick and the installed disk boot the same files (`tools/nonos_seal/media.py`).

The USB image starts as a 384 MiB GPT disk with one EFI partition named `NONOS-ESP` from 128 MiB, and the [package store](../overview/glossary-linux-personality.md#package-store) written from LBA 256 (`USB_MB`, [`tools/nonos_seal/media.py:30-31`](../../tools/nonos_seal/media.py#L30-L31 "USB_MB"), `usb`, [`tools/nonos_seal/media.py:59-70`](../../tools/nonos_seal/media.py#L59-L70 "USB_MB")). The seal then lays the files of the pinned `qwen3-0.6b` Qwen tier past the ESP and moves the backup of the partition table to the new end of the disk (`stick_tier`, [`tools/nonos_seal/media.py:96-106`](../../tools/nonos_seal/media.py#L96-L106 "stick_tier")). It reads them from `target/models/files`, and each is an input named before the seal starts: `make release` runs `nonos-need seal`, which names every one not there, or not of its pinned size and sha256, with the command that fetches it, and the seal names them again with the rest of its inputs before its first long step (`line`, [`tools/nonos_qwen_tier/stick.py:43`](../../tools/nonos_qwen_tier/stick.py#L43 "line"), [`tools/nonos_seal/needs.py:66`](../../tools/nonos_seal/needs.py#L66 "stick")). A release so fetches nothing once it has started; only a development seal, which goes on without its inputs, still downloads a file missing from huggingface.co at that step (`tier_files`, [`tools/nonos_seal/media.py:83-93`](../../tools/nonos_seal/media.py#L83-L93 "tier_files")).

The FAT serial and every timestamp on the media are pinned, so the media carry no clock (`IMAGE_DATE`, [`tools/nonos_seal/media.py:43-45`](../../tools/nonos_seal/media.py#L43-L45 "IMAGE_DATE")).

After a seal, commit the files it staged under `nonos-data/`, so the next `nix build` of the tree gives exactly the sealed kernel and loader (`say`, [`tools/nonos_seal/__main__.py:80-82`](../../tools/nonos_seal/__main__.py#L80-L82 "say")).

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
