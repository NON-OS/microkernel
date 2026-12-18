# Rust app template

The folder `nonos dev new NAME rust` copies to start a Rust app, with NAME
written where each file says `app-name`. The Terminal carries exactly four of
these files, named one by one, so this README is not copied into an app
([`capsule_terminal/.../templates.rs:33`](../../../capsule_terminal/src/command/builtin/dev/templates.rs#L33 "RUST")).
The app counts its runs in a file of its own and prints how many
([`src/main.rs`](src/main.rs#L6 "runs")).

| File | Copied as | Role |
|---|---|---|
| [`app.manifest`](app.manifest) | `app.manifest` | name, `language: rust`, and `needs: run, talk to system services, keep its own files`; nothing it may ask for |
| [`Cargo.toml`](Cargo.toml) | `Cargo.toml` | a package named `app-name` with no dependencies |
| [`cargo-config.toml`](cargo-config.toml) | `.cargo/config.toml` | the `x86_64-nonos-user` target, whose std the packages drive toolchain carries; `-Zunstable-options` so rustc reads the target spec from its sysroot |
| [`src/main.rs`](src/main.rs#L14 "main") | the same path | reads `runs`, adds one, writes it back, prints the count |

The tree keeps the cargo config as `cargo-config.toml` because `.cargo/` is
ignored here. `nonos_dev` holds the manifest to its parser and the config to
the NONOS target ([`../../tests/templates.rs`](../../tests/templates.rs#L40 "the_rust_template_builds_for_the_nonos_target")).
Building and running it is in [build an app](../../../../docs/using/build-an-app.md).
