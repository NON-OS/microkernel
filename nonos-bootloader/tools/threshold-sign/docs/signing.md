# NØNOS threshold signing: the distributed ceremony and local testing

This page walks through a distributed signing, from the one-time setup through both rounds to aggregation and verification, and how to run it all on one machine.

## Distributed signing

This is how it works when participants don't trust each other and run on separate machines.

### Setup (once)

Someone trusted generates the key shares:

```
threshold-keygen -t 3 -n 5 -o keys/
```

This creates `key_share_1.json` through `key_share_5.json` plus `public_key_package.json`. Distribute each share to its participant over a secure channel. Delete the shares after distribution; the coordinator should not keep copies.

### Round 1

Each participant runs independently:

```
threshold-round1 -k my_key_share.json -c my_commitment.json -n my_nonces.json
```

They send `my_commitment.json` to the coordinator and keep `my_nonces.json` secret.

### Package creation

Coordinator collects commitments and bundles them with the message:

```
threshold-create-package -m message.bin -c commit_1.json commit_2.json commit_3.json -o signing_package.json
```

Sends `signing_package.json` back to all participants.

### Round 2

Each participant generates their signature share:

```
threshold-round2 -p signing_package.json -n my_nonces.json -k my_key_share.json -o my_sig_share.json
```

They send `my_sig_share.json` to the coordinator and delete `my_nonces.json`; nonces must never be reused.

### Aggregation

Coordinator combines the shares:

```
threshold-aggregate -p signing_package.json -s sig_1.json sig_2.json sig_3.json -k public_key_package.json -o signature.bin
```

Output is a 64-byte signature, `R` then `s`.

### Verification

Anyone can verify with just the public key:

```
threshold-verify -m message.bin -s signature.bin -k public_key_package.json
```

---

## Testing locally

For development, you can run everything on one machine:

```
threshold-keygen -t 2 -n 3 -o test_keys/

threshold-sign \
  -m message.txt \
  -k test_keys/key_share_1.json test_keys/key_share_2.json \
  -p test_keys/public_key_package.json \
  -o signature.bin

threshold-verify -m message.txt -s signature.bin -k test_keys/public_key_package.json
```

This is for testing only. Production deployments must use the distributed workflow.
