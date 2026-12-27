# App images: the LibreOffice re-pins

This page records the move of LibreOffice to Alpine v3.25 and the two
re-pins of LibreOffice 7.6.7.2-r0 on 2026-11-05, and what changed each time.

## LibreOffice 25.8.7.3-r5, from Alpine v3.25

LibreOffice is built from Alpine v3.25, the newest stable release, as the
toolchains are ([toolchains](app-images-toolchains.md)), rather than from
the 7.6 series v3.20 still carries. Upstream ended 7.6 in 2024. The recipe
is the one on [the build page](app-images-build.md), with `--release v3.25`. The image again leaves out
`/usr/bin/python3`, which the NONOS image carries, and keeps
`libpython3.14.so.1.0`, which LibreOffice loads.

| | 7.6.7.2-r0 | 25.8.7.3-r5 |
|---|---|---|
| measurement | `21c53553…b68538` | `4ed8c773…09ce13` ([entry](../../nonos-data/market/images/linux.nonos-image-libreoffice.json#L7 "measurement")) |
| image | 225048892 bytes | 323791411 bytes |
| packages | 245 | 309 |
| image version | 1 | 2 (files larger than a pack, `libLLVM.so.23.1` among them, in pieces) |

Laid out on a Linux host with `python3 -m nonos_linux_pack unpack` and run
in a chroot, `soffice.bin --headless` names itself 25.8.7.3, writes a text
file out as a PDF and a CSV file as an xlsx workbook. A listing of it is
signed by the operator when the image is sealed, like every release of
the catalogue.

## LibreOffice 7.6.7.2-r0, re-pinned 2026-11-05

`libreoffice-common-7.6.7.2-r0` is the same package it was (signed checksum
`Q13CgsPJoBlpw31hVP96ZL64r/7u8=`, 158896374 bytes, 342937600 installed). What
changed is the pack format: since the per-page digest change a NONOSPK2 pack carries a 16-byte
digest for each 4 KiB page and starts each file of a page or more on a page,
and `pack_size.py` counts that ([pack_size.py](../../tools/nonos_market_catalogue/pack_size.py#L36 "PAGE")). libreoffice-common is cut into six members,
each the most its 64 MiB pack holds, so the larger count moves the cuts
after its second member. Cutting the package of today with `pack_size.py` as it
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
symlink; the Alpine `python3.12` and `libpython3.12.so.1.0`, which
LibreOffice loads, stay. Every other member is the one it was, and the
Telegram image built the same way comes out as its pin, 720f7756..., as
its closure holds none of the image files.

| | before | after |
|---|---|---|
| measurement | `0030b1a5…1ed258` | `21c53553…b68538` ([entry](../../nonos-data/market/images/linux.nonos-image-libreoffice.json#L7 "measurement")) |
| image | 225047900 bytes | 225048892 bytes |
| members | 252 | 252 |
| chunk list | 1760 bytes | 1760 bytes |
