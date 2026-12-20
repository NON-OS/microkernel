# NONOS kernel signing tool: build, command line and keys

This page covers how to build and install the tool, its command line, and how its keys are made and kept.

## Build and install

The tool is its own Cargo workspace. From this directory:
```
cargo build --release
```

Binary location:
```
target/release/sign-kernel
```

---

## CLI usage

### Local key signing

```
sign-kernel \
  --key signing_key_v1.bin \
  --mldsa65-key kernel_mldsa65.seed \
  --mldsa65-pub kernel_mldsa65.pub \
  --rollback-index 1 \
  --input target/x86_64-nonos/release/nonos-kernel \
  --output kernel_signed.bin \
  --verify
```

There is no Vault path. The one this tool had signed a hash of the 36-byte message rather than the message, so nothing it produced could verify at the loader, and it took the public key from the server without pinning it (NKA-2026-144).

### Options

| Flag | Description |
|------|-------------|
| `-k, --key FILE` | Path to the 32-byte Ed25519 seed file, required |
| `--mldsa65-key FILE` | ML-DSA-65 seed file, required |
| `--mldsa65-pub FILE` | ML-DSA-65 public key file, required |
| `-i, --input FILE` | Kernel ELF to sign |
| `-o, --output FILE` | Output path for the signed image |
| `--rollback-index N` | Rollback index signed into the message (default 0) |
| `--verify` | Accepted; both signatures are always verified after signing |
| `-v, --verbose` | Print detailed output |

---

## Key management

### Development keys

The Ed25519 seed is 32 random bytes:
```
dd if=/dev/urandom bs=32 count=1 > signing_key_v1.bin
chmod 600 signing_key_v1.bin
```

The ML-DSA-65 pair comes from `capsule-sign keygen --alg mldsa65 --out <prefix>`. The release keys live under `nonos-bootloader/keys/` on the release signing machine, which git ignores.

Never commit key files to git.
