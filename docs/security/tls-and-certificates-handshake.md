# TLS and certificate trust: the handshake and what runs where

This page covers the TLS handshake `nonos_tls` speaks and which part of it runs in which capsule.

## The handshake

The client speaks TLS 1.3 and nothing older. `supported_versions` names only `TLS13`, 0x0304 ([`userland/nonos_tls/src/ext_versions.rs:19-23`](../../userland/nonos_tls/src/ext_versions.rs#L19-L23 "TLS13"), `ext_versions`), and a ServerHello that does not name it in that extension is refused (`parse_exts` in [`userland/nonos_tls/src/server_hello.rs:46-65`](../../userland/nonos_tls/src/server_hello.rs#L46-L65 "parse_exts")).

The ClientHello carries:

- Three cipher suites, in this order: `TLS_CHACHA20_POLY1305_SHA256` (0x1303), `TLS_AES_128_GCM_SHA256` (0x1301), then `TLS_AES_256_GCM_SHA384` (0x1302), whose key schedule runs over SHA-384 ([`userland/nonos_tls/src/client_hello.rs:36-39`](../../userland/nonos_tls/src/client_hello.rs#L36-L39 "SUITE_CHACHA20_SHA256"), `SUITE_CHACHA20_SHA256`).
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
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    APP["calling capsule"] --> SRV["server"]
    APP -->|"CryptoX25519Public, CryptoX25519Shared"| K["kernel"]
    K -->|"ops 14, 15"| POOL["crypto_pool"]
    APP -->|"ops 18, 19, 21"| POOL
```

In the calling capsule: the transcript hash, SHA-256 or SHA-384 as the suite names (`Transcript` in [`userland/nonos_tls/src/transcript.rs:36-39`](../../userland/nonos_tls/src/transcript.rs#L36-L39 "Transcript")), HKDF and HMAC for the key schedule (`extract` in [`userland/nonos_tls/src/hkdf.rs:28-35`](../../userland/nonos_tls/src/hkdf.rs#L28-L35 "extract")), the P-256 key pair and agreement (`generate` and `shared` in [`userland/nonos_tls/src/p256_share.rs:55-65`](../../userland/nonos_tls/src/p256_share.rs#L55-L65 "shared")) and both record ciphers (`seal` in [`userland/nonos_tls/src/record_seal.rs:22-48`](../../userland/nonos_tls/src/record_seal.rs#L22-L48 "seal")). These touch secrets that already live in the memory of the caller.

Through the kernel: the X25519 key pair and agreement are the `CryptoX25519Public` and `CryptoX25519Shared` system calls (`agree` in [`userland/nonos_tls/src/server_keys.rs:48-59`](../../userland/nonos_tls/src/server_keys.rs#L48-L59 "agree")). The kernel checks the `Crypto` bit and forwards them to the crypto capsule as operations 14 and 15 (`handle_x25519_shared` in [`src/syscall/dispatch/crypto/primitives/ecdh.rs:42-57`](../../src/syscall/dispatch/crypto/primitives/ecdh.rs#L42-L57 "handle_x25519_shared"), `OP_X25519_SHARED` in [`src/security/crypto_capsule/client/x25519_shared.rs:25`](../../src/security/crypto_capsule/client/x25519_shared.rs#L25 "OP_X25519_SHARED")). The X25519 private key is drawn in the caller and passed in on both calls, so the kernel and the crypto capsule see it. Random bytes come from the `CryptoRandom` system call (`crypto_random` in [`userland/nonos_tls/src/client_flight.rs:24-32`](../../userland/nonos_tls/src/client_flight.rs#L24-L32 "client_flight")).

In `crypto_pool`: every signature check. The caller looks the service up by name and keeps the port (`crypto_port` in [`userland/nonos_tls/src/crypto_port.rs:47-62`](../../userland/nonos_tls/src/crypto_port.rs#L47-L62 "crypto_port")) and calls it over IPC: operation 18 for ECDSA P-256, 19 for ECDSA P-384 and 21 for RSA (`OP_RSA_VERIFY` in [`userland/capsule_crypto/src/protocol/primitives.rs:24-31`](../../userland/capsule_crypto/src/protocol/primitives.rs#L24-L31 "OP_RSA_VERIFY")). `crypto_pool` is the service [endpoint](../overview/glossary-dma-pool.md#endpoint) of `capsule_crypto` on port 4102 (`CAPSULE_SERVICE_ENDPOINT` in [`userland/capsule_crypto/Capsule.mk:13`](../../userland/capsule_crypto/Capsule.mk#L13 "CAPSULE_SERVICE_ENDPOINT")).

ChaCha20-Poly1305 comes from the `chacha20poly1305` crate ([`userland/nonos_tls/src/chacha_record.rs:21-26`](../../userland/nonos_tls/src/chacha_record.rs#L21-L26 "chacha20poly1305"), `ChaCha20Poly1305`). AES-GCM, with a 128-bit or a 256-bit key, is written in the crate. Its block cipher indexes a 256-byte S-box with state bytes (`SBOX` in [`userland/nonos_tls/src/aes_gcm/aes.rs:21`](../../userland/nonos_tls/src/aes_gcm/aes.rs#L21 "SBOX")), and its GHASH branches on each bit of its input (`gf_mul` in [`userland/nonos_tls/src/aes_gcm/ghash.rs:20-26`](../../userland/nonos_tls/src/aes_gcm/ghash.rs#L20-L26 "gf_mul")). Lookups and branches that follow secret data can leak through cache timing; the crate makes no constant-time claim for this path. The server chooses the suite, and the client lists ChaCha20-Poly1305 first.
