# capsule_market

## Role

`capsule_market` is the marketplace index and install-readiness service,
`market.index`. it holds the signed catalogue the image ships, checks it
against the committed operator key, and answers what is listed and whether a
release passes the install gates. it does not fetch, download or install
anything itself; the verdict it returns is advisory to the store and the
Linux installer. the page is
[docs/using/marketplace.md](../../docs/using/marketplace.md).

```text
built-in baseline (target/market/index.bin), then /nonos/marketplace/index.bin
    |
    | load_verified: decode, serial newer, trusted operator, ed25519 signatures
    v
market.index -- list / get_app / get_release / install_ready --> store, installer
    |
    `-- MkIpcSend reply to the kernel reply endpoint
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

the capsule lists and verifies; it does not fetch, download or install, and it
holds no per-caller state. it runs no key-rotation list, speaks no network,
and its readiness verdict is advisory rather than an install authorization. it
does not re-check the bytes of a package; that is the job of the installer once it has
the file.
