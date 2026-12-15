# The std TLS proof throwaway chain

spawn_proof TLS check runs rustls over std `TcpStream` on NONOS and dials
`serve.py` on the host, at QEMU 10.0.2.2:4593. `generate.py` writes, on the
machine that runs the check, the chain it trusts and the server presents. None
of these files is committed:

| File | Holds |
|------|-------|
| `root.der` | the self-signed P-256 root, CN `NONOS-std-tls-proof-throwaway-root` |
| `leaf.der` | the one leaf it signs, for `tls-proof.std.nonos.test`, serverAuth, not a CA |
| `leaf-key.throwaway.der` | the private key of the leaf, PKCS#8 DER |
| `tls_root.der` in `userland/capsule_spawn_proof/src/` | the capsule copy of `root.der`, compiled in by its `std-tls-chain` feature |

`generate.py` writes all four; `serve.py` is the host end: TLS 1.3, the leaf
and root, a 64 KiB answer. The key of the root is never written: nothing needs to
sign under it again, and `generate.py` derives it in memory. `.gitignore`
keeps the written files out of the tree, and
`scripts/release_audit/key_material_checks.sh` allows no key under this
directory.

## Not the devnet chain

`tools/devnet/tls` is the RPC chain of the settle capsule, and its README forbids
reusing its keys. This chain is separate on purpose: its own names, its own
keys, its own feature, so neither proof can come to trust the root of the other.

## Throwaway

Both keys come from fixed labels in `generate.py`, so anyone can derive them;
they protect nothing. No release trusts this root:

- Only spawn_proof `std-tls-chain` cargo feature compiles the root in.
  `scripts/check_devnet_feature.py` fails if anything but a development
  build turns it on.
- `tools/nix/release_names.nix` fails if any release capsule holds the leaf
  name, the root name or the public key of the root.

Never use these keys for anything else, and never add this root to a trust
store outside a development image.

## Running the check

    python3 tools/std-tls/generate.py
    python3 tools/std-tls/serve.py &

then build spawn_proof with its `std-tls-chain` feature and boot a
development image with it. spawn_proof prints
`NONOS spawn proof PASS tls handshake: ...` after a TLS 1.3 handshake, a 64 KiB
answer checked byte by byte and a second handshake, for a name the leaf does
not carry, refused. With no server listening it prints a SKIP line saying so;
built without the feature, it says that instead. `generate.py --check` says
whether the files written here are still the ones it derives.
