# App images: building and re-pinning one

An app image is an app and its Alpine closure, cut into members and listed
by one measurement, the BLAKE3 root of its chunk list. The entry under
`nonos-data/market/images/` is unsigned: it names the measurement, the
mirror URLs and what went in. The release seal signs it and lists it in the
market index, so `index.json` and `index.bin` are never edited by hand.

## When the pin catches a change

The measurement moves when any input moves:

- Alpine serves other bytes for a package in the closure: a new revision,
  or a package rebuilt under the same version, whose signed index then
  names a new checksum;
- the pack tool cuts a package at other places, because the size a pack
  takes changed (`tools/nonos_market_catalogue/pack_size.py`, which follows
  the device pack format);
- the files the image ships, or the caches of GTK, change;
- a file the NONOS image itself carries in its Linux tree (the "linux"
  group of `tools/nix/store.json`) is in the closure, or stops being one:
  the device refuses any package that would replace one of those files
  (`install/place/check.rs`) and fails the whole install, so the image is
  built without that entry, said by name as `<package>: <path> left out:
  the NONOS image carries it` (`tools/nonos_linux_pack/image_carried.py`).

The build is still reproducible: the same signed indexes, the same tools,
the same command and the same shipped files give the same bytes on any
host. Re-pinning is building it again and committing the new entry.

## The build

Run it in the dev shell, so `b3sum` is on the PATH; without it the hash
falls back to `tools/nonos_linux_pack/blake3.py`, which is correct and takes
hours on an image this size.

```
cd tools
python3 -m nonos_linux_pack image --package libreoffice \
  --with font-noto --with font-liberation \
  --mask 'WAYLAND FILES_HOME FILES_USER EXEC' \
  --program /usr/lib/libreoffice/program/soffice.bin \
  --files ../userland/capsule_market/image-files/libreoffice \
  --out OUT --cache CACHE
```

Nothing in the closure of LibreOffice depends on a font, so the two `--with`
lines are part of the recipe: without them the image has no fonts and
draws no text. The shipped files are the Work path of LibreOffice,
`$(home)/Documents`, in a registry file under its share/registry
(`nonos-files-20be4d6acbd6e3c2`).

OUT gets `<measurement>.image`, `<measurement>.chunks` and
`<measurement>.json`. Copy the JSON over
`nonos-data/market/images/linux.nonos-image-libreoffice.json` and check the
diff: the measurement, the URLs, `image_size`, `list_size` and the members
of the package that changed, and nothing else. The `box`, and its
`program_blake3` above all, must not move unless the program did. Then run
`python3 -m unittest nonos_market_catalogue.test_image_index
nonos_market_catalogue.test_image_listing` in `tools`.

## The size

The device takes an image up to 1 GiB (`nonos_app_image` MAX_IMAGE) and
fetches it in 4 MiB chunks. An image is kept no larger than the one the
mirror already serves for it, so a re-pin never asks more of the content
host.

## Files larger than a pack

A package is placed as packs, one store object each, and a store object
holds 64 MiB. A package larger than that is cut between its files into
several members (`<package>.p2`, `<package>.p3`...), and a single file no
member can hold, such as the library of LLVM, is cut into pieces:

- each piece is a tar entry of the path of the file, after a pax record
  `NONOS.piece=<number> <count> <at> <whole> <digest>`, the digest the first
  16 bytes of the whole file BLAKE3 (`tools/nonos_linux_pack/image_pieces.py`);
- every piece but the last is whole 4 KiB pages, sized so a member holding
  it alone is one pack, and two pieces of one file never share a member;
- the device packs each piece as a file of a version 3 pack, which records
  where it sits in the whole (`nonos_linux_pack` piece.rs), serves the whole
  from every pack that holds a piece of it once they make one whole, and
  vouches for the whole once its last piece is in.

An image with a piece is version 2 (`nonos_app_image` VERSION_PIECES), and
its entry is `nonos.app-image-entry.v2` with `"image_version": 2`. A device
that does not place pieces refuses such an image whole, and the device
places a piece only from such an image: an apk or a version 1 image
member carrying the record is refused. An image with no piece is version 1,
byte for byte what it was, so no measurement moves.

The listed package may be cut too: the member carrying its `--program` goes
first, as the member the device places under the name of the listing, and its
other parts follow it. A listed package that needs more than one member and
names no program, or whose program would be cut into pieces, is refused.

A library is mapped executable only whole, up to the 256 MiB a run reads a
program in (`capsule_linux` program_max.rs), which the shared library of LLVM is
inside; a larger one is installed and read, and is not vouched.

## Publishing a new image

Place `<measurement>.image` and `<measurement>.chunks` on the package mirror
under `linux/`, then seal: the seal signs the new entry and lists it.

## LibreOffice 7.6.7.2-r0, re-pinned 2026-11-05

`libreoffice-common-7.6.7.2-r0` is the same package it was (signed checksum
`Q13CgsPJoBlpw31hVP96ZL64r/7u8=`, 158896374 bytes, 342937600 installed). What
changed is the pack format: since the per-page digest change a NONOSPK2 pack carries a 16-byte
digest for each 4 KiB page and starts each file of a page or more on a page,
and `pack_size.py` counts that. libreoffice-common is cut into six members,
each the most its 64 MiB pack holds, so the larger count moves the cuts
after its second member. Cutting the package of the today with `pack_size.py` as it
was before that change gives exactly the six cuts of the old entry; with it
as it is now, the old third and fifth members no longer fit. The package
list is the same 245, and every other member, the shipped files among
them, has the size it had. Two independent builds from the same inputs
gave byte-identical images, 0030b1a5..., matching the committed entry.

| | before | after |
|---|---|---|
| measurement | `7d7092f2…b92049` | `0030b1a5…1ed258` |
| image | 225333756 bytes | 225047900 bytes |
| members | 252 | 252 |
| chunk list | 1760 bytes | 1760 bytes |

## LibreOffice 7.6.7.2-r0, re-pinned again 2026-11-05

0030b1a5 never installed. On a development guest with the image served
by `tools/nonos-mirror-relay --content`, every chunk came and verified,
then the install failed at python3, a package of the closure:
`[LINUX] python3: refused member usr/bin/python3: the image carries it,
or a file under it; nothing of it is written`. The NONOS image carries
its own `/usr/bin/python3`. The image is now built without that one
symlink; Alpine `python3.12` and `libpython3.12.so.1.0`, which
LibreOffice loads, stay. Every other member is the one it was, and the
Telegram image built the same way comes out as its pin, 720f7756..., as
its closure holds none of the files of the image.

| | before | after |
|---|---|---|
| measurement | `0030b1a5…1ed258` | `21c53553…b68538` |
| image | 225047900 bytes | 225048892 bytes |
| members | 252 | 252 |
| chunk list | 1760 bytes | 1760 bytes |

## Toolchains

The language toolchains an agent builds with ship as app images, each in a
box with the home folder, the right to start its own programs and a
terminal, and no network: a build fetches nothing, so pip and npm install
only what is already on the machine. The box of Node adds JIT, which V8 needs.
Each is built as above, from `tools`, with b3sum on the PATH:

```
python3 -m nonos_linux_pack image --package gcc --with g++ --with musl-dev \
  --with binutils --with make --mask 'FILES_HOME EXEC TTY' --program /usr/bin/gcc \
  --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package python3 --with py3-pip \
  --mask 'FILES_HOME EXEC TTY' --program /usr/bin/python3.12 --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package nodejs --with npm \
  --mask 'FILES_HOME EXEC TTY JIT' --program /usr/bin/node --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package go --with musl-dev --with binutils \
  --with gcc --mask 'FILES_HOME EXEC TTY' --program /usr/lib/go/bin/go --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package rust --with cargo --with musl-dev \
  --with gcc --mask 'FILES_HOME EXEC TTY' --program /usr/bin/rustc --out OUT --cache CACHE
python3 -m nonos_linux_pack image --package clang17 --with lld --with musl-dev \
  --with binutils --mask 'FILES_HOME EXEC TTY' --program /usr/lib/llvm17/bin/clang++ \
  --out OUT --cache CACHE
```

| Listing | Release | Image | Packages |
|---|---|---|---|
| `linux.nonos-image-gcc` | 13.2.1_git20240309-r1 | 38904643 bytes | 18 |
| `linux.nonos-image-python3` | 3.12.13-r0 | 18175691 bytes | 29 |
| `linux.nonos-image-nodejs` | 20.15.1-r0 | 18112733 bytes | 16 |
| `linux.nonos-image-go` | 1.22.10-r0 | 69533175 bytes | 16 |
| `linux.nonos-image-rust` | 1.78.0-r1 | 209924236 bytes | 32 |
| `linux.nonos-image-clang17` | 17.0.6-r1 | 101711877 bytes | 28 |

`go` is larger than one pack, so the image cuts it into three members, the
one carrying `go` first. Rust and the images of Clang carry LLVM library
(`libLLVM-17.so`, 150047768 bytes, three pieces), and Clang also
`libclang-cpp.so.17` (82443488 bytes, two pieces), in pieces (see "Files
larger than a pack"), so they are version 2 and only a device that places
pieces installs them; both are inside the 256 MiB a run maps executable. Clang
box names `clang++`: `clang-17` is the same bytes, and the device binds the
first path carrying them.
