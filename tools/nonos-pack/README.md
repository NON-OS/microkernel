# nonos-pack

The host tool that makes and opens `.nonos` capsule packages. A package
holds a capsule manifest, ELF, NONOS ID certificate and attestation
trailer behind the magic `NOS1`, signed with Ed25519 and ML-DSA-65
publisher seeds.

```
nonos-pack pack   --out <app.nonos> --manifest <M> --elf <E> --id-cert <C> --trailer <T> \
                  --seed ed25519=<S1> --seed mldsa65=<S2>
nonos-pack unpack --in <app.nonos> --out-dir <DIR>
nonos-pack verify --in <app.nonos>
```

- `pack` writes the container (`src/container`) and signs it (`src/sign`).
- `unpack` writes the four parts to a folder without checking them.
- `verify` checks both signatures against the publisher keys in the
  the certificate of the package. It does not check that certificate against the
  trust anchor; the kernel does that at admission.

The format itself is parsed by [core/](core/README.md), the no_std crate the
tool and its tests share.

## Build and test

```
cd tools/nonos-pack
cargo build --release --bin nonos-pack
cargo test
```

`tests/roundtrip.rs` (8 tests) packs, unpacks and verifies, and refuses
damaged packages. `tests/admission_equiv.rs` (2 tests) checks that the
parts of a packed then unpacked package still pass admission. The make build builds it as
`NONOS_PACK_BIN` (`mk/20-build.mk`), and `tools/nonos-app pack` calls it.

See [docs/build/host-tools.md](../../docs/build/host-tools.md).
