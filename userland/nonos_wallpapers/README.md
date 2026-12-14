# nonos_wallpapers

`nonos_wallpapers` holds the pins of the wallpaper collection: each wallpaper slug, its offset and length in the one store entry that carries the collection, and the SHA-256 its bytes must have ([`lib.rs:17`](src/lib.rs#L17 "wallpaper")). The pins are written by `tools/nonos-wallpaper-pack` and signed into every capsule that reads them, so the device is trusted for nothing but bytes ([`pin.rs:17`](src/pin.rs#L17 "hash")). Its users are `capsule_wallpaper_catalog`, which reads wallpapers by them, `nonos_disk`, which carries the kept ones to an installed disk, and `wallpaper_catalog_proofs` (their `Cargo.toml`).

| File | Holds |
|---|---|
| [`src/pins.rs`](src/pins.rs#L23 "PINS") | four pins in catalog order, generated; do not edit |
| [`src/pin.rs`](src/pin.rs#L21 "Pin") | slug, offset, length, SHA-256 |
| [`src/lib.rs`](src/lib.rs#L36 "COLLECTION") | `/Wallpapers/collection` and [`file_path`](src/lib.rs#L39 "file_path") `/Wallpapers/<slug>.jpg` for one kept wallpaper |

A live image store carries the whole collection as one streamed entry; an installed disk carries the collection when every wallpaper was kept, else each kept one alone ([`lib.rs:19`](src/lib.rs#L19 "collection")).

Run `cargo test --manifest-path userland/nonos_wallpapers/Cargo.toml`: 0 tests here on 2026-12-14; the catalog rules are in `userland/wallpaper_catalog_proofs` (not run here). Changing a wallpaper means running the pack tool again, which rewrites `pins.rs`.
