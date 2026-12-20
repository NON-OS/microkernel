# Rollback floor authorisation

Raised by NKA-2026-006. Steps 1 and 2 of the migration are in this tree, the owner seal of step 1 through an interim system call. Steps 3 to 5 come later.

## The problem

The old loader kept the floor in a counter at `0x01000020` with an empty index password and a base at `0x01000021` under the owner hierarchy. A TPM owner authorisation is the empty password until someone sets it. Any program that can send TPM commands, such as another operating system booted from removable media, could therefore raise the floor with `TPM2_NV_Increment` and refuse every kernel below it, delete the base so the floor started again at 0, or define the base first with a value of its choosing.

## Parts

- [The protected pair, the release steps, squatting, migration and the floor shadow](rollback-floor-authorisation-pair.md)
- [Owner and lockout authorisations, and what each attack meets](rollback-floor-authorisation-owner.md)
- [Tests, development images and open work](rollback-floor-authorisation-tests.md)
