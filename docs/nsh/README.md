# nsh/1

nsh/1 is the remote shell protocol of NØNOS. A client checks that the host
is an attested NØNOS machine before it sends any credential. A user then
logs in with a role grant signed by a hybrid key.

## Files

| File | Covers | Implemented in |
|---|---|---|
| [nsh-v1.md](nsh-v1.md) | Roles, handshake order, the hybrid suite, versions. | `nsh_wire`, `nsh_crypto`, `nsh_client` |
| [nsh-v1-wire.md](nsh-v1-wire.md) | Encoding, names, framing, stage caps, hellos, transcript, constants. | `userland/nsh_wire`, `userland/nsh_crypto` |
| [nsh-v1-wire-keys.md](nsh-v1-wire-keys.md) | Keys, labels, sealed frames and their limits. | `userland/nsh_crypto` |
| [nsh-v1-wire-handshake.md](nsh-v1-wire-handshake.md) | `HOST_PROOF`, `USER_AUTH`, `AUTH_OK`, `AUTH_REFUSED`, `ABORT`. | `userland/nsh_wire`, `userland/nsh_client` |
| [nsh-v1-wire-pace.md](nsh-v1-wire-pace.md) | Version 3: session frames padded to fixed buckets, `KEEPALIVE`, the client and server pacing, what an observer still learns. | `userland/nsh_wire`, `userland/nsh_client`, `userland/nsh_server` |
| [nsh-v1-wire-session.md](nsh-v1-wire-session.md) | Session frames, what each side may receive in each phase, the ending order, reason codes. | `userland/nsh_wire`, `userland/nsh_client` |
| [nsh-v1-attest.md](nsh-v1-attest.md) | The client check of a host, steps 1 to 8, the challenge. | `userland/nsh_attest`, `userland/nsh_client` |
| [nsh-v1-attest-boot.md](nsh-v1-attest-boot.md) | Step 5: the boot chain, PCR rules. | `userland/nsh_attest` |
| [nsh-v1-enrol.md](nsh-v1-enrol.md) | `nsh-enrol/1`, the client policy, the client split of the steps, enrolment. | `userland/nsh_client`, `tools/nsh-enrol` |
| [nsh-v1-client-policy.md](nsh-v1-client-policy.md) | `nsh-client-policy/1`: the signed client policy file, its layout and the order of its checks. | `userland/nsh_attest` |
| [nsh-v1-trust-modes.md](nsh-v1-trust-modes.md) | What each hosting mode (bare metal, virtual TPM, no TPM, confidential VM) protects against the provider, and what it does not. | |
| [nsh-v1-cvm.md](nsh-v1-cvm.md) | Confidential VMs: the SEV-SNP report, the VCEK and VLEK, the pinned AMD keys, the checks and their refusals. | `userland/nsh_cvm` |
| [nsh-v1-cvm-tdx.md](nsh-v1-cvm-tdx.md) | Intel TDX: the quote, the quoting enclave, the PCK chain to the pinned Intel root, the checks and their refusals. | `userland/nsh_cvm` |
| [nsh-v1-cvm-guest.md](nsh-v1-cvm-guest.md) | What a NØNOS kernel needs to be an SEV-SNP or TDX guest, what exists in the tree, and what does not. | `src/memory/encryption`, `userland/nsh_cvm` |
| [nsh-v1-ek.md](nsh-v1-ek.md) | Enrolment: the EK certificate to pinned TPM vendor roots, and MakeCredential so a machine proves its AK lives in that TPM. | `userland/nsh_ek` |
| [nsh-lane.md](nsh-lane.md) | The nsh lane: vault and the client on a sealed bridge, its seal checks, and what nsh must say of an honest and a tampered vault. | `tools/nonos_nsh_lane` |
| [nonosatt-v6.md](nonosatt-v6.md) | The `NONOSATT` version 6 attestation document and the 45-byte registry entry. | `src/security/attest_doc`, `src/security/attest_registry`, `userland/nsh_attest` |
| [nsh-v1-roles.md](nsh-v1-roles.md) | Index of the roles pages below. | `userland/nsh_roles` |
| [nsh-v1-roles-formats.md](nsh-v1-roles-formats.md) | `nsh-grant/1`, approvals, `nsh-policy/1`, `nsh-revoke/1`. | `userland/nsh_wire` (grant), `userland/nsh_roles` |
| [nsh-v1-roles-caps.md](nsh-v1-roles-caps.md) | Kernel capability names, forbidden capabilities, shipped roles. | `userland/nsh_roles` |
| [nsh-v1-roles-checks.md](nsh-v1-roles-checks.md) | Login and escalation checks, in order, and their refusals. | `userland/nsh_roles` |
| [nsh-v1-record.md](nsh-v1-record.md) | Index of the record pages below. | `userland/nsh_wire` (record), `userland/nsh_client` (checker) |
| [nsh-v1-record-format.md](nsh-v1-record-format.md) | `nsh-record/1`: the header and the entries. | `userland/nsh_wire` (record) |
| [nsh-v1-record-footer.md](nsh-v1-record-footer.md) | `BOX` entries and the footer. | `userland/nsh_wire` (record) |
| [nsh-v1-record-chain.md](nsh-v1-record-chain.md) | The chain over the entries and `nsh-ckpt/1`. | `userland/nsh_client` (checker) |
| [nsh-v1-record-check.md](nsh-v1-record-check.md) | Checking a record offline. | `userland/nsh_client` (checker) |
| [nsh-v1-record-keep.md](nsh-v1-record-keep.md) | Keeping records on a host. | `userland/nsh_record_store` |
| [nsh-v1-refusals.md](nsh-v1-refusals.md) | Every refusal by side, its reason code, what is logged and what is told. | `userland/nsh_client`, `userland/nsh_attest`, `userland/nsh_roles`, `userland/nsh_server`, `userland/nsh_wire` |
| [nsh-server-runbook.md](nsh-server-runbook.md) | The `server` profile: where the host keys live, the seal, the first boot of a machine, its enrolment and records, what the client says. | `userland/capsule_nsh_attest`, `userland/capsule_nsh_front`, `userland/nsh_front_wire` |

## Crates

| Crate | Part |
|---|---|
| `userland/nsh_wire` | Byte layouts and parsers: frames, stage caps, hellos, `HOST_PROOF`, `nsh-enrol/1`, `nsh-grant/1`, session bodies, reason codes, `nsh-record/1`. `no_std`, no allocation. |
| `userland/nsh_crypto` | X-Wing exchange, transcript chain, key schedule, labelled digests, attestation challenge, sealed frames. |
| `userland/nsh_client` | The client state machine, the host check, the enrolment check, the offline record checker, `nsh-ckpt/1`, the `nsh-verify-record` tool. |
| `userland/nsh_attest` | The `NONOSATT` version 6 checker: steps 1 to 7. |
| `userland/nsh_cvm` | The check of the hardware report of a confidential VM: SEV-SNP reports with VCEK and VLEK certificates under the pinned AMD keys, and TDX quotes with PCK chains under the pinned Intel root. `no_std`. |
| `userland/nsh_roles` | `nsh-policy/1`, `nsh-revoke/1`, the shipped roles, the server login and escalation checks. |
| `userland/nsh_server` | The host state machine: the hellos, `HOST_PROOF` over the document of the kernel, the login through `nsh_roles`, the session, escalations, and the record it writes, checkpoints and signs. |
| `src/security/attest_doc` | The kernel `NONOSATT` version 6 encoder and the quote binding. |
| `src/security/attest_registry` | The capsule registry, its 45-byte entry and its root. |
| `tools/nsh-enrol` | the enrolment tool of the fleet operator. |

Proofs are in `userland/nsh_wire_proofs`, `userland/nsh_crypto_proofs`,
`userland/nsh_client_proofs`, `userland/nsh_attest_proofs`,
`userland/nsh_roles_proofs`, `userland/nsh_cvm_proofs`, which runs on
reports recorded on real EPYC machines, and `userland/nsh_server_proofs`, which runs
the server against the client in memory and over TCP. Known-answer vectors are in
`userland/nsh_crypto_proofs/vectors/`.
