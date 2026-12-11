# The TLS root of the local test chain (P5)

The settle capsule of a development image (a `devnet` build) and its wallet
(a `dev-chain` build, the network Local dev chain) dial
`rpc.devnet.nonos.test` directly at 10.0.2.100, port 443, over TLS. These
files let the boot lane answer it in front of a local node.

| File | Holds |
|------|-------|
| `root.der` | the self-signed P-256 root, CN `NONOS-devnet-throwaway-root` |
| `root_subject.der`, `root_spki.der` | its SubjectDN and public key, as nonos_tls compiles them in |
| `leaf.der` | the one leaf it signs, for `rpc.devnet.nonos.test` |
| `root-key.throwaway.der`, `leaf-key.throwaway.der` | both private keys, PKCS#8 DER |
| `other-leaf.der`, `client-leaf.der`, `noeku-leaf.der`, `ca-leaf.der`, `inter.der`, `inter-leaf.der` | certificates the key signs of the root that nonos_tls must refuse (`refusals.py`); never served |

## Public on purpose

Both keys are throwaway and committed so that anyone can stand up the
proxy. They are derived from fixed labels in `generate.py`, so anyone can
also derive them; they protect nothing. A release never trusts this root:
nonos_tls compiles it in only with its `devnet` feature, which only the
development capsule set turns on (`scripts/check_devnet_feature.py`), and
the release-names check (`tools/nix/release_names.nix`) fails if a release
capsule holds the root name or the hash of its key.

Since anyone can sign under the root, even a development build takes it for
one chain only (`userland/nonos_tls/src/roots/dev_anchor.rs`): a leaf for
`rpc.devnet.nonos.test` exactly, stating serverAuth, not a CA, signed by
the root itself and served alone or with the root. A leaf for any other
name, such as `other-leaf.der` for `rpc.mainnet.example`, is refused; the
tests in `userland/tls_proofs/src/tests/dev_root_*.rs` prove each case.

Never reuse these keys for anything else, and never add this root to a
trust store outside a development image.

## Regenerating

`python3 tools/devnet/tls/generate.py` writes the same bytes on every run;
`--check` says whether the committed files are still those. Changing the
root means changing `userland/nonos_tls/src/roots/dev.rs` with it; its test
in tls_proofs fails until the hash there matches `root_spki.der`.

## The proxy

`nix run .#qemu -- --dev-chain [PORT]` is the proxy: QEMU forwards
10.0.2.100:443, and that address alone, to `tools/nonos_qemu/dev_chain.py`,
which serves this chain over TLS 1.3 and carries the stream to the node at
127.0.0.1:PORT, 8545 unless named (`nox/vyper/docs/operations.md`).

Another proxy takes PEM:

    openssl x509 -inform DER -in leaf.der > /tmp/devnet-chain.pem
    openssl x509 -inform DER -in root.der >> /tmp/devnet-chain.pem
    openssl pkey -inform DER -in leaf-key.throwaway.der > /tmp/devnet-leaf-key.pem

Then serve TLS 1.3 with that chain and key where the guest reaches
10.0.2.100:443, and forward the plain stream to the node RPC port.
