# Rollback protection

NONOS keeps an older signed kernel, an older bootloader tree and a certificate from an older [trust anchor](../overview/glossary-stark-proof.md#trust-anchor) from coming back, each by holding a signed number to a floor that NONOS itself never lowers.

## What holds each floor

| What could come back | The number | Where the floor is kept | Who compares |
|---|---|---|---|
| an older signed kernel | the kernel [rollback index](../overview/glossary-rollback-index.md#rollback-index), signed into the image | a [TPM](../overview/glossary-stark-proof.md#tpm) NV counter and its base, raised to the data volume floor shadow | the loader, before the jump |
| an older bootloader tree | the epoch in the [boot-root record](../overview/glossary-boot-root-record.md#boot-root-record) | the same TPM NV pair | the kernel, at boot |
| a certificate from an older trust anchor | the certificate trust-anchor epoch | the trust-anchor policy compiled into the kernel | the kernel, at every [capsule](../overview/glossary-boot-root-record.md#capsule) spawn |

## The kernel rollback index

The [rollback index](../overview/glossary-rollback-index.md#rollback-index) is signed: `signed_message` puts it after the kernel BLAKE3 hash, so it cannot change without breaking both signatures ([`nonos-bootloader/tools/sign-kernel/src/message.rs:17-22`](../../nonos-bootloader/tools/sign-kernel/src/message.rs#L17-L22 "signed_message")). A copy sits in the image footer at offset 56 as `rollback_index` ([`nonos-bootloader/tools/embed-trailer/src/footer/create.rs:43-44`](../../nonos-bootloader/tools/embed-trailer/src/footer/create.rs#L43-L44 "rollback_index")). `check_rollback` gates on that field and not on the `image_version` of the footer, because the image version is not signed and a replayed kernel could carry any value there ([`nonos-bootloader/src/boot/crypto/rollback/check.rs:48-54`](../../nonos-bootloader/src/boot/crypto/rollback/check.rs#L48-L54 "image_version")).

The number comes from `rollback_index` in `nonos.toml`, 1 by default; the comment there says to raise it only for a security release (`nonos.toml:27-29`). The flake refuses a `rollback_index` below 1 ([`tools/nix/config.nix:250`](../../tools/nix/config.nix#L250 "rollback_index")). The make rules use `NONOS_ROLLBACK_INDEX`, also 1 by default ([`mk/00-config.mk:154-158`](../../mk/00-config.mk#L154-L158 "NONOS_ROLLBACK_INDEX")), and sign the kernel again when it changes, through `NONOS_ROLLBACK_STAMP` ([`mk/00-config.mk:158-160`](../../mk/00-config.mk#L158-L160 "NONOS_ROLLBACK_STAMP")). `sign-kernel` run by hand defaults its `rollback_index` to 0 ([`nonos-bootloader/tools/sign-kernel/src/args.rs:45-46`](../../nonos-bootloader/tools/sign-kernel/src/args.rs#L45-L46 "rollback_index")).

## Where the floor lives

The [rollback floor](../overview/glossary-peer-list.md#rollback-floor) is kept in TPM NV, and it is not the counter itself. It is how far the counter at `0x01000022` has risen above a base at `0x01000023`, the value of the counter when this machine floor began, as `ROLLBACK_INDEX` and `BASE_INDEX` say ([`src/security/tpm/boot_reads/floor.rs:38-39`](../../src/security/tpm/boot_reads/floor.rs#L38-L39 "BASE_INDEX")). A TPM starts every new counter above the highest value any counter on it has held, even after `TPM2_Clear`, so a counter alone would start high on a used TPM; the base makes the floor start at 0, as `a_tpm_whose_counters_counted_starts_the_floor_at_zero_through_a_clear` shows against swtpm ([`userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs:151`](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs#L151 "a_tpm_whose_counters_counted_starts_the_floor_at_zero_through_a_clear")).

The pair is written only under a policy the release approved for the loader PCR 4, and the loader uses an index only when its public area is the definition of the loader itself. How that works, the migration from the old pair at `0x01000020` and `0x01000021`, and the release steps it needs are on [Rollback floor authorisation](rollback-floor-authorisation.md) (NKA-2026-006).

The kernel only reads the pair, each index with `TPM2_NV_Read` under an empty password, eight bytes from offset 0, in `read` ([`src/security/tpm/boot_reads/floor.rs:66`](../../src/security/tpm/boot_reads/floor.rs#L66 "rollback_floor")). `rollback_floor` returns 0 for a counter never incremented, and an error for a counter without its base or a base above its counter ([`src/security/tpm/boot_reads/floor.rs:66`](../../src/security/tpm/boot_reads/floor.rs#L66 "rollback_floor")).

Beside the TPM floor the data volume keeps a floor shadow, the highest index this installation accepted, in plain text in its key header. The kernel raises it after each boot, and the loader reads it back. A TPM clear deletes the pair and starts its floor again at 0; the shadow keeps an older kernel out after one.

The tests that pin this:

- `nonos-bootloader/boot_proofs`, on the host: the definition of the pair and authPolicy (`floor_pair_tests.rs`), the place of the shadow and format (`floor_shadow_tests.rs`), the rule that combines the two floors for each profile (`floor_rule_tests.rs`), what each state of the TPM means (`floor_state_tests.rs`, `tpm_floor_tests.rs`), the start of a floor by a start approval and a power cut at each step (`floor_start_tests.rs`), and when the TPM floor rises (`raise_target_tests.rs`).
- `userland/tpm_enroll_proofs`, against swtpm with the code of the loader itself: `floor_tests.rs`, `floor_authorisation_tests.rs`, `floor_shadow_tests.rs` and `owner_state_tests.rs` under `src/security/tpm/live/`. The flake check fails when a live TPM test is skipped (`needsTpm`, [`tools/nix/checks.nix:35-37`](../../tools/nix/checks.nix#L35-L37 "needsX86Linux")).

## How the loader uses it

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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

`check_rollback` runs inside `run_crypto_verification`, right after `verify_signature` ([`nonos-bootloader/src/boot/crypto/run.rs:28-44`](../../nonos-bootloader/src/boot/crypto/run.rs#L28-L44 "verify_signature")). `enforce_floor` reads the TPM floor under the release policy, reads the shadow, logs whether each was read and neither value, and asks `floor_rule` what to do ([`nonos-bootloader/src/boot/crypto/rollback/floor.rs:30-40`](../../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L30-L40 "enforce_floor")):

What the TPM says comes first (`TpmFloor`, `nonos-bootloader/src/security/anti_rollback/tpm_floor.rs`). Each answer has its own words, and a TPM that is there is never reported as missing:

| TPM | Meaning | Signed modes | Recovery |
|---|---|---|---|
| floor read | the pair gives a floor | held to it | held to it |
| absent | the firmware shows no TPM 2.0 | the rule below, with no TPM floor | the same |
| not started | nothing was ever written and this boot cannot write it: no approval for the boot path, an owner password of another system, or an index the firmware holds | the rule below, with no TPM floor | the same |
| no key | the loader was built without a release key, so it reads and starts none | the rule below, with no TPM floor | the same |
| silent | the TPM is there and does not answer, and nothing it said tells of a floor | with a shadow on the disk the boot stops; without one, the rule below with no TPM floor | goes on, held to the shadow |
| taken | another system, or a loader with another release key, defined an index of the pair | the boot stops | goes on, held to the shadow |
| broken | the pair was written and gives no floor; a written base beside a counter that is gone or was never written reads so too, since a counter started again stands above every release | the boot stops | goes on, held to the shadow |
| base deleted | the counter was written and its base is gone, or was put back empty on a machine whose shadow is above 0 | the boot stops | the boot stops |

Development goes on in every row. The ways on from a stop are a TPM clear in the firmware settings, which also ends every key the TPM holds, so the passphrase or recovery words must be at hand, and the recovery key of any other system on the machine, such as BitLocker; and for silent, taken and broken the Recovery entry, chosen at the keyboard.

Then `floor_rule` gives one of four:

- `Held` means the TPM floor was read; the floor is the larger of it and the shadow. A kernel whose index is below it stops the boot through `fatal_reset` in every mode that requires signatures, with `Rollback: floor N above image index M` on screen and `[FATAL] rollback index below the floor` ([`nonos-bootloader/src/boot/util/reset.rs:33-43`](../../nonos-bootloader/src/boot/util/reset.rs#L33-L43 "fatal_reset")). Development, which requires no signature, boots it anyway.
- `ShadowOnly` means no TPM floor on a mode that allows that, and a shadow on the disk: the image is held to the shadow, and the panel shows why the TPM gave none, then `Rollback is held by the record on the disk alone`. The check screen shows the ROLLBACK line as not checked, with `disk only`, and does the same for a TPM floor still at 0 under a higher shadow (`disk_alone`) ([`nonos-bootloader/src/security/anti_rollback/floor_rule.rs:47`](../../nonos-bootloader/src/security/anti_rollback/floor_rule.rs#L47 "disk_alone")).
- `Refuse` means no TPM floor on a mode that requires a TPM: the boot stops through `stopped`, with the reason the TPM gave none on screen ([`nonos-bootloader/src/boot/crypto/rollback/floor.rs:85`](../../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L85 "stopped")).
- `Unprotected` means no TPM floor and no shadow on any other mode: the boot goes on, the log says an older signed kernel would boot, and the panel shows why, then `Rollback protection is off` ([`nonos-bootloader/src/boot/crypto/rollback/floor.rs:85`](../../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L85 "stopped")).

`requires_tpm` is true for Hardened and for `NetworkIsolated`, the mode the menu calls Air-Gapped ([`nonos-bootloader/src/menu/types/mode.rs:58-61`](../../nonos-bootloader/src/menu/types/mode.rs#L58-L61 "NetworkIsolated"), [`nonos-bootloader/src/menu/types/mode.rs:26-34`](../../nonos-bootloader/src/menu/types/mode.rs#L26-L34 "NetworkIsolated")). The boot proofs hold that mapping for all six modes (`without_a_tpm_floor_hardened_and_air_gapped_refuse_and_the_rest_take_the_shadow`, [`nonos-bootloader/boot_proofs/src/floor_rule_tests.rs:46`](../../nonos-bootloader/boot_proofs/src/floor_rule_tests.rs#L46 "without_a_tpm_floor_hardened_and_air_gapped_refuse_and_the_rest_take_the_shadow")).

After the kernel is admitted, `run_verified_boot` calls `commit_rollback` ([`nonos-bootloader/src/entry/pipeline.rs:69`](../../nonos-bootloader/src/entry/pipeline.rs#L69 "commit_rollback")). `commit_rollback` asks `commit_floor` to raise the floor under the release policy, and hands the index to the kernel for the shadow ([`nonos-bootloader/src/security/tpm_nv/floor.rs:57-86`](../../nonos-bootloader/src/security/tpm_nv/floor.rs#L57-L86 "commit_floor")). The floor rises to what `raise_target` gives ([`nonos-bootloader/src/security/anti_rollback/raise_target.rs:26`](../../nonos-bootloader/src/security/anti_rollback/raise_target.rs#L26 "raise_target")): the lower of the kernel index and the shadow. The kernel raises the shadow only after it opened the data volume, so an update that never comes up leaves the kernel before it bootable, and the TPM floor follows on the boot after the first good one. Without a shadow, and on Hardened and Air-Gapped, it rises to the kernel index at once. When the raise fails, `raise_failed` stops the boot on Hardened and Air-Gapped with `Rollback floor could not be raised to index N` on screen and `[FATAL] tpm rollback floor not raised`, and elsewhere, when a TPM is present, warns `Rollback floor not raised: an older kernel may still boot` ([`nonos-bootloader/src/boot/crypto/rollback/raise.rs:35-50`](../../nonos-bootloader/src/boot/crypto/rollback/raise.rs#L35-L50 "raise_failed")).

So once a kernel at index N has come up on a machine, a kernel signed with a lower index stops at `check_rollback` there, in every mode but Development: from the next boot by the shadow, and once that boot has raised the TPM, by the TPM floor. Until the TPM has risen, whoever sets the shadow on the disk back can still boot the older kernel; Hardened and Air-Gapped do not have that window. Raising the index for a release retires every older kernel on each machine where the new one comes up and the floor rises.

## The boot-root record epoch

The kernel holds the bootloader to the same floor. The [boot-root record](../overview/glossary-boot-root-record.md#boot-root-record), `boot_root.approval`, carries an epoch, the release rollback index, signed together with the bootloader tree root ([`nonos-boot-measure/src/record/mod.rs:30-41`](../../nonos-boot-measure/src/record/mod.rs#L30-L41 "check")). `check` verifies the signature first and then refuses an epoch below the floor as `Stale` ([`nonos-boot-measure/src/record/check.rs:49-52`](../../nonos-boot-measure/src/record/check.rs#L49-L52 "Stale")). A refused record is `BootError::Record`, logged as 200 plus the code of the record, so a `Stale` record logs code 204 ([`nonos-boot-measure/src/gate/error.rs:36-49`](../../nonos-boot-measure/src/gate/error.rs#L36-L49 "Record"), [`nonos-boot-measure/src/record/error.rs:27-35`](../../nonos-boot-measure/src/record/error.rs#L27-L35 "Stale")).

The make target `nonos-mk-boot-root-record` uses the committed record when it names the loader root of this build and stops when it names another; with no committed record it signs a scratch one at `NONOS_ROLLBACK_INDEX` with a scratch policy key, and stops when there is no such key (`mk/20-build.mk:1320-1339`). The [seal](../overview/glossary-rollback-index.md#seal) signs a new record at the profile rollback index in `records` only when the committed one does not already name the new loader root ([`tools/nonos_seal/chain.py:77-87`](../../tools/nonos_seal/chain.py#L77-L87 "records")). Only the measured path has a floor: when the loader brought no log, or the kernel cannot read [PCR](../overview/glossary-linux-personality.md#pcr) 4 or the floor, it falls back to `self_reported`, which checks the record against a floor of 0 ([`nonos-boot-measure/src/gate/verdict.rs:72-81`](../../nonos-boot-measure/src/gate/verdict.rs#L72-L81 "self_reported")). The full check is on [Measured boot and the TPM](measured-boot-and-tpm.md).

## Certificate epochs

Every [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate) names the trust-anchor epoch it was issued under, and the certificate check refuses one below the epoch of the policy as `EpochStale` ([`src/security/nonos_id_cert/verify/checks.rs:32-34`](../../src/security/nonos_id_cert/verify/checks.rs#L32-L34 "EpochStale")). Raising the epoch of the policy and rebuilding the kernel retires every certificate issued under the old one. The build uses `NONOS_TRUST_ANCHOR_EPOCH` 1 (`mk/20-build.mk:218`).

## Attestation epochs

The STARK contexts carry an epoch too. `POLICY_EPOCH`, for capsules, is 1 in the kernel and the enroll tool ([`src/security/capsule_attest/layout.rs:20-21`](../../src/security/capsule_attest/layout.rs#L20-L21 "POLICY_EPOCH"), [`nonos-stark-enroll/src/context.rs:19-20`](../../nonos-stark-enroll/src/context.rs#L19-L20 "POLICY_EPOCH")). `BOOT_EPOCH`, for the kernel and the loader, is 1 in the boot-measure crate and the enroll tool ([`nonos-boot-measure/src/gate/membership.rs:28-29`](../../nonos-boot-measure/src/gate/membership.rs#L28-L29 "BOOT_EPOCH")). Today the epoch in a context separates nothing. What retires old trailers is the root: `emit` draws a fresh pad seed for every enrollment, so each enrollment gives a new root even for the same slots, and a trailer from an earlier one does not fold to it ([`nonos-stark-enroll/src/context.rs:20-30`](../../nonos-stark-enroll/src/context.rs#L20-L30 "BOOT_EPOCH")). See [STARK attestation](stark-attestation.md).

## Without a TPM

- The loader reads no TPM floor, and says that there is no TPM. Hardened and Air-Gapped refuse to boot; every other mode is held to the data volume floor shadow when the disk has one, and otherwise boots with rollback protection off, and says which on the panel.
- No TPM floor is raised after admission, and `raise_failed` stays silent because `tpm_present` is false ([`nonos-bootloader/src/boot/crypto/rollback/raise.rs:36-41`](../../nonos-bootloader/src/boot/crypto/rollback/raise.rs#L36-L41 "tpm_present")). The kernel still raises the shadow.
- The kernel check of the loader takes the self-reported path and holds the boot-root record to a floor of 0.

## Limits

- Until the owner and lockout authorisations are sealed, any program that can send TPM commands can delete the protected pair under the empty owner password, and the TPM floor starts again at 0; the shadow then holds the floor. The loader refuses a pair with one half deleted, and tells a base put back empty by the shadow alone. Whoever deletes both indices or clears the TPM, or puts the base back empty, and also rewrites the shadow on the disk starts the floor at 0. The pair takes no write without the release approval for the loader PCR 4, so until a release ships `floor.approval` for a machine, the floor cannot be raised there, and is started there only when the release signed the start entries. See [Rollback floor authorisation](rollback-floor-authorisation.md).
- The `image_version` of the footer is always 1, and `check_rollback` and `commit_rollback` do not read it.
- `check_rollback` returns without comparing anything when `has_production_footer` refuses the image or its footer does not parse, and `commit_rollback` then raises nothing; in a mode that requires signatures a footer that does not parse stops the boot at `commit_rollback` ([`nonos-bootloader/src/boot/crypto/rollback/check.rs:20-27`](../../nonos-bootloader/src/boot/crypto/rollback/check.rs#L20-L27 "has_production_footer"), [`nonos-bootloader/src/boot/crypto/rollback/commit.rs:28-41`](../../nonos-bootloader/src/boot/crypto/rollback/commit.rs#L28-L41 "commit_rollback")). What `has_production_footer` accepts is decided in the loader verification module and is not covered here.
- A comment beside `NONOS_ROLLBACK_INDEX` says the loader rejects index 0 as unset (`mk/00-config.mk:133-136`). That check would sit in the verification module of the loader and is not confirmed here.
- Raising the index is a release decision; nothing in the build raises it.

## See also

- [Boot chain and signatures](boot-chain-and-signatures.md)
- [Measured boot and the TPM](measured-boot-and-tpm.md)
- [STARK attestation](stark-attestation.md)
- [Boot modes](../install/boot-modes.md)
- [Updating](../install/update.md)
- [The seal](../build/seal.md)
