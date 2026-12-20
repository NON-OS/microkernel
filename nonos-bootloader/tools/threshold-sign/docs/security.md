# NØNOS threshold signing: security and file formats

This page covers what the tools protect, what the operators must do, the domain separation tags, and the formats of the files the tools exchange.

## Security

**What is protected:**
- Secret shares are zeroized in memory on drop
- Nonces are zeroized after signing
- No party reconstructs the full private key while signing; the dealer at key generation does hold it
- t-1 colluding parties learn nothing about the key

**What you must do:**
- Distribute key shares over secure channels
- Store key shares in protected storage (HSM if possible)
- Never reuse nonces; delete them after round 2
- Verify the coordinator isn't malicious (commitments are binding)

**Domain separation:**
```
NONOS:FROST:v1           Base domain
NONOS:FROST:COMMIT:v1    Binding factor
NONOS:FROST:CHALLENGE:v1 Schnorr challenge
```

---

## File formats

**Key share** (JSON, keep secret):
```json
{
  "participant_id": 1,
  "secret_share": "hex...",
  "public_share": "hex...",
  "group_public_key": "hex...",
  "verification_shares": [...],
  "config": {"threshold": 3, "total_signers": 5}
}
```

**Public key package** (JSON, share freely):
```json
{
  "group_public_key": "hex (32 bytes)",
  "verification_shares": {"1": "hex...", ...},
  "config": {"threshold": 3, "total_signers": 5}
}
```

**Signature** (binary, 64 bytes):
```
[R: 32 bytes][s: 32 bytes]
```

The layout is that of Ed25519, but the challenge is SHA-512 over the domain `NONOS:FROST:CHALLENGE:v1`, then `R`, the group key and the message. A standard Ed25519 verifier hashes `R`, the key and the message with no domain, so it refuses these signatures; check them with `threshold-verify` or `verify_signature`.
