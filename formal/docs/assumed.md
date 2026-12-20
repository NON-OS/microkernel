# Formal model: assumptions, the map to the code and gaps

What the model takes on trust, how it is tied to the Rust code, and what it does not cover.

## What is assumed

[`scripts/check_axioms.sh`](../scripts/check_axioms.sh) prints the axiom closure of each headline theorem.
Every one is `[propext, Quot.sound]`, two of the three standard axioms of Lean.
The model declares no axiom and contains no `sorry`; the script fails CI on
either.

The model computes no cryptography. Each of these is a field of `Platform`,
so every theorem holds whatever it is:

| Parameter | Stands for | What the theorems do not say |
|---|---|---|
| `sigVerify` | `crypto::asymmetric::alg_id::verify` | that a signature cannot be forged; the theorems say the check ran and passed |
| `keyRevoked` | `NonosTrustAnchorPolicy::publisher_key_id_revoked` | that the revocation list is current |
| `imageCeiling` | `image_ceiling::ceiling()` | which ceiling the image bakes |
| `profileKeep` | `profile_gate::caps` (Network on air-gapped profiles, Debug for secret holders) | which bits a profile clears |
| `launcher` | `caller_launches()` | who the registry lists as a launcher |

`Request.structural` and `Request.attested` are booleans the model takes as
given: manifest decode, ID certificate verification (trust anchor
signatures, validity window), certificate binding, namespace, payload hash,
target triple and endpoint drift; and the STARK attestation gate of the tier.
Their correctness is covered elsewhere (`verification/lean` Spawn,
Stark.Attest; `userland/stark_proofs`), not here.

## How the model maps to the code

| Model | Rust |
|---|---|
| `Caps`, `has`, `excess`, `Within` | `u64` capability words; `Capability::bit` (`src/capabilities/types/defs.rs`); `a & !b == 0` |
| `Data.capabilityBits` | `capability_table!` in `src/capabilities/types/defs.rs` (generated) |
| `Data.abiSyscalls`, `Data.sys*` | `SyscallNumber` (`src/syscall/numbers/defs.rs`), `abi::REGISTRY` (generated) |
| `Data.capTable`, `Req`, `lookupReq`, `capTableAllows` | `cap_table::is_allowed` and its groups (`src/syscall/contract/cap_table/*.rs`), the `can_*` checks (`src/syscall/caps/checks/*.rs`, `src/capabilities/token/types/authority_*.rs`) (generated) |
| `Data.requiredSignatures`, `requiredAlgs` | `NONOS_PRODUCTION_POLICY` (`src/security/nonos_id_cert/policy.rs`) (generated) |
| `admission` | `capsule_spawn::runner::preflight::run`: `verify_with_publisher` (`src/security/capsule_manifest/verify/mod.rs`), then `image_ceiling::gate`, then the attestation gate |
| `withinCeiling`, `grantWithinManifest`, `installCaps` | `caps_bits.rs` in `src/security/capsule_manifest/verify/` |
| `sigOk`, `sigsOk` | `verify/dispatch.rs::run`, once per policy algorithm |
| `Capsule.fresh`, `Step.spawn` | `install::finish`: `install_caps` then `proc_caps::install_spawn` before `add_to_run_queue` |
| `Capsule.grant`, `Effect.capGrant`, `GrantRule.targetEnvelope` | `sys_cap_grant` (`src/syscall/microkernel/capability/handlers.rs`), decision `grant_rule::grant_decision`, effect `process::caps::grant` |
| `Capsule.envelope`, `envelopeOf` | `pcb.caps_envelope`, recorded once by `process::caps_envelope::record` from `install_caps`: `profile_gate::caps((required \| optional) & ceiling) \| installed` |
| `Capsule.revoke`, `Effect.capRevoke`, `Step.quarantine` | `sys_cap_revoke` / `grant_rule::may_revoke`, `process::caps::revoke`; `process::core::isolation` |
| `Token`, `tokenOk` | `CapabilityToken` minted by `process::caps::new_token`; `resolver::check_asid_binding`, `check_revocation_epoch` |
| `gate`, `Step.call`, `Step.deny`, `Step.denyKill` | `syscall::entry::handle_syscall` → `contract::dispatch` → `resolver::resolve` → `handle_syscall_dispatch`; a refused native capsule is killed, a Linux-personality process gets EPERM |
| `Token.list`, `derive`, `allowed`, `mint` | its `src/syscall/contract/allowlist`: `derive.rs` (`derive`, `for_token`, both launcher answers per registry slot from `cap_table::is_allowed`), `decide.rs` (`allowed(list, nr, caller_launches)`, `decide`), `set.rs` (`Allowlist`); derived at every `install_token` |
| `Perm.wx` | `PagePermissions::is_wx_violation`; `ProtectionFlags::is_wx_violation` (`src/process/address_space/protection.rs`) |
| `Step.load`, `Effect.mmap`, `Step.protect` | `map_page`, `map_page_in_asid`, `update_page_flags` (`src/memory/paging/manager/`), ELF `load_segment/validate.rs`, `AddressSpace::map_page` (`src/process/address_space/ops.rs`) |
| `Effect.munmap` | MkMunmap |
| `Effect.ipcSend` | `IpcMessage` (`src/ipc/nonos_channel/message.rs`): bytes only |
| `Surface`, `Effect.surface*` | `src/kernel_core/surface_registry`: `share_surface`, `permit`, `rights::may_attach`, `attach_surface` (views `user_rw`/`user_ro`), `owner_releases`, `rights_rule::revoke_pid` |
| `State.teardown` | `process::exit::teardown` |

### Runtime checks on the real code

`userland/kernel_proofs/src/formal_model/` includes the Rust each invariant
abstracts and checks the predicate the theorem states. Run with
`cd userland/kernel_proofs && cargo +nightly-2026-01-16 test formal_model`.

| Invariant | Test | Real code exercised |
|---|---|---|
| Syscall gate (allowlist) | `allowlist_tests::the_shipped_allowlist_is_the_model_list`: the bitmaps `allowlist::for_token` derives, read through `allowed` and `decide`, give the answer of the generated table (`Formal.derive`) for every registry slot and both launcher answers on 338 capability words; a number with no slot is refused by both | `syscall/contract/allowlist/derive.rs`, `decide.rs`, `set.rs` |
| Syscall gate | `gate_tests::the_model_gate_is_the_kernel_gate`: the generated table, evaluated on several hundred permission words, agrees with `is_allowed` and `is_allowed_as_shell` on all 193 registered syscalls for both launcher values; `generated_capability_bits_match_the_enum`, `generated_abi_list_matches_the_registry` | `cap_table::is_allowed`, `Capability`, `abi::REGISTRY` |
| Admission soundness | `admission_tests`: every 3-bit admission (98,304 cases) and 20,000 full words | `within_ceiling`, `grant_within_manifest`, `install_caps`, `image_ceiling::gate` |
| Capability monotonicity | `capability_tests`: `grant_decision` equals the grant precondition of the model; a grant outside the manifest of the target is refused, inside is allowed; a caller lacking the bit or Admin is refused; a missing caller or target is refused; nothing is grantable to a process without an envelope; the installed word lies inside the envelope; the old `AdminGrant` trace is refused | `grant_rule::grant_decision`, `may_grant`, `within_envelope`, `may_revoke`, `install_caps` |
| W^X | `wx_tests`: all 65,536 permission words: `is_wx_violation` is `Perm.wx`, and an accepted permission never encodes a W+X leaf; surface views are NX; `AddressSpace::map_page` rule refuses exactly W+X, passes W-only and X-only, and no accepted request encodes a W+X leaf | `PagePermissions::is_wx_violation`, `to_pte_flags`, `ProtectionFlags::is_wx_violation`, `ProtectionFlags::to_pte_flags`, `pte_flags` |
| Isolation | `isolation_tests`: random sequences of the real share and rights operations against a ghost record of consent; teardown and release drop rights | `share/rule.rs` `Shares`, `rights_rule.rs`, `rights_attach.rs` |

Drift is caught twice: `gen_tables.py --check` fails when the Rust changes
and the generated files do not, and `the_model_gate_is_the_kernel_gate`
fails when the committed table disagrees with the running one. Changing one
arm of `cap_table/mk_trust.rs` trips both.

### Proofs on the extracted code

Two parts of the gate are proved equal to the model on the code rustc
compiles, translated by Charon and Aeneas, in `verification/extraction/lean`:

| Theorem | States | Code |
|---|---|---|
| `NonosExtraction.CapTable.is_allowed_is_the_model` | for every syscall, launcher answer and process token, the extracted `cap_table::is_allowed` returns `capTableAllows (word ps) l (tag n)`; one row per syscall, written by `tools/extraction/cap_table_rows.py` | `src/syscall/contract/cap_table`, the token `grants` and `is_valid`, every `can_*` check |
| `NonosExtraction.CapTable.bit_is_two_pow` | `Capability::bit c` is `2 ^ idx c` for all 41 capabilities, so `word` is the word of the kernel | `capability_table!` |
| `NonosExtraction.Allowlist.set_spec`, `plain_spec`, `launcher_spec`, `empty_permits_nothing`, `allowed_refuses_unregistered`, `allowed_reads_its_slot` | the bitmap reads bit `s % 64` of word `s / 64`, `set` raises exactly the asked bit, `EMPTY` permits nothing, `allowed` refuses a number with no slot and otherwise reads the map the standing selects of the caller; for any registry count up to 192 and any slot lookup | `src/syscall/contract/allowlist/{set,decide}.rs` |

The library calls these reach (`Option::or_else`, `Option::is_none_or`,
`Iterator::all`, `Vec::is_empty`, `usize::div_ceil`) are defined in the
crates' `FunsExternal.lean` by their documented behaviour, not assumed. The kernel clock and the registry index are Lean `opaque`
constants, which add no axiom; every theorem holds whatever they are. The
tests above run the code on the host and check the parts not extracted,
such as `derive` loop and the token MAC check.

## Gaps

What the model does not cover is listed in
[depth/limits.md](../depth/limits.md), so no theorem is read as more than it
says.
