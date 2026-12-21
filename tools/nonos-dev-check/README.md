# nonos-dev-check

Checks an app folder on the host before it goes to a machine, and says what
`nonos dev build` will say there. It reads `app.manifest` and every file
but `out/` and `target/`, as the Terminal does
([`src/lib.rs:43`](src/lib.rs#L43 "walk")), then runs the same code the
Terminal runs before a build,
[`nonos_dev::check_build`](../../userland/nonos_dev/src/check.rs#L64 "check_build")
([`src/lib.rs:32`](src/lib.rs#L32 "check_dir")).

## What it says

A folder that builds: its name and language, then the recipe digest and the
tree hash of its sources, the two values the build writes into
`out/NAME.recipe` and its receipt. Exit status 0.

A folder that does not: the line the Terminal would print, such as a
manifest line that does not read, a phrase one machine cannot tag, a
language not built on the machine, or sources past 1 MiB. Exit status 1.

## A folder another machine published

`nonos-dev-check --import APP_DIR` checks the four files a publish leaves
under `out/` as `nonos dev import` checks them on the second machine: the
sealed listing must read as a listing of the app, signed by the key it
names, and the program, trailer and receipt must pass the release check
([`src/import.rs:38`](src/import.rs#L38 "check_import")). It prints the
key as the Terminal printed it at publish, or the line import would print.
Run on a copy before it goes to the second machine, it says whether the
files crossed whole.

## Limits

It checks what is decided before the build runs. Whether cargo then
compiles the sources, and the tags only the machine makes, are known on the
machine alone. The app name is the last part of APP_DIR, as the folder name
is on the machine.

## Check it yourself

```sh
cargo run --manifest-path tools/nonos-dev-check/Cargo.toml -- path/to/hello
cargo run --manifest-path tools/nonos-dev-check/Cargo.toml -- --import path/to/hello
cargo test --manifest-path tools/nonos-dev-check/Cargo.toml
```

The tests ([`tests/check.rs:49`](tests/check.rs#L49 "a_template_app_passes_and_what_a_build_leaves_is_not_read"),
[`tests/check.rs:65`](tests/check.rs#L65 "a_folder_the_machine_refuses_gets_the_terminal_line"))
write a template app to the host disk and check it, then a folder the
machine refuses.
The import tests ([`tests/import.rs:79`](tests/import.rs#L79 "a_whole_copy_passes_under_the_key_the_terminal_named"),
[`tests/import.rs:89`](tests/import.rs#L89 "a_changed_byte_or_another_app_is_refused_with_the_import_line"))
seal a listing with the fixtures of `nonos_dev_release_check`, then change
one byte of the program, and name the folder after another app.
