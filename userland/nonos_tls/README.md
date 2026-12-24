# nonos_tls

`nonos_tls` is the TLS 1.3 client every NONOS capsule that speaks HTTPS uses:
the browser, the wallet, the terminal, the model fetcher, the Linux personality
and the two privacy transports (`net.nym` for its directory fetch, `net.anon`
for its relay links). It was lifted out of the browser so there is one
certificate check, not one per capsule. It is `no_std`.

## What runs where

- In the caller: the transcript hash (SHA-256 and SHA-384), HKDF and the key
  schedule, and the record ciphers, ChaCha20-Poly1305, AES-128-GCM and
  AES-256-GCM. These touch the traffic secrets, which already live in the
  memory of the caller.
- In `crypto_pool`: the X25519 agreement and every signature check (RSA-PSS,
  RSA PKCS#1 v1.5 and ECDSA). A P-256 ECDHE share, for servers that refuse
  X25519, is computed in the caller with `p256`.

## The handshake

Two ClientHellos are sent. Tor's link to a relay (`connect_unauthenticated`)
and the browser (`client_flight_link`) send the one they always have:
ChaCha20-Poly1305 and AES-128-GCM, five extensions (`client_hello.rs`).
Every other caller sends the one curl 8.5.0
with OpenSSL 3.0.13 (Ubuntu 24.04) sends for `curl --http1.1`, byte for byte
but for its random values and a P-256 key share beside the X25519 one: the
same suites, extensions, groups, signature schemes and padding, and so the
same JA3 and JA4 (`client_hello_common.rs`). `tls_proofs` holds it against a
capture of that curl, and `--features local-server` runs it against a local
`openssl s_server`.

- Tor's link offers `TLS_CHACHA20_POLY1305_SHA256` and
  `TLS_AES_128_GCM_SHA256`, groups X25519 and secp256r1, SNI, and only the
  signature schemes the verifier handles: `rsa_pss_rsae_sha256` and
  `_sha384`, `ecdsa_secp256r1_sha256`, `ecdsa_secp384r1_sha384` and
  `rsa_pkcs1_sha256`. The curl hello also offers `TLS_AES_256_GCM_SHA384`,
  keyed over SHA-384, and curl's full list of schemes, of which a server
  picks by its key: RSA, P-256 and P-384 keys are verified; an Ed25519,
  P-521 or RSA-PSS key ends the handshake, as it did before.
- A server that chooses a suite the hello did not offer is refused.
- `verify_chain` (`src/chain_walk.rs`) checks that the leaf names the host and
  is inside its validity window, that each certificate is signed by the next,
  and that the top one is a pinned root or is signed by a root found by its
  issuer. It walks at most `MAX_CHAIN`, ten, certificates and fails closed.
  The roots are the Mozilla set from `nonos-data/cacert.pem`, embedded in
  `src/roots/`.
- Host names are matched against `subjectAltName` read as the extension it
  is, not as a byte pattern (`cert_dns_match`, exported as
  `cert_names_host` so the walk of the browser uses the same rule).
- One Certificate message per flight, and none after CertificateVerify.

## Records

Protected records are refused past the RFC 8446 limits: a body over
2^14 + 256 bytes, or a plaintext over 2^14 + 1. One such record ends the
session. Alerts are named by their standard description (`alert_name`).

## The API

`exchange` runs a whole request and response over a caller `Io`;
`HandshakeState` drives the handshake one step at a time for callers that own
their own loop; `AppReader`, `application_write`, `application_request` and
`application_plaintext` carry application data once the keys are in place.
`rtc_now` gives the time certificates are checked against.

## What it does not do

- TLS 1.3 only: no TLS 1.2 or earlier, no session resumption, no 0-RTT, no
  client certificates.
- No `rsa_pss_sha512`: the RSA verify path wires SHA-256 and SHA-384 only.
- No revocation checks (OCSP or CRL).
- No KeyUpdate: one from the server ends the session. A session ticket is
  read past and not used.
- `server_complete_unauthenticated` and `stream::connect_unauthenticated`
  complete a handshake without walking the chain, for a caller that checks the
  peer another way: `net.anon` uses it for relay links, which it binds to the
  the Ed25519 identity of the relay through the CERTS cell.

## Tests

`userland/tls_proofs` includes the sources of the crate on the host, with a stand-in
libc that answers crypto calls with the handlers of the crypto capsule. It runs
the RFC 8448 handshake trace, bytes captured from a live relay of the Anyone network (which `net.anon` joined before Tor), the chain
a re-signing gateway served, a played server, and the record, chain, name and
flight-order rules. `.github/workflows/fuzz.yml` fuzzes it.

See [the network stack](../../docs/using/wifi-and-networking.md) and
[the browser](../../docs/using/browser.md).
