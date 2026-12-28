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
with the arguments you type after it ([named.rs:21](../../userland/capsule_linux/src/linux/install/image/named.rs#L21 "of_word"), [launch.rs:39](../../userland/capsule_linux/src/linux/terminal_launch/launch.rs#L39 "image_word")).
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
Node's box also allows the compiling engine of V8.

- No network: pip, npm, go and cargo fetch nothing, so they build only
  from what is already in the program's home.
- The home is the program's own, not yours: your files are not in it. Give
  a file to a program as its input with `<`, as
  [Linux programs: files and network](linux-programs-files-and-network.md) says:

```
linux python3 < hello.py
linux nodejs < hello.js
```

Not tested on NONOS in this release: each image was laid out and run on a
Linux host, where every compiler built and ran a hello program and cargo
built a crate with one vendored dependency offline.
