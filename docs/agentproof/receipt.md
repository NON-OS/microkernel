# AgentProof receipt v0: the format and the offline verifier

A receipt says: this NONOS kernel, measured into this TPM PCR 9, sealed this run of this
program in this box, and the TPM signed it. It trusts the kernel, the TPM and the release.
It does not trust whoever hands the receipt over.

**Status.** Built, and booted on a development image under QEMU with a software
TPM and test keys (26 October 2026, main); no later run is recorded. A headless Gauntlet run of `linux --box
strict python3 ...` got a 7246-byte receipt from the RECEIPT job of `nonos.prove`, logged it and
acknowledged it, and the record was dropped. The rule of the job held: asked again, the same
bytes; asked anything else, EBUSY; after the ack, the record gone. On the host the receipt
verified by every check, under a trust pinned from it on first use, and said `kind not a
release: 56 path-only capsules`, as a development image must; `--release` refused it.
Each of its 7246 bytes flipped alone was refused. Nothing has been run on hardware, and no
release image has made a receipt.

## What is sealed today

The family of a boxed run is sealed by the kernel, in a 240-byte NFSR v1 record ([RECORD](../../userland/agentproof_receipt/src/napr/layout.rs#L22 "RECORD")). Its slot 0 binds
the program to the box it was held in ([slot0](../../userland/capsule_linux/src/linux/seal_slot.rs#L31 "slot0")):

```
BLAKE3("NONOS.agentproof.app.v1" | app_id | box_hash)
```

`app_id` is that of the program (`nonos_linux_policy::app_id`, [identity.rs](../../userland/nonos_linux_policy/src/identity.rs#L37 "app_id")), and `box_hash` is the policy
hash of the box, the one the report shows. Outside a box, slot 0 is the app_id as before ([seal_slot.rs](../../userland/capsule_linux/src/linux/seal_slot.rs#L38 "None")). The
BusyBox of the personality itself has no app_id. In a box its note binds the box alone, so its run
is sealed, and its receipt names no program.

## The format: NAPR v0

Big-endian. The head is `NAPR` and version 0 (two bytes; [MAGIC](../../userland/agentproof_receipt/src/napr/layout.rs#L19 "MAGIC"), [VERSION](../../userland/agentproof_receipt/src/napr/layout.rs#L20 "VERSION")). Then seven fields, each a `u32`
length and its bytes:

The bounds are the constants of [layout.rs](../../userland/agentproof_receipt/src/napr/layout.rs#L22 "RECORD") to [CAPSULES_MAX](../../userland/agentproof_receipt/src/napr/layout.rs#L33 "CAPSULES_MAX").

| field | bytes | what |
|---|---|---|
| record | 240 | the NFSR v1 record of the run |
| box | 1 to 255 | the `--box` word of the box |
| app policy | 256 | the NLXPOL01 policy of the program |
| launcher | 32 | the measurement of the capsule that asked, from the kernel registry |
| doc | up to 1088 KiB | the NONOSATT v6 attestation document ([DOC_VERSION](../../src/security/attest_doc/document_consts.rs#L25 "DOC_VERSION")), its unsigned parts cleared |
| entries | 45 each, 1 to 4096 | what `MkAttestEntries` gave with the document: every capsule running, with its pid, measurement, capabilities and authority |
| capsules | 65 each, 0 to 4096 | the body of each PCR 14 event from the log of the document |

- The document answers the challenge of the receipt:
  `BLAKE3("NONOS-AGENTPROOF-RECEIPT-v0" | every byte before the doc length)` ([CHALLENGE_DOMAIN](../../userland/agentproof_receipt/src/napr/layout.rs#L37 "CHALLENGE_DOMAIN"), [challenge](../../userland/agentproof_receipt/src/napr/mod.rs#L59 "challenge")).
- The three parts the quote does not sign are the capsule count, the complete
  flag of the registry and the firmware event log. A receipt carries the count as 0, the flag clear and
  the log empty ([cleared](../../userland/agentproof_receipt/src/napr/doc_form.rs#L50 "cleared")). Left in, they would be bytes anyone could change without the receipt
  failing, so a receipt claims nothing of them.
- One receipt has one encoding. A reader refuses another version, a field of the wrong
  length, an entries or capsules field that is not whole items, and any byte after the
  capsules ([Fault](../../userland/agentproof_receipt/src/napr/read.rs#L22 "Fault"), [parse](../../userland/agentproof_receipt/src/napr/read.rs#L31 "parse")).
- The entries and the capsules come after the doc, outside the challenge. The quote binds
  the entries through the registry root they must fold to, and the capsules through PCR
  14, which they must replay to from zero. The log they come from is not carried: the
  replay reads only the events of PCR 14, so the rest of it would be bytes no check holds.

How a receipt is checked, the trust file it is checked against, and what a pass does not prove: [the receipt verifier](receipt-verify.md).
