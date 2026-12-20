# nonos-keygen: security, using the keys and checking fingerprints

This page covers where the entropy comes from and how secrets are handled, how the keys are used, and how a signer set checks its fingerprints.

## Security considerations

The entropy comes from `OsRng`, which reads `/dev/urandom` on Linux and the equivalent on other platforms. This is the right choice for key generation.

Secret bytes are explicitly zeroized after being written to disk. The `zeroize` crate handles this, overwriting the memory before deallocation. This prevents secrets from lingering in RAM where they could be recovered through memory dumps or cold boot attacks.

All file writes are atomic. The tool writes to a temporary file, calls fsync, then renames to the final path. If power fails mid-write, you get either the complete file or nothing, never a partial key.

For production use, generate keys on an air-gapped machine or use HSM-backed generation. Never commit secret keys to version control. After copying secrets to their final secure location (encrypted storage, HSM), securely erase the originals. The `shred` command on Linux or similar tools can help, though SSDs complicate secure deletion.

---

## Using the keys

Once you have a signing key, copy it to where the build system expects it:

```
cp keys/signer1.key ../../keys/signing_key_v1.bin
```

Or set `NONOS_SIGNING_KEY` in the environment to the path of the key file.

Then use `sign-kernel` to sign a kernel binary. It also needs an ML-DSA-65 seed and public key, which this tool does not make (`capsule-sign keygen --alg mldsa65` does):

```
cd ../sign-kernel
cargo run --release -- \
  --key /path/to/signer1.key \
  --mldsa65-key /path/to/kernel_mldsa65.seed \
  --mldsa65-pub /path/to/kernel_mldsa65.pub \
  --input kernel.bin \
  --output kernel_signed.bin
```

The bootloader build embeds the Ed25519 public key at compile time, derived from the seed at `NONOS_SIGNING_KEY` or read raw from `NONOS_TRUST_ANCHOR_PUBKEY`, and the ML-DSA-65 key from `NONOS_MLDSA65_PUBKEY`.

---

## Verifying fingerprints

When coordinating a multisig ceremony, each keyholder should verify their public key fingerprints through an independent channel. The signers manifest includes both SHA-256 and BLAKE3 hashes:

```
blake3 keys/signer1.pub.raw
sha256sum keys/signer1.pub.raw
```

Compare these against the values in `signers.json`. If they match, and everyone confirms their own key, you have a verified signer set.
