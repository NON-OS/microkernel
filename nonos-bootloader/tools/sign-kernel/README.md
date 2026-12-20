# NONOS kernel signing tool (Ed25519 and ML-DSA-65)

Command-line tool that signs a NØNOS kernel ELF with Ed25519 and ML-DSA-65 together. Both halves come from local seed files. The bootloader refuses a kernel unless both signatures verify. The formats and the checks of the loader are described in [the signing page](../../../docs/userland/signing-and-publisher-keys.md); the place of this tool in the host tools of the loader is in [the bootloader page](../../../docs/security/boot-chain-and-signatures.md).

---

## What it does

This tool:
- Builds the signed message: the BLAKE3 hash of the kernel ELF, then the rollback index as a little-endian `u32` (36 bytes)
- Signs that message with Ed25519 (RFC 8032) and with ML-DSA-65
- Writes the kernel, then an `NKRSIG2` signature bundle, then a 64-byte `NONOSIMG` footer
- Reads the output back and checks both signatures, always; `--verify` is accepted and changes nothing
- Prints the BLAKE3 hashes of the kernel and the Ed25519 public key, and the Ed25519 public key as a Rust array

The make flow runs it with `--rollback-index $(NONOS_ROLLBACK_INDEX)` and `--verify`, then hands the result to `embed-trailer`, which appends the STARK trailer of the kernel. The seal (`nix run .#seal`) runs the same two tools in the same order.

---

## Security model

- Algorithms: Ed25519 (RFC 8032) and ML-DSA-65, both required
- Key storage:
  - Ed25519: a 32-byte seed file
  - ML-DSA-65: a `NONOSSK1` seed file and its `NONOSPK1` public file, as `capsule-sign keygen` writes them
- Signature binding: the bundle and footer follow the kernel bytes; the rollback index is inside the signed message
- Public keys: compiled into the bootloader by its `build.rs`, which checks the key ids in the bundle against them

Threat model:
- A stolen Ed25519 key alone cannot sign a kernel the loader accepts; both keys are needed
- Rotating either key means building a new bootloader

---

## Parts

- [Build and install, command line usage and key management](docs/usage.md)
- [Signature format, embedded keys, verification, policy and troubleshooting](docs/format.md)

---

## License

AGPL-3.0. See the repository LICENSE file.
