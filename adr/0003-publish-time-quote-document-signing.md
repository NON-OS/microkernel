# ADR 0003, document: the publish document and the key

Part of the [document](0003-publish-time-quote-document.md) of ADR 0003: the
byte layout of `NONOSPUB`, what the TPM signs, and the key that signs it.
Every section on this page is proposed unless a sentence cites a line; a cited
line is the tree as it stands.

## The publish document, `NONOSPUB` version 1 (proposed)

Link 7 of a published receipt holds exactly these bytes. Integers are big-endian and a variable field is a `u32` length and then its bytes, as in the machine document ([`userland/nsh_attest/src/doc/parse.rs:66-69`](../userland/nsh_attest/src/doc/parse.rs#L66-L69 "sized")).

| Offset | Bytes | Field | Value |
|---|---|---|---|
| 0 | 8 | magic | `NONOSPUB` |
| 8 | 4 | version | 1 |
| 12 | 32 | head | L6 of the receipt this document sits in |
| 44 | 32 | app_key | the Ed25519 developer public key of the app |
| 76 | 32 | pcr8 | SHA-256 PCR 8 as read beside the quote |
| 108 | 32 | pcr9 | SHA-256 PCR 9 as read beside the quote |
| 140 | 4 + n | attest | the `TPMS_ATTEST` the TPM signed, 1 to 1024 bytes |
| | 4 + n | signature | the `TPMT_SIGNATURE`, ECDSA P-256 over SHA-256, 1 to 72 bytes |
| | 4 + 64 | ak_public | the public point of the publish key, x then y |

Nothing follows `ak_public`. The largest document is 140 + 1028 + 76 + 68 = 1312 bytes. The three limits are the ones the parser holds for the machine document ([`userland/nsh_attest/src/consts.rs:42`](../userland/nsh_attest/src/consts.rs#L42 "MAX_ATTEST"), [`:45`](../userland/nsh_attest/src/consts.rs#L45 "MAX_SIG"), [`:47`](../userland/nsh_attest/src/consts.rs#L47 "AK_LEN")). The magic differs from `NONOSATT` ([`userland/nsh_attest/src/consts.rs:20`](../userland/nsh_attest/src/consts.rs#L20 "DOC_MAGIC")), so neither parser reads the other document: each stops at the first eight bytes ([`userland/nsh_attest/src/doc/parse.rs:33-35`](../userland/nsh_attest/src/doc/parse.rs#L33-L35 "DOC_MAGIC")).

What the document leaves out, against the machine document ([`userland/nsh_attest/src/doc/parse.rs:44-69`](../userland/nsh_attest/src/doc/parse.rs#L44-L69 "registry_root")): the registry root, the release set, the capsule count, the DMA posture, PCR 0, 1, 2, 4, 7 and 14, and the firmware event log. The [privacy page](0003-publish-time-quote-privacy.md) gives the reason for each field that stays.

## What the TPM signs (proposed)

The quote is one `TPM2_Quote`, the command the kernel already builds ([`src/security/tpm/quote/command.rs:34`](../src/security/tpm/quote/command.rs#L34 "build_quote")), with:

- **the selection** SHA-256, PCR 8 and PCR 9, which is the select bitmap `00 03 00`. PCR 8 and 9 are the two the loader extends outside the firmware log, held to the values of a release ([`userland/nsh_attest/src/consts.rs:33-36`](../userland/nsh_attest/src/consts.rs#L33-L36 "REPLAYED_PCRS"));
- **the qualifying data** `Q = BLAKE3("nonos.attest.publish.v1" | head | app_key)`, 32 bytes, where `|` is concatenation and both inputs are 32 bytes, so no length field is needed.

The `TPMS_ATTEST` the signature covers therefore holds, by the TPM 2.0 library specification (part 2, `TPMS_ATTEST` and `TPMS_QUOTE_INFO`): the generated magic, the quote type, the qualified name of the signing key, `Q` as extraData, the clock info, the firmware version, the selection and the SHA-256 digest of PCR 8 then PCR 9. The verifier reads those fields with the parser that exists ([`userland/nsh_attest/src/quote/attest.rs:42`](../userland/nsh_attest/src/quote/attest.rs#L42 "rest")).

**Which digest of L6.** L6 itself is the 32-byte input, exactly as `chain.head()` gives it ([`userland/nonos_receipt/src/chain.rs:67`](../userland/nonos_receipt/src/chain.rs#L67 "head")). L6 covers the header and links 1 to 6, each with its head and body ([`userland/nonos_receipt/src/chain.rs:42`](../userland/nonos_receipt/src/chain.rs#L42 "step"), [`:34`](../userland/nonos_receipt/src/chain.rs#L34 "genesis")), so `Q` covers the program digest in link 3 and the trailer digest in link 5. Link 7 is not under L6, which is what lets the document be written after the head is fixed.

**Domain separation.** The machine document binds under `nonos.attest.bind.v4` ([`src/security/attest_doc/binding.rs:23`](../src/security/attest_doc/binding.rs#L23 "BIND_CONTEXT")) and hashes four inputs ([`:60`](../src/security/attest_doc/binding.rs#L60 "qualifying_data")). The publish binding has its own context string and two inputs. Machine B separates the two three times over, each by a check it makes itself: the context string (`Binding`), the PCR selection, eight PCRs against two (`Selection`), and the qualified name of the signer, which for a publish document must be the name of a restricted signing key of the owner hierarchy (row e of step 7 on the [verifier page](0003-publish-time-quote-verifier.md)); the machine key is a key of the endorsement hierarchy ([`src/security/tpm/ak/create.rs:28`](../src/security/tpm/ak/create.rs#L28 "TPM_RH_ENDORSEMENT")) and has another qualified name. On machine A the kernel adds a fourth: it never signs a publish binding with the machine key.

**Nonce and freshness.** There is no nonce from a verifier, and none is possible: machine B is not present when machine A publishes. The challenge is L6, as the receipt chain defines for link 7 (`abi/receipt_chain.md` section 3, lines 62 to 64). The quote therefore says that the statement was made once, not when; that is the rule the chain already states for every receipt (`abi/receipt_chain.md` section 6, lines 143 to 149). A random nonce chosen on machine A would add nothing machine B can check. What orders releases in time is outside the quote: the index serial, which must grow ([`userland/capsule_market/src/ingest/load/load_verified.rs:31-33`](../userland/capsule_market/src/ingest/load/load_verified.rs#L31-L33 "StaleSerial")), and the listing the developer key signs, which carries the publish time ([`userland/nonos_dev_listing/src/seal.rs:90`](../userland/nonos_dev_listing/src/seal.rs#L90 "published_at_ms")). The TPM clock in the quote is not compared by anyone.

## The key that signs (proposed)

**Where keys live today.** The machine attestation key is a primary of the endorsement hierarchy, derived by the TPM from its seed and a fixed template, kept as a transient handle and never stored ([`src/security/tpm/ak/create.rs:28`](../src/security/tpm/ak/create.rs#L28 "TPM_RH_ENDORSEMENT"), [`src/security/tpm/ak/template.rs:34`](../src/security/tpm/ak/template.rs#L34 "ak_template"), [`src/security/tpm/ak/load.rs:30`](../src/security/tpm/ak/load.rs#L30 "AK_HANDLE")). The kernel also derives primaries of the owner hierarchy, whose seed changes on `TPM2_Clear` ([`src/security/tpm/machine_key/consts.rs:30-34`](../src/security/tpm/machine_key/consts.rs#L30-L34 "TPM_RH_OWNER")), with the owner authorised by the empty password or, once sealed, by a policy session that allows `TPM2_CreatePrimary` alone ([`src/security/tpm/machine_key/primary.rs:45`](../src/security/tpm/machine_key/primary.rs#L45 "OwnerAuth"), [`:54`](../src/security/tpm/machine_key/primary.rs#L54 "owner_policy"), [`:76`](../src/security/tpm/machine_key/primary.rs#L76 "create_primary")).

**The publish key.** For each call the kernel asks the TPM for one primary of the owner hierarchy with this template:

| Template field | Value |
|---|---|
| type, name algorithm | ECC, SHA-256 |
| object attributes | `0x0005_0072`, the attributes of the machine key: fixed to the TPM and its parent, made by the TPM, restricted, signing ([`src/security/tpm/ak/attributes.rs:27`](../src/security/tpm/ak/attributes.rs#L27 "OBJECT_ATTRIBUTES")) |
| authPolicy | empty |
| parameters | no symmetric algorithm, ECDSA with SHA-256, NIST P-256, no KDF, as [`src/security/tpm/ak/template.rs:52-58`](../src/security/tpm/ak/template.rs#L52-L58 "TPM_ALG_ECDSA") |
| unique.x | 32 bytes: BLAKE3 `derive_key` with context `NONOS publish attestation key v1` over `app_key` |
| unique.y | empty |

By the TPM 2.0 library specification (part 1, primary key creation; part 3, `TPM2_CreatePrimary`), a primary is derived from the seed of its hierarchy and the whole template, the unique field included. The machine key rests on the same rule with an empty unique field ([`src/security/tpm/ak/template.rs:60-64`](../src/security/tpm/ak/template.rs#L60-L64 "unique")). So:

- the same TPM, owner seed and developer key give the same publish key on every boot, with nothing stored;
- another developer key gives an unrelated publish key, and a holder of both public points cannot tell that one TPM made them;
- `TPM2_Clear` ends every publish key of the machine, the lifetime the tree already gives keys of the owner hierarchy;
- the key is restricted. By the specification (part 3, `TPM2_Sign`) the TPM signs with such a key a structure it made itself, which begins with the generated magic, or a digest for which `TPM2_Hash` gave a ticket saying that the hashed bytes do not begin with that magic. So a holder of the handle can have caller-chosen bytes signed, as long as they do not look like a TPM structure. Two things close that here: the kernel sends `TPM2_Quote` and no `TPM2_Sign` on this handle and flushes it inside the call, and the verifier reads only a structure that begins with the magic ([`userland/nsh_attest/src/quote/attest.rs:30`](../userland/nsh_attest/src/quote/attest.rs#L30 "TPM_GENERATED")).

The kernel creates the key, quotes once, and flushes the handle ([`src/security/tpm/machine_key/flush.rs:25`](../src/security/tpm/machine_key/flush.rs#L25 "build_flush")) on every path, the path of a failed quote included. No handle, public point or context is kept in kernel memory after the call, and nothing is written to TPM NV or to disk.

**Who holds what.** The private half never leaves the TPM. The kernel holds a handle for the length of one call. The keyring holds the finished document, public bytes it does not read, and hands it to the Terminal only inside a receipt whose publish the person approved on the strip (the [steps on machine A](0003-publish-time-quote-document-operation.md#the-steps-on-machine-a-proposed)). No service holds a sealed blob for this design, because there is none: the key is derived, not wrapped.

The TPM statements above are from the specification, not from a line of this tree. The [plan](0003-publish-time-quote-plan.md) names the software TPM tests that hold each one.
