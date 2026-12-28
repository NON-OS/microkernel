# App images: building and re-pinning one

An app image is an app and its Alpine closure, cut into members and listed
by one measurement, the BLAKE3 root of its chunk list. The entry under
`nonos-data/market/images/` is unsigned: it names the measurement, the
mirror URLs and what went in. The release seal signs it and lists it in the
market index, so `index.json` and `index.bin` are never edited by hand.

## Parts

- [When the pin catches a change, the build, the size, large files, publishing](app-images-build.md)
- [LibreOffice 25.8.7.3-r5 from Alpine v3.25, and the re-pins of 7.6.7.2-r0](app-images-libreoffice.md)
- [Telegram Desktop 6.3.4-r0 from Alpine v3.23](app-images-telegram.md)
- [Toolchains](app-images-toolchains.md)
