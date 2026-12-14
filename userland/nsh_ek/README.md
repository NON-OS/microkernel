# nsh_ek

`nsh_ek` is the registrar half of TPM enrolment for nsh/1: it accepts an EK public area only in the EK Credential Profile templates, checks its certificate against pinned vendor roots, and runs TPM2_MakeCredential to it, so a machine proves its attestation key lives in the TPM whose EK the operator checked ([`lib.rs:17`](src/lib.rs#L17 "enrolment")). The same check is what a juror of a NOX TPM challenge runs against a bonded machine ([`juror.rs:17`](src/juror.rs#L17 "juror")). Its users are `tools/nsh-enrol`, `tpm_enroll_proofs` and `nsh_ek_proofs` (their `Cargo.toml`). Pure, `no_std`. See [nsh-v1-ek](../../docs/nsh/nsh-v1-ek.md).

## How it works

- The EK public area must be exactly template L-1 (RSA 2048) or L-2 (ECC P-256), field for field up to the key ([`public.rs:17`](src/public.rs#L17 "EK")).
- [`check_ek`](src/chain.rs#L79 "check_ek") takes intermediates from the request, trusts them only once a pinned root signed them, at most [`MAX_DEPTH`](src/chain.rs#L43 "MAX_DEPTH") 2, and requires the certificate key to be exactly that EK ([`chain.rs:17`](src/chain.rs#L17 "EK")). [`ROOTS`](src/chain.rs#L36 "ROOTS") are Infineon OPTIGA RSA, Infineon OPTIGA ECC and AMD fTPM.
- [`make_credential`](src/make.rs#L74 "make_credential") shares a seed with the EK by RSA-OAEP or ECDH and KDFe, then derives an AES-128 key and an HMAC key bound to the AK name; only a TPM with that EK and AK recovers it ([`make.rs:17`](src/make.rs#L17 "MakeCredential")).
- [`ak_name`](src/ak.rs#L33 "ak_name") computes the TPM name of the fixed NONOS attestation key from its point alone.
- A juror votes not genuine only on a certificate that does not hold, a wrong answer, or no answer by commit time; a failed send or timeout is never a vote, and retries double their gap ([`juror.rs:23`](src/juror.rs#L23 "votes")).

## What it holds

| File | Holds |
|---|---|
| [`src/public.rs`](src/public.rs#L17 "EK") | EK public area templates |
| [`src/chain.rs`](src/chain.rs#L46 "EkRefusal") | certificate chain, pinned roots, refusals |
| [`src/make.rs`](src/make.rs#L74 "make_credential"), [`src/kdf.rs`](src/kdf.rs#L27 "kdfa"), `oaep.rs` | MakeCredential, KDFa and KDFe, RSA-OAEP with a caller seed |
| [`src/ak.rs`](src/ak.rs#L33 "ak_name") | attestation key name |
| [`src/juror.rs`](src/juror.rs#L76 "step"), [`src/juror_vote.rs`](src/juror_vote.rs#L35 "Vote") | the juror of a TPM challenge |
| `roots/` | the three pinned DER roots |

## Run it

```
cargo test --manifest-path userland/nsh_ek_proofs/Cargo.toml
```

The crate itself has no tests (0 run here on 2026-12-14); see [nsh_ek_proofs](../nsh_ek_proofs/README.md).

## Limits

- Three vendor roots only; an EK from another manufacturer is refused.
- SHA-256 templates only ([`kdf.rs:19`](src/kdf.rs#L19 "SHA")).
- The juror serves a NOX TPM challenge; NOX contracts are unaudited and 0.9.4 is not yet released.
