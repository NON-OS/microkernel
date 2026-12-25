# Build an app on this machine

Write a small program in the Terminal, build it on the machine, and run it,
holding only what its manifest says it needs. This page covers what works on
a development image today; what a release image does differently is at the
end.

## Parts

- [The manifest](build-an-app-manifest.md)
- [Publish it](build-an-app-publish.md)
- [Install it on another machine, and on a release image](build-an-app-other-machines.md)

## What you need

A development image, booted with the Rust toolchain on a packages drive at
`/pkg`. From the source tree:

```
tools/nonos-dev-image --rust-drive
nix run .#qemu -- --image target/dev/tree/target/release/qemu-dev/nonos.img \
    --package-drive target/dev/tree/target/dev/pkg-rust.img
```

The first command builds the image and packs the toolchain and the pip wheel
as a drive signed with the throwaway anchor of that image, then prints both
paths and the boot command (`--rust-drive`, [`tools/nonos_dev_image/cli.py:46`](../../tools/nonos_dev_image/cli.py#L46 "--rust-drive"), [drive.py:23](../../tools/nonos_dev_image/drive.py#L23 "rust_drive")).
Open the Terminal on the booted desktop and type the commands below in it.

## Start one

```
nonos dev new hello rust
```

This makes a folder `hello/` below the current one, from the Rust template ([scaffold.rs:31](../../userland/nonos_dev/src/scaffold.rs#L31 "scaffold")):

| File | What it is |
|---|---|
| `app.manifest` | the app name, language and what it needs, in plain words |
| `Cargo.toml`, [`src/main.rs`](../../userland/nonos_dev/templates/rust/src/main.rs) | the program: it counts its runs in a file of its own |
| `.cargo/config.toml` | the NØNOS target the build compiles for |

The name is 1 to 32 lower-case letters, digits and `-` ([manifest.rs:39](../../userland/nonos_dev/src/manifest.rs#L39 "NAME_MAX"), [manifest.rs:105](../../userland/nonos_dev/src/manifest.rs#L105 "is_ascii_lowercase")). The languages are
`rust`, `c`, `go` and `python` ([lang.rs:22](../../userland/nonos_dev/src/lang.rs#L22-L25 "Rust")); only a Rust app is built on the machine
today ([build.rs:56](../../userland/nonos_dev/src/build.rs#L56 "rust one is")).

## Build it

```
nonos dev build hello
```

The Terminal sends the files of the folder, all but `out/` and `target/` ([build.rs:41](../../userland/nonos_dev/src/build.rs#L41 "target/")), to a
sealed Linux run with no network (an `offline` box ([build.rs:17](../../userland/nonos_dev/src/build.rs#L17 "offline")), see
[Run a program in a box](linux-box.md)), which runs `cargo build --release
--offline` ([recipe.rs:62](../../userland/nonos_dev/src/recipe.rs#L62 "cargo")) with the toolchain on the packages drive at `/pkg` ([build.rs:36](../../userland/nonos_dev/src/build.rs#L36 "TOOLCHAIN_BIN")). Cargo
messages appear on the screen. When the build succeeds the Terminal writes ([layout.rs:36](../../userland/nonos_dev/src/layout.rs#L36-L47 "tag")):

| File | What it is |
|---|---|
| `out/hello` | the program |
| `out/hello.tag` | this machine tag over the program and what it needs |
| `out/hello.ceiling` | the tag over what it needs and may ask for, which a grant is checked against |
| `out/hello.recipe` | the digest of how it was built |

A build that fails, or that writes no program, leaves `out/` as it was ([built.rs:21](../../userland/capsule_terminal/src/command/builtin/dev/built.rs#L21-L22 "keeps nothing")). The
sources may total 1 MiB ([build.rs:32](../../userland/nonos_dev/src/build.rs#L32 "SOURCES_MAX")). The build needs the packages
drive with the Rust toolchain attached; without it the run stops before it
unpacks anything and says that the toolchain is missing and how to make and
attach the drive
([`build.rs:88`](../../userland/nonos_dev/src/build.rs#L88 "exit 127")).

## See what it proves

```
nonos dev prove hello
```

The Terminal reads what the build left under `out/` and checks it as
`nonos dev publish` and an importing machine do, changing nothing
([`prove.rs:59`](../../userland/capsule_terminal/src/command/builtin/dev/prove.rs#L59 "proven")).
It says that the trailer folds to the developer root for exactly this
program and the capabilities its manifest needs, that the receipt names
this program, its recipe and this trailer, and what is not proven: how
many sealed tests the receipt holds, and whether it carries a TPM quote
([`proven.rs:39`](../../userland/nonos_dev_release_check/src/proven.rs#L39 "proven")).
The fold is a hash path checked in the clear, not a zero-knowledge proof,
and the line says so. A program changed since its build, or a receipt of
another build, gets a line of its own and nothing is said proven.

## Run it

```
nonos dev run hello
nonos dev run hello --verbose
```

The program starts on the screen of the Terminal with exactly what `needs` says,
in its own folder, which is the only place it can keep files. Anything after
the name is its arguments. A program changed since it was built, or built on
another machine, is refused: build it again. A machine whose Setup answered
`Only NØNOS software` at `Installed software` runs nothing built here, and
refuses the same way ([`userland/nonos_dev/src/start.rs:80`](../../userland/nonos_dev/src/start.rs#L80 "Installed software")); answer `Also software installed here` (step 13 of
[First boot](../install/first-boot.md)). The boot log says which of the two it was.

If the app is refused something you can grant, the Terminal says so when the app
ends, names what the app wanted, and gives the `nonos dev grant` and `nonos dev
confirm` commands that allow it; if the manifest does not list that phrase under
`may ask for`, it says to add it there and build again
([dev_refused.rs:88](../../userland/capsule_terminal/src/jobs/dev_refused.rs#L88 "said")).

## Grant it more

```
nonos dev grant hello keep its own files
nonos dev confirm 123456
```

For an app whose `may ask for` lists `keep its own files`, `grant` asks for
that phrase; it asks for one phrase from `may ask for` at a time ([grant.rs:37](../../userland/nonos_dev/src/grant.rs#L37 "may ask for")). The console, not the
Terminal, shows a six-digit code ([consent.rs:28](../../src/security/dev_grants/consent.rs#L28-L29 "Six digits")); typing it with `confirm` grants the
phrase, so a program cannot grant itself anything by typing.
