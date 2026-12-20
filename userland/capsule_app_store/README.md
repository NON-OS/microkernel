# capsule_app_store

`app_store` is the marketplace window, titled "NØNOS Marketplace". It shows the catalogue the
market capsule serves on `market.index`, filtered into NONOS, Linux and Community tabs, and for the
selected listing shows its publisher, release, and each install gate as a sentence, passing or
failing. It is for a desktop user browsing what can be installed. It holds no install or payment
logic of its own: it displays the answers of the market and asks the kernel to queue an install.
A release that names `this machine` as its validator (a local listing of a developer key the
person trusted) reads `Published and signed on this machine` on the catalogue gate and `You
trusted this developer key on this machine` on the validation gate, not the operator sentences.
The card of every `community.` listing has a `Developer key` row: BLAKE3-256 of the signing key
in 64 lowercase hex digits, in groups of four (`src/store/developer_key.rs`), the id the trust
prompt names.
When that release is vouched for, the card adds `Built on this machine`: a `Recipe` row and a
`Start tag` row, proof anchors 0 and 1 of the release as `OP_GET_RELEASE` now carries them, in the
same groups of four, and the sentence that the kernel checks the start tag at every start
(`src/store/built_here.rs`); an anchor absent or zero has no row.
A release that names proof anchors gets one line on whether bonded machines rebuilt these exact
bytes elsewhere, as `reproduced(anchor, package hash)` on NoxReleaseRegistry says through
`OP_GET_REBUILT`: rebuilt, not rebuilt, not read yet, or withdrawn when a jury refuted its claim,
asked again while unread (`src/store/rebuilt.rs`). A withdrawn release is not installed: the
market answers `INSTALL_READY` not ready for it, on the path the kernel asks.
`t` on a listing vouched for asks the shell to raise the prompt that stops trusting its developer
key (`OP_ASK_UNTRUST_KEY`, `src/store/trust_send.rs`), to rotate a key or one that was lost.

## Role

A `no_std` application on `nonos_app_skeleton` (`src/main.rs` calls `nonos_app_skeleton::run`
with `store::Store::new`). The kernel embeds it under `nonos-capsule-app-store` through the mirror
at `src/userspace/capsule_app_store/`. That feature is in `microkernel-desktop-base`, so the
standard desktop images carry the window and the offline desktop does not. The page is
[docs/using/marketplace.md](../../docs/using/marketplace.md).

## Parts

- [Capabilities and the interface](docs/interface.md)
- [State and privacy, build and test, and what is not done yet](docs/build.md)
