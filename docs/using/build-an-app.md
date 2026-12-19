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
needs: run, talk to system services, keep its own files
```

`needs` is what the app holds from its first instruction, and must include
`run`. `may ask for` is what you may grant it later, one phrase at a time;
leave the line out when there is nothing. Each phrase stands for a fixed set
of capabilities:

| Phrase | What it allows |
|---|---|
| `run` | execute and use memory |
| `talk to system services` | send to the system services; a program built here reaches the file service alone |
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
named; those need a developer root. A program prints and keeps its files
through services, so a program that does either needs `talk to system
services` too: without it, the kernel ends it at its first print or file.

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
another machine, is refused: build it again. A machine whose Setup answered
`Only NONOS software` at `Installed software` runs nothing built here, and
refuses the same way; answer `Also software installed here` (step 13 of
[First boot](../install/first-boot.md)). The boot log says which of the two it was.

## Grant it more

```
nonos dev grant hello keep its own files
nonos dev confirm 123456
```

For an app whose `may ask for` lists `keep its own files`, `grant` asks for
that phrase; it asks for one phrase from `may ask for` at a time. The console, not the
Terminal, shows a six-digit code; typing it with `confirm` grants the
phrase, so a program cannot grant itself anything by typing.

## Publish it

```
nonos dev publish hello a first app
```

This lists the program `nonos dev build` made in the Agora, under
Community, as built on this machine. The words after the name are its
description. The Terminal answers:

```
nonos dev publish: approve on the screen strip: Publish hello to the Agora (Ctrl+C stops)
```

The consent strip, which the kernel draws and no app can, then shows the
app, its release and the first bytes of its digest, with a code to type
back. Nothing is signed before that code is typed: the
keyring of this machine holds the developer key, asks the kernel to show the
strip, and signs only the listing it kept for that ask, once the kernel
answers that the person approved exactly that digest
(`userland/capsule_keyring/src/devkey/flow.rs`). The kernel writes one
audit record for every answer. Approved, the Terminal prints:

```
published community.hello under Community, key 1a2b3c4d5e6f7a8b...; approve the key in the Marketplace window to install it
```

The key shown is the first bytes of the BLAKE3-256 digest of the developer
public key, the same id the Marketplace window shows. A decline, an ask
left unanswered for a minute, or Ctrl+C ends with the line that nothing of
`hello` was signed.

What the listing carries is in `userland/nonos_dev_listing`: the digests of
the program and the manifest, the capabilities in the words of the
manifest, the recipe digest of the build, the digest of its start tag, and
the proof another machine checks: `nonos dev build` writes
`out/hello.trailer` and `out/hello.root` (`userland/nonos_dev_root`), a v5
trailer that folds to a developer root for this program with exactly the
capabilities it needs and for nothing else, and the listing names that root
and the digest of the trailer. The build also writes `out/hello.receipt`,
the receipt of the build (`abi/receipt_chain.md`, `userland/nonos_dev`
`receipt.rs`), and the listing names its digest as the fourth proof anchor.
It holds what a build knows: no sealed tests, the tree hash of the sources,
the digest of the program, the recipe, no proof sources, a kind 4 admission
with the digest of the trailer, and no quote, since a build quotes no
machine. A receipt check (`userland/nonos_receipt_check`) passes its first
six steps and refuses the quote step by name, so nothing is shown as quoted.
`nonos dev publish` refuses a build without a receipt, and a program
changed since its build: the listing names the digest of `out/hello`, so
publish first checks that the trailer folds to the developer root for
exactly that file, as an importing machine does, and asks nothing when it
does not (`nonos dev publish: hello/out/hello is not the program its
trailer proves; build it again`).

On a development image with a TPM, `nonos dev publish` first has the
keyring ask the kernel to quote that receipt (ADR 0003,
`adr/0003-publish-time-quote.md`). The kernel quotes only a program it
started in this boot with exactly the capabilities of its tag, so run
`nonos dev run hello` first. The quote goes in as link 7, and the listing
names the digest of the quoted receipt as its fourth anchor. The strip
then ends its line with ", with a TPM quote: its clock links its apps.",
since the TPM clock in the quote links the apps published from this
machine while it stays on. Once the person approves, the Terminal writes
the quoted receipt to `out/hello.receipt`, then lists
(`userland/capsule_terminal/src/command/builtin/dev/publish_quote.rs`).
Publishing the same build again, with a new description say, needs no new
build: publish reads that file with link 7 emptied, which gives back the
receipt of the build byte for byte, and has it quoted afresh. A
receipt check shows step 7 as "quoted at publish, key not certified": no
certificate names the key, so it is the word of the publisher, held to the
receipt. The developer key is derived from the machine key, which a TPM
holds, so a machine with no TPM has no developer key and lists nothing. The
Terminal says:

```
nonos dev publish: no TPM here; the developer key is bound to a TPM, so nothing is listed
```

The Marketplace window does not install the
listing until the key is trusted there. Starting an installed local app
from the window goes through the Terminal (`userland/nonos_terminal_start`),
so the kernel checks the start tag as it does for `nonos dev run`.

## Install it on another machine

A publish quoted by a TPM also writes the sealed listing to
`out/hello.listing`. To install the app on a second development machine,
copy the folder `hello` with its four files under `out/` (`hello`,
`hello.trailer`, `hello.receipt`, `hello.listing`) into the home folder
there, and type:

```
nonos dev import hello
```

The Terminal hands the listing to the market, which keeps it unready
until the key is trusted in the Marketplace window. Enter on it then asks
the Terminal to start it. The Terminal verifies the listing under the key
it names and checks the three files against it
(`userland/nonos_dev_release_check`); a refusal shows as its sentence in
the window, and nothing is enrolled. A release that passes goes to the
kernel strip, which shows the name, the release, the capabilities and the
developer root. Once the person approves there, the Terminal starts the
program in the release form, under the root just enrolled
(`userland/capsule_terminal/src/command/builtin/dev/start_release.rs`).
A folder built on the machine always starts as built there. This path is
proved by host tests; it has not yet been run on two booted machines.

## On a release image

A release image Terminal holds neither the right to tag a program nor the
right to start one. `nonos dev build` builds, keeps nothing and says that
the Terminal holds no LocalSign; `nonos dev run` says that it holds no
ProcessSpawn. Building on a release image waits on a signer for local
builds, which is not there yet. A release keyring holds no developer key,
so `nonos dev publish` says there is none.
