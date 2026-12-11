# Build an app on this machine

Write a small program in the Terminal, build it on the machine, and run it,
holding only what its manifest says it needs. This page covers what works on
a development image today; what a release image does differently is at the
end.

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
paths and the boot command (`--rust-drive` in `tools/nonos-dev-image`).
Open the Terminal on the booted desktop and type the commands below in it.

## Start one

```
nonos dev new hello rust
```

This makes a folder `hello/` below the current one, from the Rust template:

| File | What it is |
|---|---|
| `app.manifest` | the app name, language and what it needs, in plain words |
| `Cargo.toml`, [`src/main.rs`](../../userland/nonos_dev/templates/rust/src/main.rs) | the program: it counts its runs in a file of its own |
| `.cargo/config.toml` | the NØNOS target the build compiles for |

The name is 1 to 32 lower-case letters, digits and `-`. The languages are
`rust`, `c`, `go` and `python`; only a Rust app is built on the machine
today.

## The manifest

```
name: hello
language: rust
needs: run, keep its own files
may ask for: talk to system services
```

`needs` is what the app holds from its first instruction, and must include
`run`. `may ask for` is what you may grant it later, one phrase at a time;
leave the line out when there is nothing. Each phrase stands for a fixed set
of capabilities:

| Phrase | What it allows |
|---|---|
| `run` | execute and use memory |
| `talk to system services` | send to the system services |
| `keep its own files` | read and write files in its own folder |
| `open files you choose` | open a file you pick for it |
| `use the network` | open connections |
| `show a window` | draw a window |
| `read the keyboard and mouse` | read input |
| `draw random numbers` | read the system entropy |
| `start programs` | start other programs |
| `write to the debug console` | write to the serial console |

A build tagged by this machine alone binds at most `run`,
`talk to system services` and `keep its own files`, counting both lines. A
manifest naming any other phrase is refused at build time, with the phrases
named; those need a developer root.

## Build it

```
nonos dev build hello
```

The Terminal sends the files of the folder, all but `out/` and `target/`, to a
sealed Linux run with no network (an `offline` box, see
[Run a program in a box](linux-box.md)), which runs `cargo build --release
--offline` with the toolchain on the packages drive at `/pkg`. Cargo
messages appear on the screen. When the build succeeds the Terminal writes:

| File | What it is |
|---|---|
| `out/hello` | the program |
| `out/hello.tag` | this machine tag over the program and what it needs |
| `out/hello.ceiling` | the tag over what it needs and may ask for, which a grant is checked against |
| `out/hello.recipe` | the digest of how it was built |

A build that fails, or that writes no program, leaves `out/` as it was. The
sources may total 1 MiB, and the program 1 MiB. The build needs the packages
drive with the Rust toolchain attached; without it the run says that
`cargo` is not found.

## Run it

```
nonos dev run hello
nonos dev run hello --verbose
```

The program starts on the screen of the Terminal with exactly what `needs` says,
in its own folder, which is the only place it can keep files. Anything after
the name is its arguments. A program changed since it was built, or built on
another machine, is refused: build it again.

## Grant it more

```
nonos dev grant hello talk to system services
nonos dev confirm 123456
```

`grant` asks for one phrase from `may ask for`. The console, not the
Terminal, shows a six-digit code; typing it with `confirm` grants the
phrase, so a program cannot grant itself anything by typing.

## On a release image

A release image Terminal holds neither the right to tag a program nor the
right to start one. `nonos dev build` builds, keeps nothing and says that
the Terminal holds no LocalSign; `nonos dev run` says that it holds no
ProcessSpawn. Building on a release image waits on a signer for local
builds, which is not there yet.
