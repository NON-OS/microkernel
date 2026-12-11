# A Linux wallet reaches its node over Tor and Nym, under KVM

- **Run:** development images and the 0.9.3 release seal, booted under KVM (8 GiB guest) on the Standard profile; `market install linux.monero`, then `monero-wallet-cli` against a Monero node. On development images the installer fetches Alpine packages from the relay on the QEMU host, dialled directly (`docs/build/dev-mirror.md`), so an "installed" there says nothing about the real mirror; the real-mirror runs below do. No seed was captured.
- **Result:**

| Image | Route | What the serial log shows |
|---|---|---|
| Development, wallet fixes | Nym | installed with the install heap `of 327680 KiB`; the wallet asked for node.moneroworld.com:18089 and every exit answered with a 67-byte connection error |
| Development, wallet fixes | Tor, chosen at setup | installed; 57 streams ended RESOLVEFAILED for the dead name, then 3 `[ANON] stream connected` after `set_daemon xmr-node.cakewallet.com:18081`; the wallet window showed "Starting refresh..." climbing |
| Development, wallet fixes | Nym, listing node xmr-node.cakewallet.com:18081 | installed; 3321 `[SOCKS5] exit answered` lines as the wallet syncs |
| Development, `get_robust_list` served | Nym, listing node | installed; on reopening the wallet file: "Opened wallet", no ring database error, "Refreshed 3171087/3793858", syncing over SSL |
| Development, a `linux` run typed during the install | Nym | the run ends, and the install finishes |
| The 0.9.3 release seal, real mirror | Nym | the install ended with `[EXIT] code=5 app.linux.install`, or `code=134` with nothing typed |
| Development, real mirror (dl-cdn.alpinelinux.org) | Nym chosen; installs go over Tor | both indexes whole on one stream, then six package GETs on streams opened three at a time, none with a whole 200 reply; the pin refuses the empty package (code 5) |
| The same image | Tor | five GETs with no whole reply; one stream alone carried the 24.7 MB package, then code 134 in the 160 MiB heap |

`[EXIT] code=5129556 app.linux.term` is 0x4E4554, "NET": the terminal role asking for its network twin, as designed.

## Why the real-mirror installs failed

Every install goes over Tor, whatever route was chosen. The route_link frames name no stream, and both proxies key such a conversation on the pid of the caller, so a capsule holds one stream through each at a time. The install window opened three streams for one installer, each took the conversation from the one before, and no package GET was answered. The window now holds one GET at a time and reuses its stream (`get/window_room.rs`, WIDTH 1, held by `capsule_linux_proofs` `install_window_tests.rs`, where WIDTH 2 fails two tests). On the release seal the installer could also read its arguments before they were set and size its heap for a program (160 MiB) rather than an install (320 MiB); with the spawn fix every install runs at `of 327680 KiB`.

## The dead node name

node.moneroworld.com no longer resolves (NXDOMAIN on 28 October 2026). Tor exits reported it as RESOLVEFAILED and Nym network requesters as a 67-byte connection error, which these trees logged by size alone; the SOCKS5 line now names the class of a refusal (dns, policy, timeout, refused, unreachable, other), never its text. The node of the listing, xmr-node.cakewallet.com:18081, resolves, and the wallet syncs from it over both routes. The published Nym exit policy accepts `*:12000-65535` and lists 18080, 18081 and 18089.

## Not shown

- A real-mirror install over Nym and Tor with one GET at a time.
- On every wallet open the first refresh fails with "net.socks5 sent an answer this cannot read", and the next connects.
