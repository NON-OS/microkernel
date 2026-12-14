# agentproof_receipt

AgentProof receipt v0 (NAPR): the format, its writer, and the offline verifier a host runs over a receipt a NONOS machine handed it ([`Cargo.toml:17`](Cargo.toml#L17 "NAPR")). Nothing a receipt carries is taken on its word: the box, the app and the challenge of the document are each recomputed from its bytes ([`src/lib.rs:19`](src/lib.rs#L19 "recomputed")). `capsule_prove` builds the writer alone, without default features ([`../capsule_prove/Cargo.toml:34`](../capsule_prove/Cargo.toml#L34 "agentproof_receipt")); the `agentproof-receipt` command is the verifier. The receipt and its status are documented in [the receipt page](../../docs/agentproof/receipt.md) and [receipt verification](../../docs/agentproof/receipt-verify.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    kernel[Kernel record and doc] -->|MkAttestDoc| writer[napr write]
    writer -->|NAPR bytes| receipt[Receipt]
    receipt -->|read| reader[napr read]
    trust[Trust file] -->|AK releases supervisors| verify[verify]
    reader -->|fields| verify
    verify -->|Verdict| said[Verified and what it holds]
    verify -->|Refusal by name| refusal[Refused]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class kernel ring0
    class writer,reader,verify,said,receipt ring3
    class trust trusted
    class refusal refused
```

## How it works

A receipt is a 6-byte head, then seven length-prefixed fields: the 240-byte NFSR v1 record, the box word, the 256-byte app policy, the launcher measurement, the NONOSATT v6 document with its unsigned parts cleared, the registry entries and the PCR 14 capsule events ([`src/napr/mod.rs:19`](src/napr/mod.rs#L19 "field")). A reader refuses another version, a short or long field, and any trailing byte, so one receipt has one encoding ([`src/napr/mod.rs:29`](src/napr/mod.rs#L29 "encoding")). The verifier checks the document through `nsh_attest` under the pinned AK, folds the entries to its signed root, replays PCR 14 from the capsule events, and recomputes slot 0 from the app and the box ([`src/verify/doc.rs:18`](src/verify/doc.rs#L18 "nsh_attest"), [`src/verify/capsules.rs:17`](src/verify/capsules.rs#L17 "PCR")). Each failure is a named `Refusal`, so a receipt is never mostly verified ([`src/verify/refusal.rs:17`](src/verify/refusal.rs#L17 "mostly")).

## What it holds

| Path | Holds |
|---|---|
| [`src/napr/`](src/napr/mod.rs) | layout, reader, writer, document clearing, capsule walk of the TCG2 log |
| [`src/verify/`](src/verify/mod.rs) | document, run, capsules, ran, release verdict, pin, refusals |
| [`src/trust.rs`](src/trust.rs), [`src/trust_file.rs`](src/trust_file.rs) | what a verifier trusts and its text form: `release`, `supervisor`, one `ak` ([`trust_file.rs:17`](src/trust_file.rs#L17 "release")) |
| [`src/cli.rs`](src/cli.rs), `cli_pin.rs`, `cli_ran.rs`, `cli_says.rs` | the command: `verify [--release] <receipt> <trust>`, `pin <receipt>` |
| [`src/bin/agentproof_receipt.rs`](src/bin/agentproof_receipt.rs) | the binary, behind the `verify` feature ([`Cargo.toml:36`](Cargo.toml#L36 "required-features")) |
| `seal_slot` | the slot 0 rule of `capsule_linux`, mounted from its file ([`src/lib.rs:42`](src/lib.rs#L42 "seal_slot")) |
| [`fuzz/`](fuzz/fuzz_targets/napr.rs) | a fuzz target for the reader |

Exit codes: 0 verified, 1 refused by name, 2 unusable input ([`src/cli.rs:17`](src/cli.rs#L17 "Exit")).

## Run it

```sh
cargo build --manifest-path userland/agentproof_receipt/Cargo.toml --bin agentproof-receipt
agentproof-receipt pin receipt.napr > trust.txt
agentproof-receipt verify --release receipt.napr trust.txt
```

The crate holds no tests; they are in [`agentproof_receipt_proofs`](../agentproof_receipt_proofs/README.md). A test build ran here on 2026-12-14 with `--offline --locked`: 0 tests, success.

## Limits

- v0 checks no EK certificate chain, so a receipt never says the TPM maker vouched for the key ([`src/trust.rs:18`](src/trust.rs#L18 "EK")).
- Trust on first use: `pin` takes the trust file from the receipt itself ([`src/verify/pin.rs:17`](src/verify/pin.rs#L17 "first")).
- A development image admits capsules by path alone; its receipts verify and are said to be not from a release ([`src/verify/release.rs:20`](src/verify/release.rs#L20 "development")).
- Per [the receipt page](../../docs/agentproof/receipt.md), no receipt has been made on hardware or by a release image.
