# setup_screen_proofs brand_shim

The brand crate of the installer and setup, `capsule_install/brand`, rebuilt for the host under the name `nonos_brand` ([`Cargo.toml:27`](../Cargo.toml#L27 "setup_screen_proofs_brand")). It mounts the brand source files by path ([`src/lib.rs:24`](src/lib.rs#L24 "faces")) without the `app_skeleton` runtime, whose heap and panic handler a host test cannot link a second time. [`setup_screen_proofs`](../README.md) and [`install_screen_proofs`](../../install_screen_proofs/README.md) use it, so the frames under test are drawn with the faces, palette, logo and screen parts that ship.

It exports what the brand crate exports: `palette`, `pictures` and `screen`, and `Face`, `logo`, `release`, `text` and their measures.

It has no tests of its own; `cargo test` in this directory builds it. No capsule and no image links it.
