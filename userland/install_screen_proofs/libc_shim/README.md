# install_screen_proofs libc_shim

The `nonos_libc` the installer files get when [`install_screen_proofs`](../README.md) mounts them: the real library, for its types, with what the installer asks a machine before it draws answered here.

| Item | Answer |
|---|---|
| [`mk_time_millis`](src/lib.rs#L26 "mk_time_millis") | a clock that stands still, so a rate is the same in every frame |
| [`attest_status_into`](src/lib.rs#L40 "attest_status_into"), [`mk_attest_policy`](src/lib.rs#L52 "mk_attest_policy") | a release boot with every proof checked |
| [`mk_attest_entries`](src/lib.rs#L58 "mk_attest_entries") | 63 capsules |
| [`machine_key`](src/lib.rs#L64 "machine_key"), [`boot_attest`](src/lib.rs#L68 "boot_attest") | a TPM that is there, and a loader it measured |

The other calls are the real ones, and no drawn frame reaches them. It has no tests of its own. No capsule and no image links it.
