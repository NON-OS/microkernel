# AgentProof

AgentProof runs a program you do not fully trust, such as an AI agent, as an ordinary Linux
program in a box NONOS enforces, reports what the box refused, and can hand back a receipt: the
sealed record of the run under a TPM quote of the measured kernel, checked offline on a host.
A receipt trusts the kernel, the TPM and the release; it does not trust whoever hands it over
([receipt](receipt.md)). Nothing has been run on hardware, and no release image has made a receipt.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    agent[Agent program] -->|runs in| box[capsule_linux box]
    policy[nonos-box 1 file] -->|box word| box
    box -->|run ends| kernel[Kernel seal]
    kernel -->|NFSR v1 record| prove[nonos.prove RECEIPT job]
    tpm[TPM quote] -->|signs PCRs and root| prove
    prove -->|NAPR v0 bytes| verifier[agentproof-receipt verify]
    trust[Trust file] -->|pinned AK and release| verifier
    verifier -->|exit 0| verdict[Verdict]
    verifier -->|exit 1| refused[Refused by name]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class kernel ring0
    class agent,box,prove,verifier,verdict ring3
    class tpm,trust,policy trusted
    class refused refused
```

## How it works

- **The box.** A program runs under `linux --box <word>`; the word is `strict`, `offline` or
  `allow:...`, and a `nonos-box 1` policy file names one. The file is parsed by
  [`parse`](../../userland/agentproof_policy/src/format/mod.rs#L60 "parse"), which refuses any
  other version ([`line.rs:54`](../../userland/agentproof_policy/src/format/line.rs#L54 "nonos-box")).
- **The seal.** The kernel seals the run into a 240-byte NFSR v1 record whose slot 0 binds the
  program to its box: `BLAKE3("NONOS.agentproof.app.v1" | app_id | box_hash)`
  ([`seal_slot.rs:27`](../../userland/capsule_linux/src/linux/seal_slot.rs#L27 "BOXED_DOMAIN"),
  [`slot0`](../../userland/capsule_linux/src/linux/seal_slot.rs#L31 "slot0")).
- **The receipt.** The Terminal asks nonos.prove for a RECEIPT job
  ([`ask`](../../userland/capsule_terminal/src/term/terminal/agentproof/receipt.rs#L31 "ask")),
  which builds the receipt ([`make`](../../userland/capsule_prove/src/job/receipt.rs#L47 "make"));
  until the ack drops the record, the same request gets the same bytes and any other EBUSY
  ([`receipt_step.rs:25`](../../userland/capsule_prove/src/job/receipt_step.rs#L25 "EBUSY")).
- **The format.** A NAPR v0 receipt opens with `NAPR`
  ([`layout.rs:19`](../../userland/agentproof_receipt/src/napr/layout.rs#L19 "MAGIC")); its document
  answers a challenge under the domain `NONOS-AGENTPROOF-RECEIPT-v0`
  ([`layout.rs:37`](../../userland/agentproof_receipt/src/napr/layout.rs#L37 "CHALLENGE_DOMAIN")).
- **The verifier.** [`verify`](../../userland/agentproof_receipt/src/verify/mod.rs#L41 "verify")
  parses the receipt, checks the document and its quote, the run and the launcher, then gives a
  release verdict apart from verification
  ([`release`](../../userland/agentproof_receipt/src/verify/release.rs#L37 "release")). A
  development image admits every capsule by its path alone, so its receipts verify and say
  `kind not a release` ([receipt-verify](receipt-verify.md)).
- **The Gauntlet.** `tools/agentproof-gauntlet` builds a gauntlet image with the job in it, boots
  it, and judges the serial log
  ([`main`](../../tools/agentproof_gauntlet/run.py#L46 "main")): a pass needs, among others, the
  IOMMU enforcing with 0 unconfined grants
  ([`verdict.py:57`](../../tools/agentproof_gauntlet/verdict.py#L57 "unconfined")).

## Pages

| Page | What it holds |
|---|---|
| [Quickstart](quickstart.md) | an agent written, run in a box, its report read, the box kept as a file, on a booted 0.9.3 development image |
| [Policy format](policy-format.md) | the `nonos-box 1` file, its lines, and `agentproof policy check`, `word` and `hash` |
| [Gauntlet](gauntlet.md) | the job folder, what a pass means, the files a run leaves, use in CI |
| [Receipt](receipt.md) | what is sealed, the NAPR v0 format and the challenge, status in 0.9.3 |
| [Receipt verifier](receipt-verify.md) | the checks in order, the trust file, `pin`, what a pass does not prove |
| [agentproof.yml](agentproof.yml) | a GitHub Actions workflow to copy into another repository |

## Interfaces

| Command | Where | Exit codes |
|---|---|---|
| `linux --box <word> <program>` | Terminal of a booted image | as the program ([box](../using/linux-box.md)) |
| `agentproof policy check\|word\|hash <file>` | host, `userland/agentproof_policy` ([`mod.rs:50`](../../userland/agentproof_policy/src/cli/mod.rs#L50 "Policy")) | 0 policy, 1 refused, 2 usage |
| `agentproof-receipt verify [--release] <receipt> <trust>` | host, `userland/agentproof_receipt` ([`main`](../../userland/agentproof_receipt/src/bin/agentproof_receipt.rs#L26 "verify")) | 0 verified, 1 refused, 2 unusable file |
| `agentproof-receipt pin <receipt>` | host ([`main`](../../userland/agentproof_receipt/src/bin/agentproof_receipt.rs#L35 "pin")) | writes a trust file only when the receipt verifies under it |
| `python3 tools/agentproof-gauntlet --job <dir> --out <dir>` | host with Nix and QEMU ([`run.py:75`](../../tools/agentproof_gauntlet/run.py#L75 "return")) | 0 pass, 1 fail, 2 not built or not booted |

## Limits

- Status in 0.9.3: built and booted on a development image under QEMU with a software TPM and
  test keys; never on hardware, and no release image has made a receipt
  ([receipt](receipt.md)).
- v0 pins the attestation key on first use and checks no EK certificate chain
  ([receipt-verify](receipt-verify.md)).
- The counts in a box report are `capsule_linux` enforcement, not the sealed histogram of the
  kernel; a receipt carries no opening of that histogram ([receipt-verify](receipt-verify.md)).
- A policy file is not signed and is not carried in any receipt ([policy format](policy-format.md)).
- The Gauntlet runs under QEMU on a development image signed with throwaway keys
  ([gauntlet](gauntlet.md)).

## Check it yourself

```
cd tools && python3 -m unittest agentproof_gauntlet.test_verdict agentproof_gauntlet.test_receipt
cd userland/agentproof_proofs && cargo test
cd userland/agentproof_receipt_proofs && cargo test
```
