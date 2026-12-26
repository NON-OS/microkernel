# nonos dev templates

`nonos dev new NAME LANGUAGE` copies one of these folders and writes NAME
where each says `app-name`. Every template is a whole app: it runs, keeps a
file in its own folder, and asks for nothing more. Its `app.manifest` says,
in plain words, what it needs and what it may ask for
(`userland/nonos_dev/src/words.rs` lists every phrase), and
`tests/templates.rs` holds each manifest to the parser `nonos dev` reads it
with.

## Off the machine

A template can be copied and edited anywhere, then checked on the host
before it goes to a machine. `tools/nonos-dev-check APP_DIR` reads the
folder as the Terminal does and prints what `nonos dev build` will print
there, or the recipe digest the build will record
([`check_dir`](../../../tools/nonos-dev-check/src/lib.rs#L32 "check_dir")).
`--import APP_DIR` checks a folder another machine published, as
`nonos dev import` will
([`check_import`](../../../tools/nonos-dev-check/src/import.rs#L38 "check_import")).

## Limits

Only the Rust template builds on a machine today
([`userland/nonos_dev/src/build.rs:77`](../src/build.rs#L77 "Language::Rust")); `nonos dev new`
says so for the others. The build itself, and the tags only the machine
makes, happen on the machine alone.

## Check it yourself

```sh
cargo run --manifest-path tools/nonos-dev-check/Cargo.toml -- path/to/hello
cargo test --manifest-path userland/nonos_dev/Cargo.toml --test templates
```
