# store_screen_proofs libc_shim

A host stand-in for `nonos_libc` under the Agora window that [`store_screen_proofs`](../README.md) mounts ([`Cargo.toml:34`](../Cargo.toml#L34 "store_screen_proofs_libc")). It re-exports everything the `demo_screen_proofs` shim answers and adds the three calls of the window that the demo apps do not make ([`lib.rs:20`](src/lib.rs#L20 "demo_libc")).

| Item | Answer |
|---|---|
| [`PROVE_JOB_PROVE`](src/lib.rs#L22 "PROVE_JOB_PROVE") | the job kind constant, 1 |
| [`mk_app_launch`](src/lib.rs#L24 "mk_app_launch"), [`mk_prove_job`](src/lib.rs#L28 "mk_prove_job") | -1; a drawn frame never reaches them |
| [`syscall_raw`](src/lib.rs#L35 "syscall_raw") | -1 and no call, so any arguments are sound |

It has no tests of its own; `cargo test` in this directory builds it and runs 0 (2026-12-19). No capsule and no image links it.
