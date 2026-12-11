# nonos-pack-core

The no_std reader of the `.nonos` package format: `parse` splits a package
into its four sections (manifest, ELF, ID certificate, attestation trailer)
and `check_trailer` checks the shape of the trailer. It holds no keys and checks
no signatures; [nonos-pack](../README.md) does that on top of it.

Surface (`src/lib.rs`): `parse`, `check_trailer`, `Sections`, `PkgErr` and
`MAGIC` (`b"NOS1"`).

## Test

```
cd tools/nonos-pack/core
cargo test
```

`tests/parse_ok.rs` (3), `tests/parse_err.rs` (9) and `tests/trailer.rs` (7)
cover each accepted layout and each refusal by its `PkgErr`.

## Limits

A section is a borrowed slice of the input. Nothing is copied or allocated,
and a length that runs past the input is a refusal, never a read past it.
