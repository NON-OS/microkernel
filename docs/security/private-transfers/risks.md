# Private transfers: risks

[Private NOX transfers](../private-transfers.md) · every risk that remains,
numbered, with what bounds it.

| Id | Risk | Bound or mitigation |
|---|---|---|
| S-1 | The transfer proof or its verifier is unsound, and a false transfer settles | NON-OS/STARKs' bound of at least 100 provable bits per layer; audits (E-10); the pool cannot detect it |
| S-2 | The AIR differs from the relation on the [notes](notes.md) page | differential vectors between the Rust relation, the AIR and `tests/shield_record.py` |
| P-1 | The transfer proof is not zero knowledge | NON-OS/STARKs' format 8 salts every Merkle leaf (2e2563f); its zero-knowledge argument is NON-OS/STARKs' to show |
| P-2 | The account of a sender or network address links its transfers ([privacy](privacy.md)) | Tor or Nym; any account may send; a self-sender is told what it reveals |
| P-3 | Timing and amounts link a deposit to a withdrawal | wallet delays, rounding, split withdrawals |
| P-4 | Two proof attempts of one transfer both reach the public mempool | the seal key is taken over the whole header, so equal keys mean equal outputs and an identical seal: an observer learns only that the two are the same record, never a keystream XOR (`test_a_seal_key_repeats_only_with_its_plaintext`) |
| G-1 | The single-transfer total exceeds 600,000 gas | holds only with proof and record together under about 14.4 KB and a verifier of about 250,000 ([gas](gas.md)); NON-OS/STARKs measures 52 to 78 KB today and puts the floor at 25 to 30 KB, which the calldata floor alone prices at 1.1 to 1.3M gas |
| G-2 | A fork reprices gas past the payout bounds | the bounds' margin; a refused payout is credited, not lost |
| L-1 | Racing senders make transfers revert as stale on a busy pool | the stale check runs first and is cheap; the wallet re-proves against the new root |
| L-2 | A root leaves the window before the proof lands | 8,191 transfers of window, visible before proving; re-prove |
| D-1 | The deployer points the pool at a verifier other than NON-OS/STARKs' build | the code hash is fixed at deployment and readable; compare it with the reproducible build before using the pool |
| D-2 | A bug cannot be patched | audits; a new pool otherwise ([no admin](admin.md)) |
| C-1 | The tree fills (2^30 transfers) | a new pool |
