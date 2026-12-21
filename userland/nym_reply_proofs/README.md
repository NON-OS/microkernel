# nym_reply_proofs

Host-runnable proofs for the way a mixnet reply comes home in `net.nym`. The
crate includes the source of the capsule by `#[path]`: the WebSocket frame
reader, message fragments, reply reassembly, the receive queue, the batched
read records, the session table, the request header decode, the in-capsule
ciphers and the Sphinx packet builder. A stand-in `nonos_libc` carries the
replies, and the X25519, HKDF and HMAC the capsule asks the kernel for come
from the reference crates.

- `reassembly_tests`: fragments rebuilt in any order, copies and losses
  handled, and the bounds on sets, bytes and age held.
- `delivery_tests`: delivery to the reader without cutting a message, and
  batched records a reader can put back together.
- `frame_tests`: gateway frames of any size, including ones larger than the
  buffer, read in their places.
- `surb_tests`: the reply block budget.
- `session_share_tests`: one client holds at most half the session table, and
  the sessions of an ended client are closed.
- `refusal_tests`: a frame that fails header parsing is answered.
- `sender_tests`: the sender against a scripted gateway, held to the Loopix
  model at each profile.
- `cipher_vector_tests`, `gcm_siv_tests`, `aes_vector_tests`: ChaCha20 against
  RFC 8439, BLAKE2b against RFC 7693, AES-256-GCM-SIV against RFC 8452, AES and
  the Sphinx counter mode against FIPS 197 and SP 800-38A.
- `lioness_tests`: the wide-block cipher of Sphinx payloads changes all of a
  block for one changed bit.
- `sphinx_oracle_tests`: packets of one to five hops, peeled by
  `sphinx-packet` 0.6.0, the release Nym mixes run.
- `ack_oracle_tests`: the acknowledgement sent with each fragment, peeled
  home by `sphinx-packet` 0.6.0 to the fragment id it seals.
- `surb_oracle_tests`: a reply block of one to five hops, read and answered
  through by `sphinx-packet` 0.6.0, the answer peeled home unchanged.
- `gateway_binary_tests`: a binary gateway frame is opened only whole, flagged
  encrypted and under the shared key, and only a pushed mix message is taken.
- [`fuzz/`](fuzz/README.md): the gateway readers and the AEAD over any bytes.

Run: `cd userland/nym_reply_proofs && cargo test --release`. `nix flake check` runs it as
`proofs-nym_reply_proofs` (`tools/nix/checks.nix`): `cargo test --release` with overflow
checks on, then clippy; CI runs `nix flake check` in `.github/workflows/verify.yml`.

See [the Nym mixnet capsule](../../docs/security/anonymity-transports-nym.md) and
[proofs](../../docs/overview/proving-the-kernel.md).
