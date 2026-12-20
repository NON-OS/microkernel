# nonos-keygen: generating keys, the command line and the output

This page covers how to generate keys, every command line option, and the files a run writes.

## Generating keys

The simplest case is a single signing key for development:

```
./target/release/nonos-keygen \
  --count 1 \
  --out-dir ./keys \
  --allow-write-secrets
```

You'll get `signer1.key` (the 32-byte secret), `signer1.pub.raw` (the 32-byte public key), and encoded versions of both. The secret files are created with mode 0600 so only you can read them.

For a signer set of four with a recorded threshold of three:

```
./target/release/nonos-keygen \
  --count 4 \
  --threshold 3 \
  --out-dir ./keys \
  --signers signers.json \
  --operator "your-name@example.com" \
  --allow-write-secrets
```

The `--operator` flag hashes your identity into the generation log for audit purposes. The `signers.json` file lists the public key of each signer along with SHA-256 and BLAKE3 fingerprints so you can verify them through independent channels.

`--pub-only` still generates fresh keypairs, then writes only their public halves and the manifest and drops the secrets. The public keys it writes belong to secrets nobody holds, so it cannot describe keys made elsewhere. It is useful only for testing the layout:

```
./target/release/nonos-keygen \
  --count 4 \
  --out-dir ./keys \
  --signers signers.json \
  --pub-only
```

---

## Command line reference

`--count` or `-c` sets how many keypairs to generate. Defaults to 4.

`--out-dir` or `-o` specifies the output directory. Defaults to `keys`.

`--threshold` sets the number of signatures required in a multisig scheme. Defaults to majority (count/2 + 1).

`--signers` writes the signers manifest to the given path. Without this flag, no manifest is created.

`--id-prefix` changes the naming scheme. Default is `signer`, so you get `signer1`, `signer2`, etc.

`--format` controls which format gets printed to stdout: `raw`, `hex`, or `base64`. All formats are always written to disk regardless.

`--pub-only` generates the keypairs as usual and skips writing the secret files, so the secrets are lost. It does not import keys made elsewhere.

`--allow-write-secrets` is required to write secret files. The tool refuses without it to prevent accidents.

`--insecure-world-readable` sets file permissions to 0644 instead of 0600. Only use this for throwaway test keys.

`--operator` records an identifier for who ran the generation. Gets hashed in the log for privacy.

---

## Output structure

After generation, your output directory looks like this:

```
keys/
  signer1.key           # 32-byte secret seed (PROTECT THIS)
  signer1.key.hex       # same, hex encoded
  signer1.key.b64       # same, base64 encoded
  signer1.pub.raw       # 32-byte public key
  signer1.pub.hex       # same, hex encoded
  signer1.pub.b64       # same, base64 encoded
  signers.json          # manifest with fingerprints
  generation_log.json   # audit trail
```

The secret files have mode 0600. The generation log captures the tool version, rustc and cargo versions, git commit if available, a fingerprint of the host machine, the operator hash, timestamp, key count, and threshold. This gives you a complete forensic trail of the key generation event.
