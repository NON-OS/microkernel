# Rollback floor authorisation: tests, development images and open work

This page covers the tests that hold the floor authorisation, how development images differ, and what is still open.

## Tests

Against swtpm, with the code of the loader and the kernel (`userland/tpm_enroll_proofs/src/security/tpm/live/`):

- `floor_tests.rs`, step 1:
  - a new TPM starts at 0 and the policy raises the floor to 5, with the base write-locked and the kernel reading 5;
  - an increment or base write from another PCR 4 is refused;
  - a fresh pair on a TPM whose PCR 4 has no approval stays unwritten;
  - an index squatted under another name is refused, and one with the loader name is adopted;
  - the old pair floor of 3 is carried across;
  - a TPM whose counters counted still starts the floor at 0 after a clear;
  - an owner counter cannot carry POLICY_DELETE.
- `floor_authorisation_tests.rs`, step 1:
  - increments and base writes without the policy are refused, by the authValue of the index and by owner authorisation;
  - after the owner and lockout are sealed, undefine and the lockout clear fail.
- `floor_shadow_tests.rs`, step 2: raise to 5, the kernel records 5, the TPM is cleared, index 4 is refused, index 5 boots, and the floor reads 5 again.
- `owner_state_tests.rs`: STATE on a new TPM, the owner and lockout bits, and the kernel name check against the loader pair, which also checks that the kernel definition is the loader byte for byte.
- `seal_tests.rs`, SEAL:
  - each refusal leaves the TPM as it was;
  - probes that differ stop SEAL with both authorisations clear;
  - after SEAL way 1 key and way the wrapping key of 3 are the same bytes as before;
  - undefine (`0x9A2`), the lockout clear (`0x98E`) and a password CreatePrimary (`0x9A2`) fail;
  - the floor holds and the release policy still raises it.
- `da_lockout_tests.rs`: what a lockout stops, measured.
- `floor_release.rs`: the loader PCR 4 read is that of the TPM, and the release tool `--dev` file is the development form of the loader.

- `hardened_raise_tests.rs`: on Hardened, a PCR 4 no approval covers holds the floor and boots, and a raise the TPM refuses through a squatted counter while an approval covers this PCR 4 stops the boot.

On the host, `nonos-bootloader/boot_proofs` pins the pair definition, the name check, the approvals file, the shadow place and format, the rule for a floor that was not raised on every profile, and the boot entry of the loader: its load option, the one move in BootOrder and which option is its own (`floor_pair_tests.rs`, `floor_shadow_tests.rs`, `floor_rule_tests.rs`, `raise_rule_tests.rs`, `boot_entry_tests.rs`).

## Development images

A development image ships no approvals, so its floor is held to the shadow or is off, and its log says which. `make dev-floor-approve PCR4=<hex>` (or `LOG=<boot log>`) signs approvals for the PCR 4 a development boot logged (`floor PCR 4 <hex>`) with the scratch device policy key of the development copy and puts them on the ESP of that image (`tools/nonos-dev-floor-approve`). It refuses an image nonos-dev-image did not build, a profile whose configuration is a release, and any key other than the scratch key the build of the copy pinned. Its file starts `NONOSFD1` in place of `NONOSFA1`, and the loader logs `floor approvals: dev scratch key`.

## Open

- **EK certificate behind OWNERREAD alone.** An EK certificate index without AUTHREAD is read with the authorisation of the owner (`src/security/tpm/enroll/nv_public.rs`), which fails after SEAL. Certificate indices normally carry AUTHREAD; on a TPM whose index does not, enrolment cannot read the certificate after SEAL. Accepted as a residual.
- **Approvals in a release image.** No release has declared its paths or staged `floor.approval` yet, so the gate refuses release media today (`floor_paths.toml` declares none). On a platform family a release does not declare, a new TPM gets no floor: Hardened and Air-Gapped refuse to boot there, and the other profiles boot held to the shadow or with the protection shown off.
