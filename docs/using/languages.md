# Programming languages

Six language toolchains come from the Marketplace as app images, each an
Alpine package with its whole closure: C and C++ with GCC, C and C++ with
Clang, Python, JavaScript with Node.js, Go, and Rust. Each runs in the
Terminal, in a box of its own.

## Install one

Open the Linux tab of the Marketplace (type `marketplace` in the
Terminal), or install from the Terminal by its listing:

| Language | Listing | Version | Type in the Terminal |
|---|---|---|---|
| C and C++ (GCC, with binutils, make and the musl headers) | `linux.nonos-image-gcc` | 15.2.0 | `linux gcc` |
| C and C++ (Clang, with lld and gcc's runtime) | `linux.nonos-image-clang23` | 23.1.6 | `linux clang23`, which starts `clang++` |
| Python, with pip | `linux.nonos-image-python3` | 3.14.11 | `linux python3` |
| JavaScript (Node.js, with npm) | `linux.nonos-image-nodejs` | 26.15.1 | `linux nodejs` |
| Go | `linux.nonos-image-go` | 1.27.5 | `linux go` |
| Rust, with cargo | `linux.nonos-image-rust` | 1.100.1 | `linux rust`, which starts `rustc` |

```
market install linux.nonos-image-python3
linux python3 --version
```

The word after `linux` is the name of the package without
`nonos-image-`, and it runs the program the image was installed as,
with the arguments you type after it ([`userland/capsule_linux/src/linux/install/image/named.rs:22`](../../userland/capsule_linux/src/linux/install/image/named.rs#L22 "of_word"), [`userland/capsule_linux/src/linux/terminal_launch/launch.rs:43`](../../userland/capsule_linux/src/linux/terminal_launch/launch.rs#L43 "image_word")).
The Marketplace's Open types the same command into the Terminal. The
programs are listed by the signed catalogue only once the release seal
has signed them; when `market info linux.nonos-image-gcc` finds no
listing, this image's catalogue does not carry them.

Once the Python image is installed, `linux python3` starts its Python
3.14. The Python built into the image stays as `linux python3.12`
([Linux programs installed](linux-programs-installed.md)).

## What each box allows

Each box gives the program its own home, the right to start its own tools,
and the terminal, and no network ([toolchains](../market/app-images-toolchains.md)).
Node runs on the interpreter of V8 (`--jitless`), since no page is both
written and run here: programs run, slower than compiled, and WebAssembly and
the built-in `fetch`, which needs it, are missing; `node:http` works.

- No network: pip, npm, go and cargo fetch nothing, so they build only
  from what is already in the program's home.
- The home is the program's own, not yours: your files are not in it. Give
  a file to a program as its input with `<`, as
  [Linux programs: files and network](linux-programs-files-and-network.md) says:

```
linux python3 < hello.py
linux nodejs < hello.js
```

## Building in a box

A build keeps its work in the home of the program, so the home of each
toolchain image is sized for a build as it opens, from what the file store
holds on the machine: half the bytes of the store, and the names one program
may make there less the 1536 of its scratch folders, 80 MiB and 512 names on the
smallest machine and 1 GiB and 6656 names from 8 GiB of memory
([home.rs:66-78](../../userland/capsule_linux/src/linux/file/system/declared/home.rs#L66-L78 "build_home"),
[home_listings.rs:163](../../userland/capsule_linux/src/linux/app/home_listings.rs#L163 "BUILDS")).
A build past it fails with "No space left on device", and the Terminal
says once a run that the home is full, with its size and names
([files and persistence](files-persistence.md#the-home-of-a-linux-app)).

Measured on a Linux host with the images' own toolchains: cargo building
ripgrep 15.2.0 with no incremental state leaves 106 MB in 469 names; go
building a program that serves HTTP keeps 92 MB of cache in 1702 names,
and as much again of work while it builds.

- Go keeps that work in the home, not in the 16 MiB of `/tmp`, and cargo
  keeps no incremental state, which a first build in a new box pays for in
  names with nothing to reuse: each box starts with `GOTMPDIR=/root` and
  `CARGO_INCREMENTAL=0`, and a setting of your own replaces either
  ([env.rs:63-64](../../userland/capsule_linux/src/linux/env.rs#L63-L64 "GOTMPDIR")).
- The image keeps the sources of ripgrep 15.2.0, with its vendored crates,
  at `/usr/src/ripgrep-15.2.0`, read-only. Build it where it lies, into a
  folder of the home:

```
cargo build --offline --locked --manifest-path /usr/src/ripgrep-15.2.0/Cargo.toml --config /usr/src/ripgrep-15.2.0/.cargo/config.toml --target-dir rgt
linux --in rust rgt/debug/rg --version
```

## Running what you built

`linux --in IMAGE PROGRAM` starts a program in the box and the home of that
image: a path without a leading `/` is in the home, and a bare name is
looked for along the PATH, `sh` among them ([within.rs](../../userland/capsule_linux/src/linux/terminal_launch/within.rs#L99 "step_in")).

```
linux --in gcc ./hello
linux --in gcc sh
```

Every other program on NONOS carries a proof before it runs. A program a
compiler has just written has none, so the boxes of these six images alone
start one without it, and only from the folders of their own run: the home,
`/tmp` and the other private folders ([made_here.rs](../../userland/capsule_linux/src/linux/app/made_here.rs#L41 "runs_what_it_makes")).
It runs in the box that made it, which has no network, no window, no model and
none of your folders, and a build script of cargo runs the same way. A run you
hold in a box of your own with `--box` starts proved programs alone. The image
installs only after setup allows "Also software installed here".

What a program in a box prints stays in the Terminal; `> file` keeps it in
a NONOS file ([Linux programs: files and network](linux-programs-files-and-network.md)).

Not shown on a booted NONOS yet: the rows lang-c, lang-rust, lang-go and
lang-node-python of the test image build and run each language this way
and pass on what the built program printed
([rows.toml](../../tools/nonos_test_image/rows.toml)); no boot has run them
in this release. Each image was laid out and run on a Linux host, where
every compiler built and ran a hello program and cargo built a crate with
one vendored dependency offline.
