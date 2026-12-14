# hwreport_seal

The seal of the hardware receipt: the challenge a machine TPM quotes over its
hardware report, the bundle that carries the report beside the quote, and the
digest the receipt is sent under. `capsule_hwreport` writes receipts with it,
`capsule_prove_fetch` and `proof_abi_proofs` read them, and `hwreport_proofs`
tests it ([`Cargo.toml`](Cargo.toml)). It is `no_std`; its one dependency is
the pure BLAKE3 crate. Its fields live here until the receipt chain codec of
[`abi/receipt_chain.md`](../../abi/receipt_chain.md) is on main.

## What it holds

| Module | Role |
|---|---|
| [`challenge`](src/challenge.rs#L23 "challenge") | BLAKE3 over `NONOS.hwreport.quote.v1` and the report: the 32 bytes `mk_attest_doc` takes |
| [`bundle`](src/bundle.rs#L63 "read") | `write` and `read` of the receipt; a reader takes the bytes exactly or refuses them by name |
| [`digest`](src/digest.rs#L26 "digest") | BLAKE3 over `NONOS.hwreport.send.v1` and the whole bundle: what the person approves before the receipt leaves |

The receipt, version 1, little-endian ([`src/lib.rs:17`](src/lib.rs#L17 "receipt")):

| Field | Bytes |
|---|---|
| magic `NONOS-HWRECEIPT\n` | 16 |
| version, 1 | 2 |
| reserved, 0 | 2 |
| report length, then the report (`nonos_hwreport` version 1) | 4 + n |
| quote length, then the NONOSATT document | 4 + m |

[`src/challenge.rs:22-27`](src/challenge.rs#L22-L27 "challenge"):

```rust
/// BLAKE3(DOMAIN | report): the 32 bytes mk_attest_doc takes as its challenge.
pub fn challenge(report: &[u8]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(DOMAIN).update(report);
    *h.finalize().as_bytes()
}
```

Because the challenge is the qualifying data of the NONOSATT document, the TPM
signature covers every line of the report. The two domains keep the send
digest apart from the quote challenge.

## Run it

The crate has no tests of its own and no `Cargo.lock`; it was not run alone
here. Its proofs are `seal_tests.rs` and `digest_tests.rs` in
[`hwreport_proofs`](../hwreport_proofs/README.md), which check both hashes
against an independent BLAKE3 ([seal](../hwreport_proofs/src/seal_tests.rs#L26 "the_challenge_matches_an_independent_blake3")).

## Limits

It checks no TPM signature and no certificate chain: it only lays out and
reads the bytes. A receipt has not yet been sent from a machine
([hardware report](../../docs/hardware/hwreport.md)).
