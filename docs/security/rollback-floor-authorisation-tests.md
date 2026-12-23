# Rollback floor authorisation: tests, development images and open work

This page covers the tests that hold the floor authorisation, how development images differ, and what is still open.

## Tests

Against swtpm, with the code of the loader and the kernel (`userland/tpm_enroll_proofs/src/security/tpm/live/`):

- `floor_tests.rs`, step 1:
  - a new TPM starts at 0 and the policy raises the floor to 5, with the base write-locked and the kernel reading 5 ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs#L39 "a_new_tpm_starts_the_floor_at_zero_and_the_policy_raises_it"));
  - an increment or base write from another PCR 4 is refused ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs#L54 "an_increment_or_a_base_write_from_another_pcr_4_is_refused"));
  - a fresh pair on a TPM whose PCR 4 has no approval stays unwritten ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs#L69 "a_fresh_pair_on_a_tpm_whose_pcr_4_is_not_approved_stays_unwritten"));
  - an index squatted under another name is refused, and one with the loader name is adopted ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs#L90 "a_counter_squatted_under_another_name_is_refused"), [test](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs#L108 "a_counter_defined_first_with_the_loaders_name_is_adopted"));
  - the old pair floor of 3 is carried across ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs#L124 "the_old_pairs_floor_is_carried_to_the_protected_pair"));
  - a TPM whose counters counted still starts the floor at 0 after a clear ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs#L151 "a_tpm_whose_counters_counted_starts_the_floor_at_zero_through_a_clear"));
  - an owner counter cannot carry POLICY_DELETE ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_tests.rs#L171 "an_owner_counter_cannot_carry_policy_delete")).
- `floor_apart_tests.rs`: a deleted counter and a base put back empty under a shadow are refused, by the measured path and by a start approval, and a clear is the way back.
- `floor_start_tests.rs`: a start approval begins the pair at 0 on a PCR 4 no approval names, and then increments nothing, writes no base, locks no counter and moves no floor a release raised.
- `floor_authorisation_tests.rs`, step 1:
  - increments and base writes without the policy are refused, by the authValue of the index and by owner authorisation ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_authorisation_tests.rs#L52 "nobody_without_the_policy_raises_the_floor"), [test](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_authorisation_tests.rs#L65 "nobody_without_the_policy_rewrites_the_base"));
  - after the owner and lockout are sealed, undefine and the lockout clear fail ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_authorisation_tests.rs#L80 "nobody_without_the_owner_starts_the_floor_again")).
- `floor_shadow_tests.rs`, step 2: raise to 5, the kernel records 5, the TPM is cleared, index 4 is refused, index 5 boots, and the floor reads 5 again ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_shadow_tests.rs#L58 "a_cleared_tpm_still_refuses_the_kernel_below_the_shadow")).
- `owner_state_tests.rs`: STATE on a new TPM, the owner and lockout bits, and the kernel name check against the loader pair, which also checks that the kernel definition is the loader byte for byte ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/owner_state_tests.rs#L45 "a_new_tpm_has_no_owner_and_no_pair"), [test](../../userland/tpm_enroll_proofs/src/security/tpm/live/owner_state_tests.rs#L58 "the_loaders_pair_passes_the_kernels_name_check")).
- `seal_tests.rs`, SEAL:
  - each refusal leaves the TPM as it was ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/seal_tests.rs#L91 "seal_refuses_without_the_pair_without_consent_and_when_already_set"));
  - probes that differ stop SEAL with both authorisations clear ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/seal_tests.rs#L115 "a_probe_that_differs_stops_seal_before_any_auth_changes"));
  - after SEAL way 1 key and way the wrapping key of 3 are the same bytes as before;
  - undefine (`0x9A2`), the lockout clear (`0x98E`) and a password CreatePrimary (`0x9A2`) fail;
  - the floor holds and the release policy still raises it ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/seal_tests.rs#L132 "after_seal_the_keys_are_the_same_and_the_pair_holds")).
- `da_lockout_tests.rs`: what a lockout stops, measured.
- `floor_release.rs`: the loader PCR 4 read is that of the TPM, and the release tool `--dev` file is the development form of the loader ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_release.rs#L103 "the_loaders_pcr_4_is_the_tpms"), [test](../../userland/tpm_enroll_proofs/src/security/tpm/live/floor_release.rs#L118 "the_tools_dev_file_is_marked_for_the_loader")).

- `hardened_raise_tests.rs`: on Hardened, a PCR 4 no approval covers holds the floor and boots, and a raise the TPM refuses through a squatted counter while an approval covers this PCR 4 stops the boot ([test](../../userland/tpm_enroll_proofs/src/security/tpm/live/hardened_raise_tests.rs#L41 "hardened_holds_the_floor_and_boots_on_a_boot_path_no_approval_covers"), [test](../../userland/tpm_enroll_proofs/src/security/tpm/live/hardened_raise_tests.rs#L58 "hardened_stops_when_the_tpm_refuses_an_approved_raise")).

On the host, `nonos-bootloader/boot_proofs` pins the pair definition, the name check, the approvals file, the shadow place and format, the rule for a floor that was not raised on every profile, every state of the TPM and a power cut at each step over a scripted TPM (`floor_state_tests.rs`, `floor_apart_tests.rs`, `floor_start_tests.rs`, `raise_target_tests.rs`), and the boot entry of the loader: its load option, the one move in BootOrder and which option is its own ([`floor_pair_tests.rs`](../../nonos-bootloader/boot_proofs/src/floor_pair_tests.rs#L47 "the_pair_is_0x01000022_and_0x01000023_with_the_spec_attributes"), [`floor_shadow_tests.rs`](../../nonos-bootloader/boot_proofs/src/floor_shadow_tests.rs#L34 "the_key_header_follows_the_plan_partition_or_the_fixed_plan"), [`floor_rule_tests.rs`](../../nonos-bootloader/boot_proofs/src/floor_rule_tests.rs#L30 "a_readable_tpm_floor_raised_to_the_shadow_holds_every_profile"), [`raise_rule_tests.rs`](../../nonos-bootloader/boot_proofs/src/raise_rule_tests.rs#L33 "a_raised_floor_is_the_end_of_it_on_every_profile"), [`boot_entry_tests.rs`](../../nonos-bootloader/boot_proofs/src/boot_entry_tests.rs#L55 "the_load_option_is_active_named_nonos_and_boots_the_path_given")).

## Development images

A development image ships no approvals, so its floor is held to the shadow or is off, and its log says which. `make dev-floor-approve PCR4=<hex>` (or `LOG=<boot log>`) signs approvals for the PCR 4 a development boot logged (`floor PCR 4 <hex>`) with the scratch device policy key of the development copy and puts them on the ESP of that image ([`nonos-dev-floor-approve`](../../tools/nonos-dev-floor-approve#L57-L58 "refuse")). It refuses an image nonos-dev-image did not build, a profile whose configuration is a release ([release refusal](../../tools/nonos-dev-floor-approve#L77-L78 "release")), and any key other than the scratch key the build of the copy pinned. Its file starts `NONOSFD1` in place of `NONOSFA1` ([`DEV_MAGIC`](../../nonos-bootloader/src/security/tpm_nv/approvals.rs#L33-L35 "MAGIC")), and the loader logs `floor approvals: dev scratch key` ([`nonos-bootloader/src/boot/crypto/rollback/policy.rs:76`](../../nonos-bootloader/src/boot/crypto/rollback/policy.rs#L76 "log_info_st")).

## Open

- **EK certificate behind OWNERREAD alone.** An EK certificate index without AUTHREAD is read with the authorisation of the owner (`src/security/tpm/enroll/nv_public.rs`), which fails after SEAL. Certificate indices normally carry AUTHREAD; on a TPM whose index does not, enrolment cannot read the certificate after SEAL. Accepted as a residual.
- **Approvals in a release image.** No release has declared its paths or staged `floor.approval` yet, so the gate refuses release media today (`floor_paths.toml` declares none). On a platform family a release does not declare, and without the start entries, a new TPM gets no floor: Hardened and Air-Gapped refuse to boot there, and the other profiles boot held to the shadow or with the protection shown off.
