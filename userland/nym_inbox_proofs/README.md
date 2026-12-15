# nym_inbox_proofs

Host proofs for messages another client seals to a net.nym client
address (`OP_ADDRESS`). The code of the capsule is compiled in via
`#[path]`, as it ships:
- payload sealing and opening (`userland/capsule_net_nym/src/payload/build.rs`, `open.rs`,
  `shared.rs`);
- the message layer;
- reassembly;
- AES, HKDF over BLAKE3, and the wipe.

The x25519 calls of the kernel are stood in for by the reference
`x25519-dalek`, and its random source by a counter, so each ephemeral key
differs.

`src/inbox_tests.rs` proves four things:
- opening is the exact inverse of sealing, and the fragment travels sealed;
- a payload sealed to another key opens to bytes that never reassemble;
- a repliable message split into packets, each sealed and opened, and
  taken in a shuffled order, gives back the data that was sent, past the
  sender tag and reply blocks;
- only a repliable message carrying data is read.
