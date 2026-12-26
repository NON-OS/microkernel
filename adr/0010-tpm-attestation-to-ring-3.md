# ADR 0010: the attestation document is read and written in ring 3

**Status:** accepted, 2026-12-20. Design only: this record changes no code. It names what of the TPM code leaves ring 0, what stays and why, the interface between the two, and the checks that hold the move.

How to read it. A sentence about the tree cites the file and line it rests on, on main at 75ffc1035. A sentence marked "proposed" describes code that does not exist. A count comes with the command that produced it.

## Context

The ring-0 code of the x86_64 `microkernel-core` kernel is 170,294 lines in 6,229 files (`python3 tools/nonos-tcb` over the dep-info of a `cargo check` of that profile, d92fe4b52, 2026-12-20). The TPM driver under `src/security/tpm` and the attestation document under `src/security/attest_doc` are in it. Most of the TPM code sends commands that only ring 0 may send; a part of it only reads replies and writes bytes for someone else to check.

## What the code does today

1. **The kernel binds the document to its own state.** `produce` takes the registry root, the release set and the DMA posture from kernel state ([`src/security/attest_doc/produce.rs:46`](../src/security/attest_doc/produce.rs#L46 "registry_root")) and folds them with the caller challenge into the qualifying data the TPM signs ([`:49`](../src/security/attest_doc/produce.rs#L49 "qualifying_data")).
2. **The log copy and the quote are taken under one lock**, the lock every PCR 14 extend takes, so the log carried is the one the quoted PCR 14 holds ([`produce.rs:52`](../src/security/attest_doc/produce.rs#L52 "with_events")).
3. **The command is built and sent in ring 0.** `quote_pcrs` builds the TPM2_Quote ([`src/security/attest_doc/produce_quote.rs:48`](../src/security/attest_doc/produce_quote.rs#L48 "build_quote")) and sends it through the transport ([`:51`](../src/security/attest_doc/produce_quote.rs#L51 "transact_resending")).
4. **The reply is read and judged in ring 0.** `judge` parses the response ([`src/security/attest_doc/produce_judge.rs:39`](../src/security/attest_doc/produce_judge.rs#L39 "parse_quote")), checks that it answers the qualifying data ([`:42`](../src/security/attest_doc/produce_judge.rs#L42 "check_attest")), and returns no quote when the PCRs moved between the read and the quote, so the caller asks again ([`:50`](../src/security/attest_doc/produce_judge.rs#L50 "None")).
5. **The document is encoded in ring 0** and copied to the caller ([`src/syscall/microkernel/attest_doc.rs:86`](../src/syscall/microkernel/attest_doc.rs#L86 "encode")). A refusal names its reason on the console only ([`src/syscall/microkernel/attest_doc.rs:81`](../src/syscall/microkernel/attest_doc.rs#L81 "ATTEST")).
6. **Enrolment already formats in ring 3.** `MkEnroll` runs five fixed TPM operations for the capsule that proves ([`src/syscall/microkernel/device_proof/enroll/call.rs:33`](../src/syscall/microkernel/device_proof/enroll/call.rs#L33 "sys_enroll")); its request reader bounds what reaches the TPM before the TPM is asked anything ([`request.rs:69`](../src/syscall/microkernel/device_proof/enroll/request.rs#L69 "activate_credential")).
7. **The owner seal is interim.** `MTOW` is removed once the TPM service exists ([`abi/syscalls.toml:1673`](../abi/syscalls.toml#L1673 "Interim")).

## Decision

Proposed:

1. **Moves to `capsule_attest`:** the reading of the quote reply (`src/security/tpm/quote/response.rs`, `attest.rs`, `digest.rs`), the verdict on it (`src/security/attest_doc/produce_judge.rs`), the retry when the PCRs moved, and the encoding of the document (`document.rs`, `document_consts.rs`, `document_encode.rs`, `quote_shape.rs`).
2. **Stays in ring 0:** the transport (`crb`, `fifo`, `mmio`, `transport`, `resend`), PCR extend and read, the AK load, `build_quote`, the qualifying data from kernel state, the log copy and quote under one lock, the pace, `machine_key`, `device_secret`, the owner seal and `MkEnroll` with its request reader.
3. **The interface.** A new call, gated by `AttestRead`, takes a 32-byte challenge and writes one fixed-layout record: the challenge, the registry root, the release set, the capsule count, the DMA posture fields, the PCR values read, the TCG log bytes, the raw TPM response and the AK public area, each with its length. Every length is bounded by `abi/syscalls.toml` `[limits]`. The kernel reads no byte of it after the TPM answers.
4. **`MADC` is retired, not changed.** The libc `attest` call asks `capsule_attest` over IPC instead; once no capsule calls `MADC`, its number goes to `src/syscall/microkernel/retired.rs` and `abi/syscalls.toml` with its check.
5. **Enrolment and the owner seal do not move.** Their kernel halves are the TPM commands themselves; their formatting is already in ring 3. `MTOW` is retired only by the TPM service its own plan names.

## Why the kernel no longer trusts the answer

- A bug in the moved code runs in `capsule_attest`: it cannot write kernel memory, and it holds no capability to another capsule beyond its IPC peers.
- The kernel enforces nothing on the verdict. The TPM signs qualifying data the kernel computed from its own state; the capsule never supplies it, so a lying capsule can only spoil a document, never make one that claims a registry the machine does not have. The remote verifier checks the signature, the nonce and the PCR digest again; the kernel verdict today is a courtesy to the caller, not a gate.
- The capsule gets no raw TPM access, so a bug in it cannot clear the TPM or remove the floor pair.
- What is lost: the console reason for a refused document moves with the encoding. The capsule keeps the rule of item 5 of the code today: one errno for every refusal.

## Limits

- The gain is small. The files that move hold 205 code lines (`grep -cvE '^\s*(//|$)'` over them, d92fe4b52, 2026-12-20); the new call adds kernel code. The net count is measured when the unit is built, never promised before.
- The publish quote of the workbench (`src/syscall/microkernel/workbench_consent/quote.rs`) shares `judge`; it moves in the same unit or the judge stays for it.
- Retiring `MADC` reaches every capsule that links the libc `attest` call; each needs the IPC peer `capsule_attest` in its manifest.

## Check it yourself

- Proof crates that mount the moved files and move their `#[path]` to the capsule copies, with no test removed: `tpm_enroll_proofs`, `attest_doc_proofs`, `attest_key_proofs`, `nsh_attest_proofs`, `kernel_proofs` (`grep -rn 'attest_doc/\|tpm/quote' userland/*_proofs`).
- A fuzz target for the quote reply reader and the document encoder.
- `cargo check` of every shipped kernel profile, `bash nonos-ci/local-checks.sh origin/main`, `python3 tools/nonos-tcb` down or equal.
- A booted run on Nil: a document fetched through `capsule_attest` verifies with the host verifier against the same machine, and the suites of `docs/release/0.9.4/runtimes-booted.md` the area reaches hold their counts.
