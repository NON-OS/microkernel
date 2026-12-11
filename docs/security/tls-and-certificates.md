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
- `net.anon` carries a TLS 1.2 client of its own for relays that refuse TLS 1.3. It is described under [The unauthenticated path](#the-unauthenticated-path).

## The handshake

The client speaks TLS 1.3 and nothing older. `supported_versions` names only `TLS13`, 0x0304 ([`userland/nonos_tls/src/ext_versions.rs:19-23`](../../userland/nonos_tls/src/ext_versions.rs#L19-L23 "TLS13"), `ext_versions`), and a ServerHello that does not name it in that extension is refused (`parse_exts` in [`userland/nonos_tls/src/server_hello.rs:46-65`](../../userland/nonos_tls/src/server_hello.rs#L46-L65 "parse_exts")).

The ClientHello carries:

- Two cipher suites, in this order: `TLS_CHACHA20_POLY1305_SHA256` (0x1303), then `TLS_AES_128_GCM_SHA256` (0x1301) ([`userland/nonos_tls/src/client_hello.rs:36-38`](../../userland/nonos_tls/src/client_hello.rs#L36-L38 "SUITE_CHACHA20_SHA256"), `SUITE_CHACHA20_SHA256`).
- Two groups, X25519 then secp256r1, with a key share for each, so a server that takes either answers at once (`ext_keyshare` in [`userland/nonos_tls/src/ext_keyshare.rs:26-36`](../../userland/nonos_tls/src/ext_keyshare.rs#L26-L36 "ext_keyshare")). The source gives the reason for P-256: relays of the Tor lineage, those of the [Tor network](../overview/glossary-stark-proof.md#tor-network) among them, answer ECDHE over P-256 alone (`ext_groups` in [`userland/nonos_tls/src/ext_groups.rs:25-31`](../../userland/nonos_tls/src/ext_groups.rs#L25-L31 "ext_groups")).
- Five signature schemes, the ones the verifier handles: `rsa_pss_rsae_sha256` (0x0804), `rsa_pss_rsae_sha384` (0x0805), `ecdsa_secp256r1_sha256` (0x0403), `ecdsa_secp384r1_sha384` (0x0503) and `rsa_pkcs1_sha256` (0x0401) (`ext_sigalgs` in [`userland/nonos_tls/src/ext_sigalgs.rs:21-33`](../../userland/nonos_tls/src/ext_sigalgs.rs#L21-L33 "ext_sigalgs")).
- SNI with the host name, in the clear (`ext_sni` in [`userland/nonos_tls/src/ext_sni.rs:21-28`](../../userland/nonos_tls/src/ext_sni.rs#L21-L28 "ext_sni")).

Those four extensions and `supported_versions`, added by `ext_versions`, are the whole list ([`userland/nonos_tls/src/client_hello.rs:42-47`](../../userland/nonos_tls/src/client_hello.rs#L42-L47 "ext_versions")). There is no ALPN, no pre-shared key, no OCSP status request and no Encrypted Client Hello, so anyone on the path between the client and the server can read the host name.

The ServerHello must pick one of the two suites with null compression (`key_share` in [`userland/nonos_tls/src/server_hello.rs:24-44`](../../userland/nonos_tls/src/server_hello.rs#L24-L44 "key_share")). Its key share must be in an offered group at the length of that group, and a P-256 point must be the 65-byte uncompressed form (`parse` in [`userland/nonos_tls/src/server_share.rs:34-51`](../../userland/nonos_tls/src/server_share.rs#L34-L51 "parse")).

A HelloRetryRequest is recognised by its fixed random, `HELLO_RETRY_RANDOM` ([`userland/nonos_tls/src/hello_retry.rs:24-32`](../../userland/nonos_tls/src/hello_retry.rs#L24-L32 "HELLO_RETRY_RANDOM")), and ends the handshake. No second ClientHello is sent. `exchange` and `connect` return `SessionError::RetryUnsupported` ([`userland/nonos_tls/src/session/start.rs:37-40`](../../userland/nonos_tls/src/session/start.rs#L37-L40 "RetryUnsupported")), and the browser, the wallet and the Terminal end the request. The hello already carries a share for both groups it offers, so a retry for a group would name one this client lacks. A retry sent for any other reason ends the handshake the same way.

The server encrypted flight is read in order (`scan` in [`userland/nonos_tls/src/scan_server_finished.rs:25-62`](../../userland/nonos_tls/src/scan_server_finished.rs#L25-L62 "scan")):

1. A CertificateRequest may come once, before the server Certificate. The client answers it with an empty Certificate, so it never presents one (`certificate_request` in [`userland/nonos_tls/src/scan_request.rs:28-47`](../../userland/nonos_tls/src/scan_request.rs#L28-L47 "certificate_request"), `empty_certificate` in [`userland/nonos_tls/src/handshake_state/empty_certificate.rs:23-32`](../../userland/nonos_tls/src/handshake_state/empty_certificate.rs#L23-L32 "empty_certificate")).
2. One Certificate. A second one, or one after the signature, is refused (`certificate` in [`userland/nonos_tls/src/scan_messages.rs:34-45`](../../userland/nonos_tls/src/scan_messages.rs#L34-L45 "certificate")). With a host named, the chain walk below runs here.
3. CertificateVerify must verify with the key of the leaf over the transcript so far (`certificate_verify` in [`userland/nonos_tls/src/scan_messages.rs:51-64`](../../userland/nonos_tls/src/scan_messages.rs#L51-L64 "certificate_verify")).
4. Finished counts only after a CertificateVerify has verified, and its MAC is compared in constant time (`verify` in [`userland/nonos_tls/src/finished_verify.rs:22-30`](../../userland/nonos_tls/src/finished_verify.rs#L22-L30 "verify")).

The request is sealed only after the chain, CertificateVerify and Finished have all passed, so a refused server never receives it (`answer` in [`userland/nonos_tls/src/handshake_state/answer.rs:57-70`](../../userland/nonos_tls/src/handshake_state/answer.rs#L57-L70 "answer")). `exchange` sends one request per connection and returns the decrypted reply; `stream::connect` returns a `Stream` that stays open.

| Limit | Value | Code |
|---|---|---|
| Handshake flight, `exchange` | 128 KiB | `MAX_FLIGHT`, [`userland/nonos_tls/src/session/within.rs:32`](../../userland/nonos_tls/src/session/within.rs#L32 "MAX_FLIGHT") |
| Handshake flight, `stream::connect` | 128 KiB | `FLIGHT_MAX`, [`userland/nonos_tls/src/stream/limits.rs:26`](../../userland/nonos_tls/src/stream/limits.rs#L26 "FLIGHT_MAX") |
| Silence allowed during the handshake, `exchange` | 4 s | `QUIET_MS`, [`userland/nonos_tls/src/session/flight.rs:28`](../../userland/nonos_tls/src/session/flight.rs#L28 "QUIET_MS") |
| Silence allowed during the handshake, `stream::connect` | 8 s | `QUIET_MS`, [`userland/nonos_tls/src/stream/gather.rs:29`](../../userland/nonos_tls/src/stream/gather.rs#L29 "QUIET_MS") |
| Protected record body | 2^14 + 256 bytes | `CIPHERTEXT_MAX`, [`userland/nonos_tls/src/record_open.rs:22`](../../userland/nonos_tls/src/record_open.rs#L22 "CIPHERTEXT_MAX") |
| Decrypted record | 2^14 + 1 bytes | `PLAINTEXT_MAX`, [`userland/nonos_tls/src/record_open.rs:24`](../../userland/nonos_tls/src/record_open.rs#L24 "PLAINTEXT_MAX") |
| Received bytes a `Stream` buffers before decrypting | 256 KiB | `PARTIAL_MAX`, [`userland/nonos_tls/src/stream/limits.rs:24`](../../userland/nonos_tls/src/stream/limits.rs#L24 "PARTIAL_MAX") |
| Certificates in one chain | 10 | `MAX_CHAIN`, [`userland/nonos_tls/src/chain_walk.rs:20`](../../userland/nonos_tls/src/chain_walk.rs#L20 "MAX_CHAIN") |

A record over a size limit, or one that does not decrypt, ends the reading, and nothing after it is believed. `exchange` returns the reply up to that record (`feed` in [`userland/nonos_tls/src/stream/types.rs:37-57`](../../userland/nonos_tls/src/stream/types.rs#L37-L57 "Stream")); a `Stream` marks itself done (`absorb` in [`userland/nonos_tls/src/stream/absorb.rs:25-57`](../../userland/nonos_tls/src/stream/absorb.rs#L25-L57 "absorb")). A `Stream` whose unread bytes would pass `PARTIAL_MAX` returns `SessionError::TooLarge` (`read` in [`userland/nonos_tls/src/stream/io.rs:52-57`](../../userland/nonos_tls/src/stream/io.rs#L52-L57 "TooLarge")).

## What runs where

```mermaid
flowchart LR
    APP["calling capsule"] --> SRV["server"]
    APP -->|"CryptoX25519Public, CryptoX25519Shared"| K["kernel"]
    K -->|"ops 14, 15"| POOL["crypto_pool"]
    APP -->|"ops 18, 19, 21"| POOL
```

In the calling capsule: the SHA-256 transcript hash (`Transcript` in [`userland/nonos_tls/src/transcript.rs:29-32`](../../userland/nonos_tls/src/transcript.rs#L29-L32 "Transcript")), HKDF and HMAC for the key schedule (`extract` in [`userland/nonos_tls/src/hkdf.rs:28-35`](../../userland/nonos_tls/src/hkdf.rs#L28-L35 "extract")), the P-256 key pair and agreement (`generate` and `shared` in [`userland/nonos_tls/src/p256_share.rs:55-65`](../../userland/nonos_tls/src/p256_share.rs#L55-L65 "shared")) and both record ciphers (`seal` in [`userland/nonos_tls/src/record_seal.rs:22-48`](../../userland/nonos_tls/src/record_seal.rs#L22-L48 "seal")). These touch secrets that already live in the memory of the caller.

Through the kernel: the X25519 key pair and agreement are the `CryptoX25519Public` and `CryptoX25519Shared` system calls (`agree` in [`userland/nonos_tls/src/server_keys.rs:48-59`](../../userland/nonos_tls/src/server_keys.rs#L48-L59 "agree")). The kernel checks the `Crypto` bit and forwards them to the crypto capsule as operations 14 and 15 (`handle_x25519_shared` in [`src/syscall/dispatch/crypto/primitives/ecdh.rs:42-57`](../../src/syscall/dispatch/crypto/primitives/ecdh.rs#L42-L57 "handle_x25519_shared"), `OP_X25519_SHARED` in [`src/security/crypto_capsule/client/x25519_shared.rs:25`](../../src/security/crypto_capsule/client/x25519_shared.rs#L25 "OP_X25519_SHARED")). The X25519 private key is drawn in the caller and passed in on both calls, so the kernel and the crypto capsule see it. Random bytes come from the `CryptoRandom` system call (`crypto_random` in [`userland/nonos_tls/src/client_flight.rs:24-32`](../../userland/nonos_tls/src/client_flight.rs#L24-L32 "client_flight")).

In `crypto_pool`: every signature check. The caller looks the service up by name and keeps the port (`crypto_port` in [`userland/nonos_tls/src/crypto_port.rs:47-62`](../../userland/nonos_tls/src/crypto_port.rs#L47-L62 "crypto_port")) and calls it over IPC: operation 18 for ECDSA P-256, 19 for ECDSA P-384 and 21 for RSA (`OP_RSA_VERIFY` in [`userland/capsule_crypto/src/protocol/primitives.rs:24-31`](../../userland/capsule_crypto/src/protocol/primitives.rs#L24-L31 "OP_RSA_VERIFY")). `crypto_pool` is the service [endpoint](../overview/glossary-dma-pool.md#endpoint) of `capsule_crypto` on port 4102 (`CAPSULE_SERVICE_ENDPOINT` in [`userland/capsule_crypto/Capsule.mk:13`](../../userland/capsule_crypto/Capsule.mk#L13 "CAPSULE_SERVICE_ENDPOINT")).

ChaCha20-Poly1305 comes from the `chacha20poly1305` crate ([`userland/nonos_tls/src/chacha_record.rs:21-26`](../../userland/nonos_tls/src/chacha_record.rs#L21-L26 "chacha20poly1305"), `ChaCha20Poly1305`). AES-128-GCM is written in the crate. Its block cipher indexes a 256-byte S-box with state bytes (`SBOX` in [`userland/nonos_tls/src/aes_gcm/aes128.rs:20`](../../userland/nonos_tls/src/aes_gcm/aes128.rs#L20 "SBOX")), and its GHASH branches on each bit of its input (`gf_mul` in [`userland/nonos_tls/src/aes_gcm/ghash.rs:20-26`](../../userland/nonos_tls/src/aes_gcm/ghash.rs#L20-L26 "gf_mul")). Lookups and branches that follow secret data can leak through cache timing; the crate makes no constant-time claim for this path. The server chooses the suite, and the client lists ChaCha20-Poly1305 first.

## The chain check

`verify_chain` runs on the server Certificate message, for the host the caller asked for, at the clock reading the caller passes ([`userland/nonos_tls/src/chain_walk.rs:29-36`](../../userland/nonos_tls/src/chain_walk.rs#L29-L36 "verify_chain"), `verify_chain`). Anything it cannot parse refuses the chain.

```mermaid
flowchart TD
    A["Certificate message"] --> B{"1 to MAX_CHAIN certificates"}
    B -->|"no"| R["refuse"]
    B -->|"yes"| C{"leaf: cert_dns_match and cert_valid_now"}
    C -->|"no"| R
    C -->|"yes"| D{"each link: verify_link, cert_valid_now, cert_is_ca"}
    D -->|"no"| R
    D -->|"yes"| E{"top key pinned: is_trusted_spki_hash"}
    E -->|"yes"| T["trusted"]
    E -->|"no"| F{"root by issuer: find_spki_by_subject, verify_link"}
    F -->|"yes"| T
    F -->|"no"| R
```

1. The message must hold 1 to `MAX_CHAIN`, ten, certificates. A longer list is refused before any signature is checked ([`userland/nonos_tls/src/chain_walk.rs:20-36`](../../userland/nonos_tls/src/chain_walk.rs#L20-L36 "MAX_CHAIN"), `MAX_CHAIN`).
2. The leaf must name the host (`cert_dns_match`) and be inside its validity window (`cert_valid_now`) ([`userland/nonos_tls/src/chain_walk.rs:38-45`](../../userland/nonos_tls/src/chain_walk.rs#L38-L45 "cert_valid_now")).
3. Each certificate must be signed by the next one up (`verify_link`), and that issuer must be inside its own window and be a CA (`cert_is_ca`) ([`userland/nonos_tls/src/chain_walk.rs:57-74`](../../userland/nonos_tls/src/chain_walk.rs#L57-L74 "cert_is_ca")).
4. The top certificate is trusted if the SHA-256 of its key is pinned (`is_trusted_spki_hash`). Otherwise the store is searched for a root whose subject equals the issuer of the top certificate (`find_spki_by_subject`), and the signature of the top certificate must verify under the key of that root (`anchor` in [`userland/nonos_tls/src/chain_anchor.rs:22-37`](../../userland/nonos_tls/src/chain_anchor.rs#L22-L37 "anchor")). A `devnet` build asks its throwaway local root first, which answers only for the name of the local RPC and no for every other name before any signature is checked ([`userland/nonos_tls/src/chain_walk.rs:66-72`](../../userland/nonos_tls/src/chain_walk.rs#L66-L72 "devnet")); no release builds `devnet` (`scripts/check_devnet_feature.py`). If none of these holds, the chain is refused.

Names. `matches` finds subjectAltName by walking the extension list of the certificate, not by searching its bytes, so a name planted in a public key is never read ([`userland/nonos_tls/src/cert_dns_match.rs:30-58`](../../userland/nonos_tls/src/cert_dns_match.rs#L30-L58 "matches"), `matches`). Only dNSName entries count, compared without regard to ASCII case. A `*.` wildcard covers exactly one leftmost label (`wildcard` in [`userland/nonos_tls/src/cert_dns_match.rs:59-69`](../../userland/nonos_tls/src/cert_dns_match.rs#L59-L69 "wildcard")). There is no fallback to the common name of the subject, and iPAddress entries are not read, so a host given as an address fails unless a dNSName spells it out.

Dates. A certificate is valid when notBefore is at or before the clock and notAfter at or after it, both read as `YYYYMMDDhhmmss` numbers (`cert_valid_now` in [`userland/nonos_tls/src/cert_valid_now.rs:17-34`](../../userland/nonos_tls/src/cert_valid_now.rs#L17-L34 "cert_valid_now")). Only times ending in `Z` are read, and a UTCTime year below 50 is 20xx (`cert_time_value` in [`userland/nonos_tls/src/cert_time_value.rs:17-36`](../../userland/nonos_tls/src/cert_time_value.rs#L17-L36 "cert_time_value")).

Authority. An issuer needs basicConstraints with cA true. When it carries keyUsage, keyCertSign must be set. Absent or unreadable constraints deny (`cert_is_ca` in [`userland/nonos_tls/src/cert_is_ca.rs:31-45`](../../userland/nonos_tls/src/cert_is_ca.rs#L31-L45 "cert_is_ca")).

Signatures on certificates. ECDSA P-256 with SHA-256, ECDSA P-384 with SHA-384, RSA PKCS#1 v1.5 with SHA-256 or SHA-384, and RSASSA-PSS are accepted (`verify_link` in [`userland/nonos_tls/src/verify_link/link.rs:21-36`](../../userland/nonos_tls/src/verify_link/link.rs#L21-L36 "verify_link")). RSASSA-PSS is checked as SHA-256 without reading its parameters (`RsaPssSha256` in [`userland/nonos_tls/src/cert_sig_alg.rs:44-47`](../../userland/nonos_tls/src/cert_sig_alg.rs#L44-L47 "RsaPssSha256")). RSA with SHA-512 and every other algorithm are refused.

Not checked. The walk reads three extensions, basicConstraints, keyUsage and subjectAltName (`OID_BASIC_CONSTRAINTS` in [`userland/nonos_tls/src/cert_is_ca.rs:18-21`](../../userland/nonos_tls/src/cert_is_ca.rs#L18-L21 "OID_BASIC_CONSTRAINTS")). Name constraints, path length limits, extended key usage and unknown critical extensions are not read. A root found by subject lends its key and nothing else: the store holds no dates, so the expiry of a root is not checked (`STORE` in [`userland/nonos_tls/src/roots/store.rs:24-31`](../../userland/nonos_tls/src/roots/store.rs#L24-L31 "STORE")). There is no revocation check of any kind.

When a chain is refused, `cert_problem` names the first finding for the error message: `NameMismatch`, `Expired`, `NotYetValid`, `UnknownIssuer` or `Unreadable`. It runs after the refusal and decides nothing (`CertProblem` in [`userland/nonos_tls/src/cert_problem.rs:22-36`](../../userland/nonos_tls/src/cert_problem.rs#L22-L36 "CertProblem")). The browser words an expired certificate as `certificate expired: the certificate of the site has expired, or this machine clock is wrong` and adds the clock reading (`sentence` in [`userland/capsule_browser/src/browser/fetch/tls_reason.rs:49-68`](../../userland/capsule_browser/src/browser/fetch/tls_reason.rs#L49-L68 "sentence")).

## Where the roots come from

Two tables are compiled into the crate, under `userland/nonos_tls/src/roots`:

- `store.bin` holds 145 records, each the subject of a root and its SubjectPublicKeyInfo, generated from `nonos-data/cacert.pem` (`find_spki_by_subject` in [`userland/nonos_tls/src/roots/store.rs:33-49`](../../userland/nonos_tls/src/roots/store.rs#L33-L49 "find_spki_by_subject")). Every record matches a certificate in that bundle byte for byte, and the bundle holds 145 certificates. This is the issuer lookup in step 4.
- 129 pinned SHA-256 hashes of SubjectPublicKeyInfo: four generated chunks of 32 and one extra, ISRG Root X2, added by hand (`EXTRA_ROOTS` in [`userland/nonos_tls/src/roots/extra.rs:28-31`](../../userland/nonos_tls/src/roots/extra.rs#L28-L31 "EXTRA_ROOTS")). This is the pinned test in step 4 (`is_trusted_spki_hash` in [`userland/nonos_tls/src/roots/lookup.rs:19-25`](../../userland/nonos_tls/src/roots/lookup.rs#L19-L25 "is_trusted_spki_hash")).

The bundle is the root list of Mozilla in the PEM form [curl publishes](https://curl.se/docs/caextract.html). Run from the repository root:

```sh
grep -c 'BEGIN CERTIFICATE' nonos-data/cacert.pem
sed -n 4p nonos-data/cacert.pem
```

```text
145
## Certificate data from Mozilla last updated on: Wed Feb 11 18:26:30 2026 GMT
```

The two tables are not the same list. When the key of every certificate in the bundle is hashed, 98 of the 129 pinned hashes match one and 31 match none. `extract_root_cas.py` names two of those 31: `GlobalSign Root CA R1` and `Baltimore CyberTrust Root` (`STORE_GROUPS` in [`nonos-utils/extract_root_cas.py:37-95`](../../nonos-utils/extract_root_cas.py#L37-L95 "STORE_GROUPS")), and `generate_ca_store.py` lists the second as excluded (`EXCLUDED` in [`nonos-utils/generate_ca_store.py:22-29`](../../nonos-utils/generate_ca_store.py#L22-L29 "EXCLUDED")). The bundle holds neither. A server whose top certificate carries one of the 31 keys is still anchored by the hash. The 47 roots in the bundle without a pinned hash anchor through the issuer lookup.

No tool in this tree writes `store.bin` or the chunk tables. The list of committed binaries classes `store.bin` as `generated`, an output of a tool in this repository ([`scripts/baselines/prebuilt.txt:4-10`](../../scripts/baselines/prebuilt.txt#L4-L10 "generated"), `generated`), yet nothing here produces it. `generate_ca_store.py` writes one Rust file per root around a `TrustedRootCa` type that `nonos_tls` does not have (`generate_ca_file` in [`nonos-utils/generate_ca_store.py:196-216`](../../nonos-utils/generate_ca_store.py#L196-L216 "generate_ca_file")). `extract_root_cas.py` writes `TrustedRootCa` tables too, one file per group, into a `generated_store` directory beside itself (`out_dir` in [`nonos-utils/extract_root_cas.py:566`](../../nonos-utils/extract_root_cas.py#L566 "out_dir")). Files of that shape sit in `nonos-data/generated_store`, and nothing builds them. Anyone can check the tables against the bundle, as above, but no script at this commit regenerates them.

The bundle itself is pinned. `check_prebuilt.py` refuses an `upstream` file whose SHA-256 differs from its line in `scripts/baselines/upstream.sha256` ([`scripts/check_prebuilt.py:58-59`](../../scripts/check_prebuilt.py#L58-L59 "upstream"), `upstream`), and `nonos-data/cacert.pem` is classed `upstream` ([`scripts/baselines/prebuilt.txt:14`](../../scripts/baselines/prebuilt.txt#L14 "upstream")). At this commit the SHA-256 of `nonos-data/cacert.pem` matches its line in `scripts/baselines/upstream.sha256`.

## The clock

Callers read the clock with `rtc_now`. It asks the kernel for the hardware clock with `mk_time_rtc` and packs it as `YYYYMMDDhhmmss`. When the clock cannot be read it returns zero ([`userland/nonos_tls/src/rtc_now.rs:20-37`](../../userland/nonos_tls/src/rtc_now.rs#L20-L37 "YYYYMMDDhhmmss"), `rtc_now`). The wallet reads the clock the same way through its own copy, `rtc_stamp`, which answers `None` instead ([`userland/capsule_wallet_nonos/src/wallet/net/rtc_stamp.rs:19-32`](../../userland/capsule_wallet_nonos/src/wallet/net/rtc_stamp.rs#L19-L32 "rtc_stamp"), `rtc_stamp`).

A zero clock refuses every chain, since no notBefore is at or before zero. When the leaf names the host, the reason `cert_problem` gives is `NotYetValid`, not `Expired` (`window_problem` in [`userland/nonos_tls/src/cert_problem.rs:85-96`](../../userland/nonos_tls/src/cert_problem.rs#L85-L96 "window_problem")). The comment on `rtc_now` says expired; `cert_problem` says not yet valid.

`MkTimeRtc` reads the battery-backed clock on every call (`sys_time_rtc` in [`src/syscall/microkernel/time/rtc.rs:35-55`](../../src/syscall/microkernel/time/rtc.rs#L35-L55 "sys_time_rtc")). On x86_64 that is the CMOS clock, and `unix_timestamp` always returns a value there ([`src/arch/wall_clock.rs:29-31`](../../src/arch/wall_clock.rs#L29-L31 "unix_timestamp"), `unix_timestamp`). On aarch64 it is a PL031 at the address the device tree names, and a board without one gives no reading (`BASE` in [`src/syscall/microkernel/time/rtc.rs:35-36`](../../src/syscall/microkernel/time/rtc.rs#L35-L36 "sys_time_rtc")). On riscv64 the answer is always `None` ([`src/arch/wall_clock.rs:29-30`](../../src/arch/wall_clock.rs#L29-L30 "unix_timestamp")). Where there is no clock, every chain is refused. The CMOS reading is converted to Unix seconds with no zone offset (`read_unix_timestamp` in [`src/arch/x86_64/time/rtc/read.rs:107-112`](../../src/arch/x86_64/time/rtc/read.rs#L107-L112 "read_unix_timestamp")), so it is read as UTC. A machine that keeps local time in its clock is off by its zone offset.

The desktop image has no network time. The time client, `net.ntp.client`, is compiled in by the feature its `CAPSULE_FEATURE` names, `nonos-capsule-net-ntp` ([`userland/capsule_net_ntp/Capsule.mk:9`](../../userland/capsule_net_ntp/Capsule.mk#L9 "CAPSULE_FEATURE")), and of the kernel feature sets only `microkernel-net-ntp` lists it. `make` builds `microkernel-full-gui`, which does not include it (`Cargo.toml:627-647`, `make`). Where the time client does run, `MkTimeAdjust` moves only the millisecond clock (`sys_time_adjust` in [`src/syscall/microkernel/time/read.rs:46-53`](../../src/syscall/microkernel/time/read.rs#L46-L53 "sys_time_adjust")), so certificates are still read against the hardware clock.

Nothing in NONOS sets the hardware clock. `write_rtc` exists, and nothing outside its own module calls it (`write_rtc` in [`src/arch/x86_64/time/rtc/write.rs:29`](../../src/arch/x86_64/time/rtc/write.rs#L29 "write_rtc")). A clock that is wrong has to be set outside NONOS, in UTC. To see what NONOS reads, run this in the Terminal. It prints the same clock, marked UTC, or `date: clock unavailable` (`run` in [`userland/capsule_terminal/src/command/builtin/nox/date.rs:22-45`](../../userland/capsule_terminal/src/command/builtin/nox/date.rs#L22-L45 "run")):

```text
date
```

Not tested in this release.

What callers do when the clock cannot be read:

- The shield refuses before the handshake, with `no clock to check the certificate against` (`run` in `userland/shield_core/src/net/tor/tls.rs:45-50`).
- The wallet refuses with a message that starts `this machine clock could not be read` (`NO_CLOCK` in [`userland/capsule_wallet_nonos/src/wallet/net/step/exchange/said.rs:34-35`](../../userland/capsule_wallet_nonos/src/wallet/net/step/exchange/said.rs#L34-L35 "NO_CLOCK")).
- The browser runs the walk with zero and shows the refusal with `the clock could not be read` in place of the clock reading (`clock` in [`userland/capsule_browser/src/browser/fetch/tls_reason.rs:79-82`](../../userland/capsule_browser/src/browser/fetch/tls_reason.rs#L79-L82 "clock")).
- The Terminal, the model download, the audio player and `net.nym` pass zero to the walk, which refuses every chain.

The Python dates come from the clock the personality answers for Linux programs, `mk_time_millis` (`now_ms` in [`userland/capsule_linux/src/linux/call/clock.rs:37-46`](../../userland/capsule_linux/src/linux/call/clock.rs#L37-L46 "now_ms")). The kernel anchors that clock at boot to the time in the [boot handoff](../overview/glossary-amnesic-boot.md#boot-handoff), or to the hardware clock when the handoff carries none (`resolve_epoch_ms` in [`src/sys/clock/core/init.rs:45-51`](../../src/sys/clock/core/init.rs#L45-L51 "resolve_epoch_ms")). The loader fills the handoff from the firmware `GetTime`, read as UTC (`get_uefi_time_epoch` in [`nonos-bootloader/src/handoff/timing.rs:25-48`](../../nonos-bootloader/src/handoff/timing.rs#L25-L48 "get_uefi_time_epoch")). On the desktop image, with no network time, a wrong firmware clock breaks the Python certificate checks too.

## The unauthenticated path

`stream::connect_unauthenticated` and `server_complete_unauthenticated` finish a handshake without `verify_chain` (`server_complete_unauthenticated` in [`userland/nonos_tls/src/server_complete/entry.rs:37-42`](../../userland/nonos_tls/src/server_complete/entry.rs#L37-L42 "server_complete_unauthenticated")). CertificateVerify and Finished are still checked, so the peer proves it holds the key of the leaf it sent. Nothing ties that key to a name: the caller must do that itself (`settle` in [`userland/nonos_tls/src/stream/settle.rs:35-55`](../../userland/nonos_tls/src/stream/settle.rs#L35-L55 "settle")).

`net.anon` is the only caller, for links to relays of the Tor network, whose certificates are not expected to chain to a public root (`connect_unauthenticated` in [`userland/nonos_tls/src/stream/connect.rs:36-40`](../../userland/nonos_tls/src/stream/connect.rs#L36-L40 "connect_unauthenticated")). The SNI it sends is the address of the relay, so no fixed name marks a NONOS client (`userland/capsule_net_anon/src/link/open.rs:45-52`, `connect_unauthenticated`). After the handshake, `bind` reads the CERTS cell of the relay. It checks that the identity key the consensus published signed a signing key, that the signing key certifies the SHA-256 of exactly the TLS leaf this handshake received, and that neither certificate has expired (`bind` in `userland/capsule_net_anon/src/link/bind/verify.rs:26-57`).

`net.anon` also carries the only TLS 1.2 client among the NONOS capsules, `tls12`; Linux programs built on OpenSSL bring their own. It is tried once, on a fresh connection, only when a relay answers the TLS 1.3 hello with `handshake_failure` (40) or `protocol_version` (70) (`refuses_tls13` in [`userland/capsule_net_anon/src/link/fallback.rs:28-30`](../../userland/capsule_net_anon/src/link/fallback.rs#L28-L30 "refuses_tls13")). It offers ECDHE over P-256 with ChaCha20-Poly1305 or AES-256-GCM, refuses a server whose random carries the TLS 1.3 downgrade mark, and binds the certificate of the relay through the same CERTS cell ([`userland/capsule_net_anon/src/link/tls12/mod.rs:59-61`](../../userland/capsule_net_anon/src/link/tls12/mod.rs#L59-L61 "Tls12Error"), `Tls12Error`). `nonos_tls` itself has no downgrade path.

## What it does not do

- No TLS 1.2 or older. The browser says `This site only speaks TLS 1.2, which this browser does not support yet.` (`Tls12Only` in [`userland/capsule_browser/src/browser/fetch/tls_reason.rs:51-53`](../../userland/capsule_browser/src/browser/fetch/tls_reason.rs#L51-L53 "Tls12Only")).
- No HelloRetryRequest: the handshake ends instead.
- No session resumption, pre-shared keys or 0-RTT. A NewSessionTicket is read past and dropped (`take` in `userland/nonos_tls/src/app_reader.rs:67-72`).
- No client certificates. A CertificateRequest gets an empty Certificate.
- No revocation: no OCSP, no CRL and no stapled status.
- No KeyUpdate. A `Stream` ends at one (`KEY_UPDATE` in [`userland/nonos_tls/src/stream/dispatch.rs:34-39`](../../userland/nonos_tls/src/stream/dispatch.rs#L34-L39 "KEY_UPDATE")).
- No ALPN and no Encrypted Client Hello.
- No `rsa_pss_rsae_sha512` and no RSA with SHA-512 on certificates.
- No name constraints, path length limits or extended key usage.
- CertificateVerify accepts `rsa_pkcs1_sha256` (0x0401), which RFC 8446 section 4.4.3 does not allow in that message (`verify_cert_verify` in [`userland/nonos_tls/src/cert_verify_msg/verify_cert_verify.rs:21-44`](../../userland/nonos_tls/src/cert_verify_msg/verify_cert_verify.rs#L21-L44 "verify_cert_verify")).

## Tests

`userland/tls_proofs` is the [proof crate](../overview/glossary-peer-list.md#proof-crate) for this client. It compiles the source files of the crate itself by `#[path]` ([`userland/tls_proofs/src/modules_cert.rs:20-24`](../../userland/tls_proofs/src/modules_cert.rs#L20-L24 "cert_at"), `cert_at`), and its stand-in libc answers crypto calls with the handlers of the crypto capsule itself ([`userland/tls_proofs/shim/src/server.rs:20-24`](../../userland/tls_proofs/shim/src/server.rs#L20-L24 "dispatch"), `dispatch`). Its inputs are the RFC 8448 handshake trace, a chain served by a re-signing gateway, a server played in `userland/tls_proofs/src/tests/fake_server.rs`, and a certificate and hello shape taken from a live relay of the Anyone network, which `net.anon` joined before it moved to Tor.

Among its tests:

- `a_chain_longer_than_ten_is_refused_before_any_signature` ([`userland/tls_proofs/src/tests/chain_length.rs:38`](../../userland/tls_proofs/src/tests/chain_length.rs#L38 "a_chain_longer_than_ten_is_refused_before_any_signature")).
- `a_zero_clock_refuses_everything` ([`userland/tls_proofs/src/tests/chain_validity.rs:47`](../../userland/tls_proofs/src/tests/chain_validity.rs#L47 "a_zero_clock_refuses_everything")).
- `a_name_hidden_in_the_public_key_is_not_claimed` ([`userland/tls_proofs/src/tests/chain_names_forged.rs:43`](../../userland/tls_proofs/src/tests/chain_names_forged.rs#L43 "a_name_hidden_in_the_public_key_is_not_claimed")).
- `a_certificate_after_the_signature_is_refused` ([`userland/tls_proofs/src/tests/flight_order.rs:40-41`](../../userland/tls_proofs/src/tests/flight_order.rs#L40-L41 "a_certificate_after_the_signature_is_refused")).
- `the_hello_offers_tls13_alone` ([`userland/tls_proofs/src/tests/tls13/only.rs:41-42`](../../userland/tls_proofs/src/tests/tls13/only.rs#L41-L42 "the_hello_offers_tls13_alone")).
- `a_key_update_ends_the_session_and_a_ticket_does_not` ([`userland/tls_proofs/src/tests/stream_records.rs:79`](../../userland/tls_proofs/src/tests/stream_records.rs#L79 "a_key_update_ends_the_session_and_a_ticket_does_not")).

`cargo test` in the crate runs 166 tests on this tree, all passing. Two more compile only behind a feature, because they need the network or a TLS 1.2 server: `live_relays_complete_the_handshake` under `live-relays` ([`userland/tls_proofs/src/tests/live_relay.rs:50-52`](../../userland/tls_proofs/src/tests/live_relay.rs#L50-L52 "live_relays_complete_the_handshake")) and `record_openssl_tls12` under `record-fixtures` ([`userland/tls_proofs/src/tests/tls13/record.rs:25-29`](../../userland/tls_proofs/src/tests/tls13/record.rs#L25-L29 "record_openssl_tls12"), [`userland/tls_proofs/Cargo.toml:39-43`](../../userland/tls_proofs/Cargo.toml#L39-L43 "features")). The fuzz workflow runs two targets on it, `tls_cert` and `tls_record` (`.github/workflows/fuzz.yml:45-49`). The TLS 1.2 client of `net.anon` has its own crate, `userland/anon_tls12_proofs`, which replays handshakes recorded from an OpenSSL server; `proofs-anon_tls12_proofs` passed with 34 tests.

To run the TLS tests on a build machine:

```sh
cd userland/tls_proofs && cargo test --release
```

Not tested in this release.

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
