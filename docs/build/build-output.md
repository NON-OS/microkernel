# What `make` leaves in `result/`

The flake `artifacts` function writes one tree per build ([`tools/nix/artifacts.nix:1-15`](../../tools/nix/artifacts.nix#L1-L15 "artifacts")):

| path in `result/` | what it is |
|---|---|
| `nonos-build.json` | the resolved configuration and the sha256 of every file below |
| `kernel/nonos-kernel` | the kernel ELF, unsigned |
| `bootloader/nonos_boot.efi` | the UEFI loader, before enrollment and Secure Boot signing |
| `capsules/` | one folder per capsule with its ELF, and `catalogue.json` |
| `linux/` | the Linux userland and its data files |
| `nonos.cdx.json` | the bill of materials ([sbom.md](sbom.md)) |

The kernel embeds the certificate, manifest and STARK trailer of every capsule it ships, read from the [trust set](../overview/glossary-stark-proof.md#trust-set) committed under `nonos-data/trust`. When the tree lacks them for a capsule, the flake writes `kernel/README` naming the capsules instead of building the kernel (`kernelNote`, [`tools/nix/artifacts.nix:28-30`](../../tools/nix/artifacts.nix#L28-L30 "kernelNote")). The loader compiles in the kernel public keys; without them the flake writes `bootloader/README` (`loaderNote`, [`tools/nix/artifacts.nix:27-28`](../../tools/nix/artifacts.nix#L27-L28 "loaderNote")).

Nothing in `result/` is an image. It holds no [ESP](../overview/glossary-dma-pool.md#esp), no signature and no trailer of the kernel or the loader. Of the flake steps, only the seal writes an image; the older make build in `mk/` writes its own, signed with local development keys ([make-targets.md](make-targets.md)).

## See also

- [Build NONOS](README.md): from clone to boot.
- [seal.md](seal.md): what turns `result/` into an image.
