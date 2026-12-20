# nsh_ek_proofs

`nsh_ek_proofs` holds [nsh_ek](../nsh_ek/README.md) to real vendor certificates: the pinned TPM vendor roots and genuine Infineon manufacturing CAs under them, an EK certificate checked against its own EK public area, MakeCredential refusing what it cannot make, and the KDFs against values computed independently ([`lib.rs:17`](src/lib.rs#L17 "vectors")). Sources are listed in `vectors/SOURCES.md`. That a TPM recovers what MakeCredential makes is shown against the kernel and a software TPM in `tpm_enroll_proofs` (`Cargo.toml`).

## What it proves

| Test | Property | Cite |
|---|---|---|
| `each_pinned_root_signs_itself` | the pinned roots are well formed and self-signed | [`chain.rs:31`](src/tests/chain.rs#L31 "each_pinned_root_signs_itself") |
| `genuine_infineon_manufacturing_cas_chain_to_their_roots_alone` | each Infineon CA chains to its own root and no other | [`chain.rs:39`](src/tests/chain.rs#L39 "genuine_infineon_manufacturing_cas_chain_to_their_roots_alone") |
| `an_ek_certificate_passes_for_its_own_ek_through_a_root_held` | an EK certificate passes only for its own EK | [`chain.rs:50`](src/tests/chain.rs#L50 "an_ek_certificate_passes_for_its_own_ek_through_a_root_held") |
| `the_ek_area_is_exactly_an_l1_or_l2_template` | only template L-1 or L-2 | [`chain.rs:69`](src/tests/chain.rs#L69 "the_ek_area_is_exactly_an_l1_or_l2_template") |
| `the_kdfs_give_the_independent_values` | KDFa and KDFe equal values computed from TPM 2.0 Part 1, 11.4.10 | [`make.rs:35`](src/tests/make.rs#L35 "the_kdfs_give_the_independent_values") |
| `a_credential_is_shaped_as_activate_credential_takes_it`, `what_cannot_be_made_is_refused` | credential shape and refusals | [`userland/nsh_ek_proofs/src/tests/make.rs:58`](src/tests/make.rs#L58 "a_credential_is_shaped_as_activate_credential_takes_it") |
| `juror.rs`, 4 tests | a juror votes not genuine only on a bad certificate, a wrong answer or silence at the end of the window; an unreachable machine is retried | [`juror.rs:17`](src/tests/juror.rs#L17 "juror") |
| `juror_evidence.rs`, 2 tests | the AK name equals the independent value; bad evidence is a vote before any credential | [`juror_evidence.rs:24`](src/tests/juror_evidence.rs#L24 "the_ak_name_is_the_independent_value") |

## Run it

```
cargo test --manifest-path userland/nsh_ek_proofs/Cargo.toml
```

Run here on 2026-12-14: 13 tests passed, 0 failed.

## Limits

- Real certificates are Infineon and a software TPM; no AMD fTPM certificate is among the vectors (`vectors/`).
- No TPM runs here; recovery by a TPM is `tpm_enroll_proofs` (not run here).
