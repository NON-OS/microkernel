# setup_screen_proofs libc_shim

A host stand-in for `nonos_libc` under the setup screen files that [`setup_screen_proofs`](../README.md) mounts ([`Cargo.toml:18`](../Cargo.toml#L18 "setup_screen_proofs_libc")). It re-exports everything the `demo_screen_proofs` shim answers, takes the input event layout from the real libc, and adds the few calls setup makes that the desktop does not ([`lib.rs:21`](src/lib.rs#L21 "demo_libc")).

| Item | Answer |
|---|---|
| [`InputEvent`](src/lib.rs#L22 "InputEvent") | the real libc type, so event layout cannot drift |
| [`mk_exit`](src/lib.rs#L25 "mk_exit") | a panic, so a test sees an exit |
| [`mk_local_consent_grant`](src/lib.rs#L30 "mk_local_consent_grant"), [`mk_local_consent_revoke`](src/lib.rs#L34 "mk_local_consent_revoke"), [`mk_local_restore`](src/lib.rs#L38 "mk_local_restore") | fixed answers; a drawn frame never reaches them |

It has no tests of its own; `cargo test` in this directory builds it and runs 0 (2026-12-14). No capsule and no image links it.
