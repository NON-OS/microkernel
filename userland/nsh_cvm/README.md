# nsh_cvm

`nsh_cvm` is the nsh/1 client check of the hardware evidence of a confidential VM: an AMD SEV-SNP report or an Intel TDX quote, signed under the CPU vendor root, so a client relies on the vendor and not on the hosting provider ([`lib.rs:17`](src/lib.rs#L17 "nsh")). It runs offline from roots pinned as DER in `roots/`, with no network and no clock: the client supplies the certificates the host sent and the policy it holds. Each check refuses with its own name and the first refusal ends it. Its users are `nsh_ek` (for its X.509 reader), `nsh_cvm_proofs` and `nsh_ek_proofs` (their `Cargo.toml`). The protocol is in [nsh and confidential VMs](../../docs/nsh/nsh-v1-cvm.md) and [TDX](../../docs/nsh/nsh-v1-cvm-tdx.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    Roots["pinned vendor roots"] -->|sign| Chain["ASK or PCK chain"]
    Chain -->|endorses| Key["VCEK, VLEK or PCK"]
    Key -->|signature verifies| Report["SNP report or TDX quote"]
    Report -->|fields judged after| Verdict["verdict"]
    Report -->|first failed check| Refused["named refusal"]
    class Roots trusted
    class Chain trusted
    class Key trusted
    class Report ring3
    class Verdict ring3
    class Refused refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## How it works

- SEV-SNP: a VCEK must be signed by a pinned ASK and a VLEK by a pinned ASVK of a generation the policy accepts (Milan, Genoa, Turin, [`PRODUCTS`](src/snp/product.rs#L30 "PRODUCTS")); that the ARK signed the pinned keys is shown by the proofs, not checked at each login ([`chain.rs:17`](src/snp/chain.rs#L17 "endorsement")).
- Report fields are judged only after the signature verifies under an endorsed key, so nothing the host chose is read first ([`snp/check.rs:17`](src/snp/check.rs#L17 "check")).
- REPORT_DATA is bound to the handshake challenge under the label `nsh/1 snp report` ([`bind.rs:25`](src/snp/bind.rs#L25 "LABEL")).
- Revocation lists must cover the time of the check and be signed by the pinned ARK; others are not read ([`revoke.rs:17`](src/snp/revoke.rs#L17 "Revocation")).
- TDX: the quote, the quoting enclave that vouched for its key, the PCK chain to the pinned Intel SGX root, and TCB Info and QE Identity collateral ([`tdx/mod.rs:17`](src/tdx/mod.rs#L17 "TDX")).
- The JSON reader for collateral refuses a repeated name, depth over 12 and documents over 65,536 bytes, so one document reads one way ([`value.rs:17`](src/json/value.rs#L17 "JSON")).

## What it holds

| Path | Holds |
|---|---|
| [`src/snp/`](src/snp/mod.rs#L17 "SEV") | report, chain, fields, policy, revocation, [`check`](src/snp/check.rs#L31 "check"), [`SnpRefusal`](src/snp/refusal.rs#L21 "SnpRefusal") |
| [`src/tdx/`](src/tdx/mod.rs#L17 "TDX") | quote, PCK, PEM, TCB collateral, advisories, [`userland/nsh_cvm/src/tdx/check.rs:54`](src/tdx/check.rs#L54 "check"), [`TdxRefusal`](src/tdx/refusal.rs#L20 "TdxRefusal") |
| [`src/x509/`](src/x509/mod.rs#L17 "X") | the X.509 subset the vendor chains use; any other shape refused |
| [`src/der.rs`](src/der.rs#L17 "DER") | strict DER reader |
| [`src/json/`](src/json/mod.rs#L16 "JSON") | strict JSON with the exact bytes of each value kept |
| `roots/` | pinned AMD keys per generation and the Intel SGX root |

## Run it

```
cargo test --manifest-path userland/nsh_cvm_proofs/Cargo.toml
```

The crate itself has no tests (0 run here on 2026-12-14); see [nsh_cvm_proofs](../nsh_cvm_proofs/README.md).

## Limits

- No client crate in the tree links it except through `nsh_ek` and the proofs (`Cargo.toml` search).
- Fetching collateral and revocation lists is the caller; a stale list fails the check.
