# nonos-boot-check

The check a person runs of the boot of their own machine, in the Proofs
window or on another computer.

- `statement`: the words the kernel or loader slot proves, built from the
  root, the measurement and the boot epoch, and the check of a trailer for
  them by the gate's own function (`nonos_boot_measure::gate`).
- `image`: a `kernel.bin` cut as the loader cuts it, by its 64-byte footer,
  into the measured kernel bytes and the trailer.
- `changed`: a copy of a trailer with one byte of its proof changed, so the
  STARK verifier, not the path, is what refuses it.
- `export`: NBEX1, one file with the statement, the trailer and the facts the
  machine stated. `nonos-proof-verify boot FILE` checks it on another
  computer; the facts are printed as stated, never as proven.

No root is kept here and nothing is proven of its own.

## Verification

- Tests: `cargo test`, over the real loader enrolment of
  `nonos-boot-measure/src/tests/fixture`.
- The command line, both ways: `nonos-proof-verify/tests/boot.rs`.
- Mutants: `tools/nonos-host-mutants verification/host_mutants/boot-check.json`.
