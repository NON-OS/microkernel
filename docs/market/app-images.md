# App images: building and re-pinning one

An app image is an app and its Alpine closure, cut into members and listed
by one measurement, the BLAKE3 root of its chunk list. The entry under
`nonos-data/market/images/` is unsigned: it names the measurement, the
mirror URLs and what went in. The release seal signs it and lists it in the
market index, so `index.json` and `index.bin` are never edited by hand.

## Parts

- [When the pin catches a change, the build, the size, large files, publishing](app-images-build.md)
- [LibreOffice 7.6.7.2-r0, re-pinned twice on 2026-11-05](app-images-libreoffice.md)
- [Toolchains](app-images-toolchains.md)
