```

    ##    ##   ######   ##    ##   ######    ######
    ###   ##  ##    ##  ###   ##  ##    ##  ##    ##
    ####  ##  ##    ##  ####  ##  ##    ##  ##
    ## ## ##  ##    ##  ## ## ##  ##    ##   ######
    ##  ####  ##    ##  ##  ####  ##    ##        ##
    ##   ###  ##    ##  ##   ###  ##    ##  ##    ##
    ##    ##   ######   ##    ##   ######    ######

    ██╗  ██╗███████╗██╗   ██╗ ██████╗ ███████╗███╗   ██╗
    ██║ ██╔╝██╔════╝╚██╗ ██╔╝██╔════╝ ██╔════╝████╗  ██║
    █████╔╝ █████╗   ╚████╔╝ ██║  ███╗█████╗  ██╔██╗ ██║
    ██╔═██╗ ██╔══╝    ╚██╔╝  ██║   ██║██╔══╝  ██║╚██╗██║
    ██║  ██╗███████╗   ██║   ╚██████╔╝███████╗██║ ╚████║
    ╚═╝  ╚═╝╚══════╝   ╚═╝    ╚═════╝ ╚══════╝╚═╝  ╚═══╝

```

# nonos-keygen

Ed25519 signing key generator for the NØNOS boot attestation chain.

---

## What this tool does

Every kernel that boots on NØNOS must carry an Ed25519 and an ML-DSA-65 signature. This tool generates Ed25519 keypairs only. The release keys, Ed25519 and ML-DSA-65 both, come from the release signer instead; see [the keys page](../../../docs/security/device-secrets-and-keys.md).

When you run keygen, it pulls entropy from the cryptographic RNG of your operating system, derives one or more Ed25519 keypairs, writes them to disk with proper permissions, and produces an audit log documenting exactly how and when the keys were created. The secret key bytes are zeroized from memory the moment they hit the filesystem.

The output includes the raw 32-byte seed (what you actually protect), hex and base64 encoded versions for convenience, and the derived public key in all three formats. With `--signers` it also writes a signers manifest with fingerprints for each key. The bootloader has threshold code (`verify_multisig` on `KeystoreV2`), but nothing on the kernel signing path calls it, so a multisig set made here is not checked at boot.

---

## Building

From this directory:

```
cargo build --release
```

The binary lands at `target/release/nonos-keygen`.

---

## Parts

- [Generating keys, the command line reference and the output structure](docs/usage.md)
- [Security considerations, using the keys and verifying fingerprints](docs/security.md)

---

## Dependencies

The cryptography comes from `ed25519-dalek` version 2.1, which implements RFC 8032 Ed25519. Randomness comes from `rand` with `OsRng`. Hashing uses `blake3` and `sha2`. Memory wiping uses `zeroize`. File operations use `tempfile` for atomic writes. Everything else is standard Rust ecosystem tooling.

---

## License

AGPL-3.0-or-later

Copyright 2026 NØNOS Contributors
