# TLS and certificate trust

How NONOS [capsules](../overview/glossary-boot-root-record.md#capsule) talk to HTTPS servers through `nonos_tls`: the protocol it speaks, how a certificate chain is checked, where the trusted roots come from, which clock the dates are read against, and what is not checked.

## Who uses it

`nonos_tls` is a `no_std` TLS 1.3 client written for NONOS. It was lifted out of the browser so that every capsule speaking TLS through it runs the same certificate check ([`userland/nonos_tls/src/lib.rs:28-39`](../../userland/nonos_tls/src/lib.rs#L28-L39 "no_std"), `no_std`). It is a library, not a service, with three ways in: `exchange` runs one request and returns the reply, `stream::connect` returns a `Stream` that stays open, and `HandshakeState` lets a caller with its own event loop drive the steps ([`userland/nonos_tls/src/lib.rs:60-64`](../../userland/nonos_tls/src/lib.rs#L60-L64 "HandshakeState"), `HandshakeState`). It runs inside the capsule that links it, and that capsule needs the `Crypto` [capability](../overview/glossary-boot-root-record.md#capability) for the random numbers and the X25519 calls the handshake makes ([`src/syscall/contract/cap_table/crypto.rs:36-40`](../../src/syscall/contract/cap_table/crypto.rs#L36-L40 "can_crypto"), `can_crypto`).

Nine capsules link it:

| Capsule | What it reaches | Entry point |
|---|---|---|
| `app.browser` | web pages | `HandshakeState::answer`, [`userland/capsule_browser/src/browser/fetch/tls/verify_and_send.rs:36`](../../userland/capsule_browser/src/browser/fetch/tls/verify_and_send.rs#L36 "answer") |
| `app.nonos_wallet` | the RPC host of the chain | `answer`, [`userland/capsule_wallet_nonos/src/wallet/net/step/exchange/check.rs:52`](../../userland/capsule_wallet_nonos/src/wallet/net/step/exchange/check.rs#L52 "answer") |
| `app.terminal` | `http` with an `https://` URL, and `git clone` | `answer`, [`userland/capsule_terminal/src/mixnet/exchange/tls_check.rs:53`](../../userland/capsule_terminal/src/mixnet/exchange/tls_check.rs#L53 "answer") |
| `app.terminal` | `git push` | `exchange`, [`userland/capsule_terminal/src/git/transport/round_trip.rs:90`](../../userland/capsule_terminal/src/git/transport/round_trip.rs#L90 "exchange") |
| `tool.model-fetch` | model files at a mirror | `connect`, [`userland/capsule_model_fetch/src/http/open.rs:45`](../../userland/capsule_model_fetch/src/http/open.rs#L45 "connect") |
| `app.audio_player` | an MP3 or WAV file at an `https://` address | `connect`, [`userland/capsule_audio_player/src/fetch/job/head.rs:54`](../../userland/capsule_audio_player/src/fetch/job/head.rs#L54 "connect") |
| `net.nym` | the [Nym mixnet](../overview/glossary-linux-personality.md#nym-mixnet) directory at `validator.nymtech.net` | `exchange`, [`userland/capsule_net_nym/src/directory_sync/fetch_at.rs:57`](../../userland/capsule_net_nym/src/directory_sync/fetch_at.rs#L57 "exchange") |
| `net.anon` | relay links, chain not checked | `connect_unauthenticated`, [`userland/capsule_net_anon/src/link/open.rs:65`](../../userland/capsule_net_anon/src/link/open.rs#L65 "connect_unauthenticated") |
| `nonos.shield` | the shield wallet RPC requests, through `shield_core` | `exchange`, [`userland/shield_core/src/net/rpc/http.rs:34`](../../userland/shield_core/src/net/rpc/http.rs#L34 "exchange") |
| `app.linux` | no TLS through this crate | `verify_rsa`, [`userland/capsule_linux/src/linux/install/auth/rsa.rs:21`](../../userland/capsule_linux/src/linux/install/auth/rsa.rs#L21 "verify_rsa") |

The Terminal `http` command, also spelled `curl`, `get` or `fetch`, sends a plain `http://` URL without TLS, on port 80 unless one is given. A URL with no scheme is taken as `https://` (`split_scheme` in [`userland/capsule_terminal/src/command/builtin/nox/http/url.rs:52-60`](../../userland/capsule_terminal/src/command/builtin/nox/http/url.rs#L52-L60 "split_scheme")). The audio player takes only `https://` addresses. A plain `http://` address, or a redirect to one, is refused, not followed (`parse` in [`userland/nonos_download/src/url.rs:37-44`](../../userland/nonos_download/src/url.rs#L37-L44 "parse"), `resolve` in [`userland/nonos_download/src/url.rs:78-82`](../../userland/nonos_download/src/url.rs#L78-L82 "resolve")).

Three paths that look similar do not use it:

- Python in the [Linux personality](../overview/glossary-linux-personality.md#linux-personality) speaks TLS with its own OpenSSL and checks peers against `/etc/ssl/cert.pem`, a copy of the same `nonos-data/cacert.pem` bundle ([`userland/linux_userland/Userland.mk:190-197`](../../userland/linux_userland/Userland.mk#L190-L197 "LINUX_USERLAND_STORE_ENTRIES"), `LINUX_USERLAND_STORE_ENTRIES`). The `openssl` program is built with the same `/etc/ssl` directory (`--openssldir` in `tools/linux-userland/openssl.sh:20`).
- Linux package installs fetch over plain HTTP, port 80 by default (`DEFAULT` in [`userland/capsule_linux/src/linux/install/limit.rs:26`](../../userland/capsule_linux/src/linux/install/limit.rs#L26 "DEFAULT")). A package is trusted because a signed index names its checksum, not because of the connection; for Alpine that is `verified` ([`userland/capsule_linux/src/linux/install/auth/package.rs:34-55`](../../userland/capsule_linux/src/linux/install/auth/package.rs#L34-L55 "verified")). The personality links `nonos_tls` only to send RSA signature checks to the crypto service through `verify_rsa`.
- `net.anon` carries a TLS 1.2 client of its own for relays that refuse TLS 1.3. It is described under [The unauthenticated path](tls-and-certificates-limits.md#the-unauthenticated-path).

## Parts

- [The handshake and what runs where](tls-and-certificates-handshake.md)
- [The chain check and where the roots come from](tls-and-certificates-chain.md)
- [The clock, the unauthenticated path, what it does not do, and tests](tls-and-certificates-limits.md)

## See also

- [Security](README.md)
- [Protections and limits](protections-and-limits.md)
- [Capsule isolation](capsule-isolation.md)
- [Randomness and cryptography](randomness-and-cryptography.md)
- [How the Nym and Tor transports are built](anonymity-transports.md)
- [Privacy networks](../using/privacy-network.md)
- [The Browser](../using/browser.md)
- [Wallet](../using/wallet.md)
- [Audio](../using/audio.md)
- [Terminal](../using/terminal.md)
- [Local AI](../using/local-ai.md)
- [The Linux personality](../userland/linux-personality.md)
- [IPC services](../userland/ipc-services.md)
- [Timers](../kernel/timers.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
- [nonos_tls source](../../userland/nonos_tls/src/lib.rs)
