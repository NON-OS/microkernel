# nonos-dev-check

Checks an app folder on the host before it goes to a machine, and says what
`nonos dev build` will say there. It reads `app.manifest` and every file
but `out/` and `target/`, as the Terminal does
([`src/lib.rs:39`](src/lib.rs#L39 "walk")), then runs the same code the
Terminal runs before a build,
[`nonos_dev::check_build`](../../userland/nonos_dev/src/check.rs#L57 "check_build")
([`src/lib.rs:28`](src/lib.rs#L28 "check_dir")).

## What it says

A folder that builds: its name and language, then the recipe digest and the
tree hash of its sources, the two values the build writes into
`out/NAME.recipe` and its receipt. Exit status 0.

A folder that does not: the line the Terminal would print, such as a
manifest line that does not read, a phrase one machine cannot tag, a
language not built on the machine, or sources past 1 MiB. Exit status 1.

## Limits

It checks what is decided before the build runs. Whether cargo then
compiles the sources, and the tags only the machine makes, are known on the
machine alone. The app name is the last part of APP_DIR, as the folder name
is on the machine.

## Check it yourself

```sh
cargo run --manifest-path tools/nonos-dev-check/Cargo.toml -- path/to/hello
cargo test --manifest-path tools/nonos-dev-check/Cargo.toml
```

The tests ([`tests/check.rs:49`](tests/check.rs#L49 "a_template_app_passes_and_what_a_build_leaves_is_not_read"),
[`tests/check.rs:65`](tests/check.rs#L65 "a_folder_the_machine_refuses_gets_the_terminal_line"))
write a template app to the host disk and check it, then a folder the
machine refuses.
