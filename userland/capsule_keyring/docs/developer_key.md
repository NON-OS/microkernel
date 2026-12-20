# capsule_keyring: authority and the developer key

The authority the keyring asks for, and the developer key code that only a development build carries.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x10000038` is the whole authority the capsule asks
for: IPC for `mk_ipc_recv_from`/`mk_ipc_send`, Memory for the heap, Crypto for
`CryptoRandom` and `CryptoMachineKey`, and Keyring to own its endpoints. It holds no device, MMIO, IRQ, DMA, PIO,
filesystem, network, admin or debug capability, and no Keyring bit. The kernel
installs the mask from the verified manifest at spawn; the capsule cannot widen
it.

## Developer key

A development seal builds the keyring with the `dev-publish` feature
(`CAPSULE_DEV_CARGO_FEATURES` in `Capsule.mk`), and only that build has the
developer key code (`src/devkey`, compiled in by `main.rs` and routed by
`server/dispatch.rs` under the feature). A release keyring has no signing
path: it answers ops 60 to 65 as any op it does not know. Their frames, for
the keyring and the Terminal both, are `userland/nonos_devkey`.

- Each app has its own key, Ed25519. Its seed is BLAKE3 `derive_key` under
  the context `NONOS keyring developer key v2 per app`, which no other
  derivation in the tree uses, of the keyring machine root followed by the
  app name with its length before it ([`src/devkey/derive.rs`](../src/devkey/derive.rs)). So the same
  app has the same key on every boot of this machine, two apps of one
  machine have keys that nothing in their listings links, and no other
  capsule or machine can derive any of them. The Marketplace window trusts
  each app key on its own. Nothing keeps a key: it is derived for one op
  and the root, the seed and the private half are wiped after. Its id is
  BLAKE3-256 of the public key; a debug line names only its first 8 bytes.
- Only a Terminal (`app.terminal` to `app.terminal.3`, the name the registry
  says the kernel-stamped sender serves) may ask, and the body names the
  sender pid. No other op opens to a Terminal.
- `OP_DEV_KEY` (60) names an app and answers the 32-byte public key of
  that app. It signs nothing. An app name follows the kernel strip rule:
  1 to 32 bytes of printable ASCII, no quote, no backslash
  (`nonos_devkey::wire::app_named`).
- `OP_DEV_PUBLISH` (61) takes a proposal from `nonos dev publish`, checks it
  strictly (`nonos_dev_listing::summary`: one entry document of this key,
  under `community.`, one release, unsigned), draws a 16-byte nonce from
  seeded entropy, and has the kernel ask the person on its own strip
  (MkWorkbenchConsent ASK_PUBLISH, [`src/devkey/consent.rs`](../src/devkey/consent.rs)), under the key
  of the app the proposal names. That name is read once from the proposal:
  the key is derived from it, the strip shows it and the kept ask holds
  it, and a proposal whose listing names another app is refused before
  the kernel is asked. The strip shows the app, the
  release number (the 16 hex digits of the release id) and the digest of
  the proposal, approved only by the code typed back. It keeps the proposal
  with the ticket and the time it asked, at most four at once
  ([`src/devkey/pending.rs`](../src/devkey/pending.rs), behind a lock) and one at a time for each
  asker; a full table, or an asker with one waiting, drops asks older than
  75 s, longer than a code stands on the strip, with no kernel call, and
  else answers EBUSY. It answers EINPROGRESS with the ticket.
- `OP_DEV_PUBLISH_DONE` (62) is polled by the Terminal that asked, and by no
  other pid. It asks the kernel (APPLY_PUBLISH) for that ticket, digest and
  nonce: EINPROGRESS while the code stands; on approval it seals the kept
  proposal, never bytes from the poll, and answers the index; a decline or
  a lapse drops the ask and signs nothing. The kernel writes the decision
  record of every ask; the keyring line is a debug echo.
- `OP_DEV_PUBLISH_WITHDRAW` (63) is sent by the Terminal that asked when it
  stops waiting (Ctrl+C or its 70 s bound): the kernel takes the ask off the
  strip (WITHDRAW_PUBLISH) and the kept proposal is dropped, so nothing is
  left there to approve. No other pid may take it back.
- `OP_DEV_QUOTE` (64), ADR 0003, takes the app, the caps its program
  requires, the receipt of its build and its trailer. The keyring has the
  kernel quote that receipt for the public key of the app
  (MkWorkbenchConsent QUOTE_PUBLISH, on a development kernel alone), puts
  the document in link 7, keeps the quoted receipt for the asker and
  answers only its BLAKE3-256, never the document ([`src/devkey/quote.rs`](../src/devkey/quote.rs)).
  A proposal whose anchor 3 is that hash is asked on the strip with the
  quote byte set, and the strip says the release carries a TPM quote; any
  other proposal wipes the kept receipt and is asked without it.
- `OP_DEV_QUOTED` (65) hands that receipt to its asker once, and only after
  the person approved that very ask; else EACCES. A refusal, a
  withdrawal, another ticket or 75 s without a step wipes it
  ([`src/devkey/kept.rs`](../src/devkey/kept.rs), four at most, one for each asker).
- The index serial is the keyring own: `max(now_ms, last + 1)`. The last
  one given restarts each boot, so the Agora must refuse a listing whose
  serial is not above the last it holds for that key.

Open: the caller identity by its measured capsule, not the registry name
alone; rotation, a new key of an app under a `v3` context with a revocation
note the Agora honours, which does not exist yet.
