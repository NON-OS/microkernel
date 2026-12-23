# setup_screen_proofs brand_shim

The installer and setup brand crate, `capsule_install/brand`, rebuilt for the host under the name `nonos_brand` ([`Cargo.toml:26`](../Cargo.toml#L26 "setup_screen_proofs_brand")). It mounts the brand source files by path ([`lib.rs:23`](src/lib.rs#L23 "faces")) without the `app_skeleton` runtime, whose heap and panic handler a host test cannot link a second time. [`setup_screen_proofs`](../README.md) uses it so the frames under test are drawn with the faces, palette, labels and mark that ship.

| Re-export | From |
|---|---|
| [`userland/setup_screen_proofs/brand_shim/src/lib.rs:44`](src/lib.rs#L44 "Face") | `faces.rs`, `frame.rs`, `labels.rs`, `mark.rs` |
| [`userland/setup_screen_proofs/brand_shim/src/lib.rs:38`](src/lib.rs#L38 "release") | `release.rs`, `type_set.rs` |
| `palette`, `scale` | public modules |

It has no tests of its own; `cargo test` in this directory builds it (2026-12-14). No capsule and no image links it.
