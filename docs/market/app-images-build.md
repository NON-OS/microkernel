# App images: building one

This page covers what to do when the pin catches a change, the build itself,
the size of an image, files larger than a pack, and publishing.

## When the pin catches a change

The measurement moves when any input moves:

- Alpine serves other bytes for a package in the closure: a new revision,
  or a package rebuilt under the same version, whose signed index then
  names a new checksum;
- the pack tool cuts a package at other places, because the size a pack
  takes changed ([pack_size.py](../../tools/nonos_market_catalogue/pack_size.py#L28 "MAX_PACK"), which follows
  the device pack format);
- the files the image ships, or the GTK caches, change;
- a file the NONOS image itself carries in its Linux tree (the "linux"
  group of [`tools/nix/store.json:219`](../../tools/nix/store.json#L219 "linux")) is in the closure, or stops being one:
  the device refuses any package that would replace one of those files
  ([install/place/check.rs](../../userland/capsule_linux/src/linux/install/place/check.rs#L52 "member_refused")) and fails the whole install, so the image is
  built without that entry, said by name as `<package>: <path> left out:
  the NONOS image carries it` ([image_build.py](../../tools/nonos_linux_pack/image_build.py#L68 "print"), [`tools/nonos_linux_pack/image_carried.py:72`](../../tools/nonos_linux_pack/image_carried.py#L72 "tar")).

The build is still reproducible: the same signed indexes, the same tools,
the same command and the same shipped files give the same bytes on any
host. Re-pinning is building it again and committing the new entry.

## The build

Run it in the dev shell, so `b3sum` is on the PATH; without it the hash
falls back to `tools/nonos_linux_pack/blake3.py` ([image_hash.py](../../tools/nonos_linux_pack/image_hash.py#L28 "b3sum")), which is correct and takes
hours on an image this size.

```
cd tools
python3 -m nonos_linux_pack image --package libreoffice --release v3.25 \
  --with font-noto --with font-liberation \
  --mask 'WAYLAND FILES_HOME FILES_USER EXEC' \
  --program /usr/lib/libreoffice/program/soffice.bin \
  --files ../userland/capsule_market/image-files/libreoffice \
  --out OUT --cache CACHE
```

The flags are those of [image_cli.py](../../tools/nonos_linux_pack/image_cli.py#L38 "add_argument").
Nothing in the closure of LibreOffice depends on a font, so the two `--with`
lines are part of the recipe: without them the image has no fonts and
draws no text. The shipped files are the LibreOffice Work path,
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

The device takes an image up to 1 GiB ([nonos_app_image](../../userland/nonos_app_image/src/format.rs#L38 "MAX_IMAGE")) and
fetches it in 4 MiB chunks ([image_cli.py](../../tools/nonos_linux_pack/image_cli.py#L35 "CHUNK")). A re-pin within one Alpine release keeps
an image the size it was; a move to a newer release changes the size, and
the page of the image says by how much.

## Files larger than a pack

A package is placed as packs, one store object each, and a store object
holds 64 MiB ([format.rs](../../userland/nonos_linux_pack/src/format.rs#L47 "MAX_PACK")). A package larger than that is cut between its files into
several members (`<package>.p2`, `<package>.p3`...), and a single file no
member can hold, such as the LLVM library, is cut into pieces:

- each piece is a tar entry of the path of the file, after a pax record
  `NONOS.piece=<number> <count> <at> <whole> <digest>`, the digest the first
  16 bytes of the BLAKE3 of the whole file ([image_pieces.py](../../tools/nonos_linux_pack/image_pieces.py#L77 "whole"));
- every piece but the last is whole 4 KiB pages, sized so a member holding
  it alone is one pack, and two pieces of one file never share a member;
- the device packs each piece as a file of a version 3 pack, which records
  where it sits in the whole ([piece.rs](../../userland/nonos_linux_pack/src/piece.rs#L63 "read")), serves the whole
  from every pack that holds a piece of it once they make one whole, and
  vouches for the whole once its last piece is in.

An image with a piece is version 2 ([nonos_app_image](../../userland/nonos_app_image/src/format.rs#L28 "VERSION_PIECES")), and
its entry is `nonos.app-image-entry.v2` ([image_entry.py](../../tools/nonos_linux_pack/image_entry.py#L26 "FORMAT_PIECES")) with `"image_version": 2`. A device
that does not place pieces refuses such an image whole, and the device
places a piece only from such an image: an apk or a version 1 image
member carrying the record is refused. An image with no piece is version 1,
byte for byte what it was, so no measurement moves.

The listed package may be cut too: the member carrying its `--program` goes
first, as the member the device places under the name of the listing, and its
other parts follow it. A listed package that needs more than one member and
names no program, or whose program would be cut into pieces, is refused.

A library is mapped executable only whole, up to the 256 MiB a run reads a
program in (`capsule_linux` program_max.rs), which the LLVM shared library is
inside; a larger one is installed and read, and is not vouched.

## Publishing a new image

Run `tools/nonos-mirror-folder` and push its `pages/`: the chunk list goes
under `linux/`, and each chunk of the image is a file of its own, named by
its BLAKE3 ([the mirror on GitHub Pages](mirror-pages.md)). Then seal: the
seal signs the new entry and lists it.

## The whole mirror folder

`tools/nonos-mirror-folder --out DIR` makes every file the NONOS mirror
serves in `DIR/linux`, and lays from them the sites to push in `DIR/pages`
([the mirror on GitHub Pages](mirror-pages.md)): each app image by its command above,
the same flags as a table ([make.py](../../tools/nonos_mirror_folder/make.py#L35 "IMAGES")), and each
source content from the cache the seal reads, a folder given with
`--sources`, or, for SimpleX, the release of upstream. It then holds every file
to its pin: a content tar by the BLAKE3 the sources lock gives, a chunk list
by the measurement its entry gives, and an image by the measurement of the
chunk list its own bytes give ([main.py](../../tools/nonos_mirror_folder/main.py#L29 "checked")).
Each file that is missing or off its pin is named with the command that
makes it, and a file no pin names is named so it is left out of the copy.
An image or a content the committed signed index
(`nonos-data/market/index.json`) still lists, after a newer entry or lock
replaced it, is wanted too, held to its pin and the size its signed release
states, and never made again: it is named to be kept from the copy the
mirror serves, until the seal signs the release that replaced it ([`tools/nonos_mirror_folder/pins.py:71`](../../tools/nonos_mirror_folder/pins.py#L71 "signed")).
`--check` makes nothing. The DarkFi contents come from
`tools/nonos-darkfi-contents` ([DarkFi](../using/darkfi.md)). Pushing
`DIR/pages` is a publish, which the owner does.

`--keep-alpine` also keeps the Alpine packages the images are built from:
both signed indexes and every `.apk` an image entry names, under
`DIR/alpine/<release>/<branch>/x86_64/`, as Alpine lays its tree out, one
tree for each release an image is built from. Each kept
package is held to the size and checksum the kept signed index gives it
([alpine.py](../../tools/nonos_mirror_folder/alpine.py#L82 "problems")). Alpine drops a version from its CDN once a
newer one replaces it; `--alpine-mirror file://DIR/alpine` then builds the
same images from the kept tree alone.

`--kept-alpine URL` mixes the two for an image held to its committed
entry: each version the entry pins comes from Alpine's signed index of
today, and one Alpine no longer lists from the kept tree at `URL`, whose
own signed index is verified under the same pinned keys. No version the
entry does not pin enters the build, one that neither index lists is
named and stops it, and the run says in one line which packages came
from the kept tree ([image_pinned.py](../../tools/nonos_linux_pack/image_pinned.py#L62 "pinned")).

`--drift` makes nothing: it compares every package an image entry pins
with Alpine's signed index of today and names each that drifted, with its
pin and what Alpine lists now, ending non-zero unless every pin holds
([drift.py](../../tools/nonos_mirror_folder/drift.py#L102 "report")). The nightly run
does this each day, so a pin is moved, or kept, before a build needs it.

`--source-cache target/src-cache` also places each pinned source file the
capsule builds fetched under `DIR/sources/`, named by its sha256, which
`DIR/pages` serves as the builds ask the mirror for it ([sources.py](../../tools/nonos_mirror_folder/sources.py#L40 "copied")).
A build fetches each such file with `tools/nonos-source-fetch`: from the
mirror first, then each upstream URL, then the source cache its earlier
fetches filled, and it takes no file whose sha256 is not the pinned one
([nonos_source_fetch](../../tools/nonos_source_fetch/__init__.py#L127 "fetch")).
