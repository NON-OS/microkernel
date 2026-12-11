# Rollback protection

NONOS keeps an older signed kernel, an older bootloader tree and a certificate from an older [trust anchor](../overview/glossary-stark-proof.md#trust-anchor) from coming back, each by holding a signed number to a floor that NONOS itself never lowers.

## What holds each floor

| What could come back | The number | Where the floor is kept | Who compares |
|---|---|---|---|
| an older signed kernel | the kernel [rollback index](../overview/glossary-rollback-index.md#rollback-index), signed into the image | a [TPM](../overview/glossary-stark-proof.md#tpm) NV counter and its base, raised to the floor shadow of the data volume | the loader, before the jump |
| an older bootloader tree | the epoch in the [boot-root record](../overview/glossary-boot-root-record.md#boot-root-record) | the same TPM NV pair | the kernel, at boot |
| a certificate from an older trust anchor | the certificate trust-anchor epoch | the trust-anchor policy compiled into the kernel | the kernel, at every [capsule](../overview/glossary-boot-root-record.md#capsule) spawn |

## The kernel rollback index

The [rollback index](../overview/glossary-rollback-index.md#rollback-index) is signed: `signed_message` puts it after the BLAKE3 hash of the kernel, so it cannot change without breaking both signatures (`nonos-bootloader/tools/sign-kernel/src/message.rs:17-22`). A copy sits in the image footer at offset 56 as `rollback_index` (`nonos-bootloader/tools/embed-trailer/src/footer/create.rs:42-43`). `check_rollback` gates on that field and not on the footer `image_version`, because the image version is not signed and a replayed kernel could carry any value there (`nonos-bootloader/src/boot/crypto/rollback/check.rs:23-38`).

The number comes from `rollback_index` in `nonos.toml`, 1 by default; the comment there says to raise it only for a security release (`nonos.toml:27-29`). The flake refuses a `rollback_index` below 1 (`tools/nix/config.nix:162`). The make rules use `NONOS_ROLLBACK_INDEX`, also 1 by default (`mk/00-config.mk:133-137`), and sign the kernel again when it changes, through `NONOS_ROLLBACK_STAMP` (`mk/00-config.mk:139-141`). `sign-kernel` run by hand defaults its `rollback_index` to 0 (`nonos-bootloader/tools/sign-kernel/src/args.rs:45-46`).

## Where the floor lives

The [rollback floor](../overview/glossary-peer-list.md#rollback-floor) is kept in TPM NV, and it is not the counter itself. It is how far the counter at `0x01000022` has risen above a base at `0x01000023`, the value of the counter when the floor of this machine began, as `ROLLBACK_INDEX` and `BASE_INDEX` say (`src/security/tpm/boot_reads/floor.rs:37-38`). A TPM starts every new counter above the highest value any counter on it has held, even after `TPM2_Clear`, so a counter alone would start high on a used TPM; the base makes the floor start at 0, as `a_tpm_whose_counters_counted_starts_the_floor_at_zero_through_a_clear` shows against swtpm (`userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs:151`).

The pair is written only under a policy the release approved for the loader PCR 4, and the loader uses an index only when its public area is the definition of the loader. How that works, the migration from the old pair at `0x01000020` and `0x01000021`, and the release steps it needs are on [Rollback floor authorisation](rollback-floor-authorisation.md) (NKA-2026-006).

The kernel only reads the pair, each index with `TPM2_NV_Read` under an empty password, eight bytes from offset 0, in `read` (`src/security/tpm/boot_reads/floor.rs:44`). `rollback_floor` returns 0 for a counter never incremented, and an error for a counter without its base or a base above its counter (`src/security/tpm/boot_reads/floor.rs:66`).

Beside the TPM floor the data volume keeps a floor shadow, the highest index this installation accepted, in plain text in its key header. The kernel raises it after each boot, and the loader reads it back. A TPM clear deletes the pair and starts its floor again at 0; the shadow keeps an older kernel out after one.

The tests that pin this:

- `nonos-bootloader/boot_proofs`, on the host: the pair definition and authPolicy (`floor_pair_tests.rs`), the shadow place and format (`floor_shadow_tests.rs`), and the rule that combines the two floors for each profile (`floor_rule_tests.rs`).
- `userland/tpm_enroll_proofs`, against swtpm with the code of the loader: `floor_tests.rs`, `floor_authorisation_tests.rs`, `floor_shadow_tests.rs` and `owner_state_tests.rs` under `src/security/tpm/live/`. The check of the flake fails when a live TPM test is skipped (`needsTpm`, `tools/nix/checks.nix:32-34`).

## How the loader uses it

```mermaid
stateDiagram-v2
    [*] --> read_floor
    read_floor --> Held
    read_floor --> ShadowOnly
    read_floor --> Refuse
    read_floor --> Unprotected
    Held --> fatal_reset: index below the floor
    Held --> commit_floor: index at or above the floor
    ShadowOnly --> fatal_reset: index below the shadow
    ShadowOnly --> commit_floor: index at or above the shadow
    Refuse --> fatal_reset
    Unprotected --> commit_floor
    commit_floor --> [*]
```

`check_rollback` runs inside `run_crypto_verification`, right after `verify_signature` (`nonos-bootloader/src/boot/crypto/run.rs:30-46`). `enforce_floor` reads the TPM floor under the release policy, reads the shadow, logs `tpm floor .. shadow .. index ..`, and asks `floor_rule` what to do (`nonos-bootloader/src/boot/crypto/rollback/floor.rs:30-34`):

- `Held` means the TPM floor was read; the floor is the larger of it and the shadow. A kernel whose index is below it stops the boot through `fatal_reset` in every mode that requires signatures, with `Rollback: floor N above image index M` on screen and `[FATAL] rollback index below the floor` (`nonos-bootloader/src/boot/crypto/rollback/floor.rs:66-76`). Development, which requires no signature, boots it anyway.
- `ShadowOnly` means no TPM floor on a mode that allows that, and a shadow on the disk: the image is held to the shadow, and the panel shows `No TPM floor: rollback held by the record of the disk alone` (`nonos-bootloader/src/boot/crypto/rollback/floor.rs:36-42`).
- `Refuse` means no TPM floor on a mode that requires a TPM, and the boot stops through `fatal_reset` with `<mode> needs a TPM: its rollback floor keeps an older signed kernel from booting` on screen and `[FATAL] profile requires a TPM rollback floor` (`nonos-bootloader/src/boot/crypto/rollback/floor.rs:43-54`).
- `Unprotected` means no TPM floor and no shadow on any other mode: the boot goes on, the log says an older signed kernel would boot, and the panel shows `No TPM: rollback protection is off` (`nonos-bootloader/src/boot/crypto/rollback/floor.rs:55-61`).

`requires_tpm` is true for Hardened and for `NetworkIsolated`, the mode the menu calls Air-Gapped (`nonos-bootloader/src/menu/types/mode.rs:56-59`, `nonos-bootloader/src/menu/types/mode.rs:31-39`). The boot proofs hold that mapping for all six modes (`without_a_tpm_floor_hardened_and_air_gapped_refuse_and_the_rest_take_the_shadow`, `nonos-bootloader/boot_proofs/src/floor_rule_tests.rs:42`).

After the kernel is admitted, `run_verified_boot` calls `commit_rollback` (`nonos-bootloader/src/entry/pipeline.rs:42`). `commit_rollback` asks `commit_floor` to raise the floor to the index of the kernel under the release policy, and hands the index to the kernel for the shadow (`nonos-bootloader/src/boot/crypto/rollback/commit.rs:28-57`). When the raise fails, `raise_failed` stops the boot on Hardened and Air-Gapped with `Rollback floor could not be raised to index N` on screen and `[FATAL] tpm rollback floor not raised`, and elsewhere, when a TPM is present, warns `Rollback floor not raised: an older kernel may still boot` (`nonos-bootloader/src/boot/crypto/rollback/raise.rs:33-48`).

So once a kernel at index N has booted on a machine with a TPM and the raise succeeded, its floor is at least N, and any kernel signed with a lower index stops at `check_rollback` there, in every mode but Development. Raising the index for a release retires every older kernel on each machine where the new one boots and raises the floor.

## The boot-root record epoch

The kernel holds the bootloader to the same floor. The [boot-root record](../overview/glossary-boot-root-record.md#boot-root-record), `boot_root.approval`, carries an epoch, the rollback index of the release, signed together with the root of the bootloader tree (`nonos-boot-measure/src/record/mod.rs:17-28`). `check` verifies the signature first and then refuses an epoch below the floor as `Stale` (`nonos-boot-measure/src/record/check.rs:39-52`). A refused record is `BootError::Record`, logged as 200 plus the code of the record, so a `Stale` record logs code 204 (`nonos-boot-measure/src/gate/error.rs:42-55`, `nonos-boot-measure/src/record/error.rs:30-38`).

The make target `nonos-mk-boot-root-record` uses the committed record when it names this build loader root and stops when it names another; with no committed record it signs a scratch one at `NONOS_ROLLBACK_INDEX` with a scratch policy key, and stops when there is no such key (`mk/20-build.mk:1320-1339`). The [seal](../overview/glossary-rollback-index.md#seal) signs a new record at the rollback index of the profile in `records` only when the committed one does not already name the new loader root (`tools/nonos_seal/chain.py:77-87`). Only the measured path has a floor: when the loader brought no log, or the kernel cannot read [PCR](../overview/glossary-linux-personality.md#pcr) 4 or the floor, it falls back to `self_reported`, which checks the record against a floor of 0 (`nonos-boot-measure/src/gate/verdict.rs:60-75`). The full check is on [Measured boot and the TPM](measured-boot-and-tpm.md).

## Certificate epochs

Every [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate) names the trust-anchor epoch it was issued under, and the certificate check refuses one below the epoch of the policy as `EpochStale` (`src/security/nonos_id_cert/verify/checks.rs:31-33`). Raising the epoch of the policy and rebuilding the kernel retires every certificate issued under the old one. The build uses `NONOS_TRUST_ANCHOR_EPOCH` 1 (`mk/20-build.mk:218`).

## Attestation epochs

The STARK contexts carry an epoch too. `POLICY_EPOCH`, for capsules, is 1 in the kernel and the enroll tool (`src/security/capsule_attest/layout.rs:20-21`, `nonos-stark-enroll/src/context.rs:19-20`). `BOOT_EPOCH`, for the kernel and the loader, is 1 in the boot-measure crate and the enroll tool (`nonos-boot-measure/src/gate/membership.rs:23-24`). Today the epoch in a context separates nothing. What retires old trailers is the root: `emit` draws a fresh pad seed for every enrollment, so each enrollment gives a new root even for the same slots, and a trailer from an earlier one does not fold to it (`nonos-stark-enroll/src/commands.rs:24-34`). See [STARK attestation](stark-attestation.md).

## Without a TPM

- The loader reads no TPM floor. Hardened and Air-Gapped refuse to boot; every other mode is held to the floor shadow of the data volume when the disk has one, and otherwise boots with rollback protection off, and says which on the panel.
- No TPM floor is raised after admission, and `raise_failed` stays silent because `tpm_present` is false (`nonos-bootloader/src/boot/crypto/rollback/raise.rs:42-47`). The kernel still raises the shadow.
- The kernel check of the loader takes the self-reported path and holds the boot-root record to a floor of 0.

## Limits

- Until the owner and lockout authorisations are sealed, any program that can send TPM commands can delete the protected pair under the empty owner password, and the TPM floor starts again at 0; the shadow then holds the floor. Whoever clears the TPM and also rewrites the shadow on the disk starts the floor at 0. The pair takes no write without the approval of the release for the loader PCR 4, so until a release ships `floor.approval` for a machine, the floor cannot be started or raised there. See [Rollback floor authorisation](rollback-floor-authorisation.md).
- The footer `image_version` is always 1, and `check_rollback` and `commit_rollback` do not read it.
- `check_rollback` returns without comparing anything when `has_production_footer` refuses the image or its footer does not parse, and `commit_rollback` then raises nothing; in a mode that requires signatures a footer that does not parse stops the boot at `commit_rollback` (`nonos-bootloader/src/boot/crypto/rollback/check.rs:23-30`, `nonos-bootloader/src/boot/crypto/rollback/commit.rs:26-39`). What `has_production_footer` accepts is decided in the verification module of the loader and is not covered here.
- A comment beside `NONOS_ROLLBACK_INDEX` says the loader rejects index 0 as unset (`mk/00-config.mk:133-136`). That check would sit in the verification module of the loader and is not confirmed here.
- Raising the index is a release decision; nothing in the build raises it.

## See also

- [Boot chain and signatures](boot-chain-and-signatures.md)
- [Measured boot and the TPM](measured-boot-and-tpm.md)
- [STARK attestation](stark-attestation.md)
- [Boot modes](../install/boot-modes.md)
- [Updating](../install/update.md)
- [The seal](../build/seal.md)
