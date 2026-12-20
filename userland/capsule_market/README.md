# capsule_market

## Role

`capsule_market` is the marketplace index and install-readiness service,
`market.index`. it holds the signed catalogue the image ships, checks it
against the committed operator key, and answers what is listed and whether a
release passes the install gates. it does not fetch, download or install
anything itself; the verdict it returns is advisory to the store and the
Linux installer. the page is
[docs/using/marketplace.md](../../docs/using/marketplace.md).

```text
built-in baseline (target/market/index.bin), then /nonos/marketplace/index.bin
    |
    | load_verified: decode, serial newer, trusted operator, ed25519 signatures
    v
market.index -- list / get_app / get_release / install_ready --> store, installer
    |
    `-- MkIpcSend reply to the kernel reply endpoint
```

## Microkernel contract

- requests arrive with `MkIpcRecv` (`mk_ipc_recv`) on
  `service:4106:market.index`; replies go out with `MkIpcSend`
  (`mk_ipc_send`) to the kernel reply endpoint `0x1_0000_0007`, declared as
  `reply:4107:endpoint.4294967303`.
- `MkGetPid` (`mk_getpid`) names the caller the capsule passes to the vfs
  client when it reads `/nonos/marketplace/index.bin`.
- `MkDebug` (`mk_debug`) writes one `[MARKET]` line at boot when a catalogue
  is absent or refused. `MkExit` (`mk_exit`) ends the process if the heap
  cannot be set up.
- the feature is `nonos-capsule-market`, in `microkernel-desktop-base`, so the
  standard desktop images carry it. the kernel mirror is
  `src/security/market_capsule`.

the kernel does not parse marketplace indexes or make package policy.

## Interface contract

the op numbers come from `nonos_market_proto`, so the market, the store and
the Terminal cannot disagree on them.

| op | name | reply |
|---|---|---|
| 1 | `OP_LOAD_INDEX` | status; `E_INVAL`, `E_STALE` or `E_KEYREJECTED` on refusal |
| 2 | `OP_LIST_APPS` | every listing |
| 3 | `OP_GET_APP` | one listing metadata |
| 4 | `OP_GET_RELEASE` | one release, or the first when the release id is empty |
| 5 | `OP_INSTALL_READY` | the verdict, the 11 gates and the bond code, 13 bytes ([`row.rs:15`](src/install_ready/row.rs#L15 "row")) |
| 6 | `OP_HEALTHCHECK` | status |
| 7 | `OP_GET_COMMERCE` | one release commerce: verdicts, on-chain ids, chain, token, block |
| 10 | `OP_PUBLISH_LOCAL` | status; `E_INVAL`, `E_KEYREJECTED`, `E_EXIST` or `E_MSGSIZE` on refusal |
| 11 | `OP_TRUST_LOCAL` | status; `E_PERM` from any sender but the desktop shell, `E_INVAL` or `E_MSGSIZE` |
| 12 | `OP_PUT_REVIEW` | status; `E_PERM` from any sender but the City; a review not kept is refused with the errno of its reason (abi/review.md) |
| 13 | `OP_GET_REVIEWS` | the reviews kept of one listing, from any sender |
| 14 | `OP_WRITE_REVIEW` | status; `E_PERM` from any sender but the desktop shell; `E_INVAL`, `E_ROFS` on a boot that keeps nothing, `E_NODATA` for a listing with no package, `E_STALE`, `E_IO` |
| 15 | `OP_SHARE_REVIEWS` | one page of the reviews written here; `E_PERM` from any sender but the City, `E_INVAL`, `E_STALE` |
| 16 | `OP_GET_REBUILT` | one byte: no anchor, unread, reproduced, not reproduced or withdrawn, as NoxReleaseRegistry views 90 and 91 say for each proof anchor word and the package hash (`src/work/rebuilt.rs`); `E_INVAL`, `E_NODATA` |
| 17 | `OP_UNTRUST_LOCAL` | status; `E_PERM` from any sender but the desktop shell, `E_INVAL`, `E_NODATA` for a key not trusted, `E_STALE` (`src/server/handlers/untrust_local.rs`) |

`OP_PUBLISH_LOCAL` takes a one-entry index that a developer key signed on
this machine (`nonos dev publish`), as both its operator and its publisher
(`src/ingest/load/local.rs`). The market keeps up to sixteen beside the
operator catalogue and lists them after it (`src/store/state/local.rs`). A
local index passes the index signature and validation gates only on the
chain (`src/install_ready/trust.rs`): when settle proves, from storage, that
the NoxListingRegistry row of the release holds its release hash, published
and not withdrawn, and bonded machines reproduced its package. Until then it
is listed but not ready to install. It is refused when it holds more than one entry, names a
publisher other than its signer, or claims the operator validated a release
(`E_INVAL`); when its signature does not verify (`E_KEYREJECTED`); when its
listing id is held by the operator catalogue or by another key (`E_EXIST`); and
past sixteen (`E_MSGSIZE`). Only its own key replaces it, with a higher
serial (`E_STALE` otherwise), so an older blob is not replayed. Its
listing id must start with `community.`, so it never shows as an app of
the system.

`OP_UNTRUST_LOCAL` takes back a key the same way, to rotate it or because
it was lost: each local index of the key is again unsigned and unvalidated,
so it is listed and not installed, and the kept keys are written.

`OP_TRUST_LOCAL` takes the 32-byte developer key the person chose to trust
in the prompt of the desktop shell, and only from the desktop shell (the pid
the service lookup names); any other sender gets `E_PERM`. Up to sixteen
keys are kept (`src/store/state/trust.rs`). Each local index of a trusted
key, kept before or after the trust, then counts as signed and its releases
as validated by `this machine` (`LOCAL_VALIDATOR` in `nonos_market_proto`),
the person and not the operator; the package, publisher signature,
architecture and proof gates still decide. Its proof gate passes on this
machine only when its proof anchor 1 is set, the BLAKE3 of the start tag
of the build (anchor 0 is the recipe digest): proved by this machine at
build, not portable, since the kernel checks that tag at every start. No
catalogue release passes the gate that way.

a request whose declared `payload_len` runs past the received bytes is
refused with `E_MSGSIZE` before any handler runs; an unknown op gets
`E_INVAL`.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x59` is the whole authority: CoreExec (`0x01`),
IPC (`0x08`), Memory (`0x10`) and FileSystem (`0x40`). CoreExec is for
`MkGetPid`; FileSystem lets it read `/nonos/marketplace/index.bin` through
vfs, which serves only a holder of FileSystem. signatures are checked in
process by `nonos_ed25519` (`src/verify/crypto.rs`), not by a syscall, so it
holds no Crypto. it has no driver, MMIO, IRQ, DMA, PIO, network, admin, debug
or loader authority; the kernel installs the mask from the verified manifest
and the capsule cannot widen it.

## Privacy and persistence

the operator catalogue lives only in capsule memory, and the capsule keeps no
per-caller state. the committed operator public key is public by design.

what the person publishes and trusts on this machine is kept across a restart
(`src/local_keep/`): each local index kept is written as published to
`/nonos/marketplace/local/<listing id>.bin`, and the trusted keys to
`trusted.keys` beside it (`NMKTRST1`, then up to sixteen 32-byte keys), each
written afresh and persisted through vfs, which keeps nothing on a boot that
keeps no state. once vfs has read its store, the market reads the keys, then
at most sixteen listing files, each verified again as a new publish is and
named by the id it lists, then applies the trust. a file refused is said on
the log and skipped. only an id of `community.` and a-z, 0-9 or `-` is
written; any other is kept for that boot only.

## Runtime lifecycle

1. `_start` sets up the heap, then `boot_index::load` runs before the first
   query arrives so a client never sees an empty catalogue on a machine that
   has one.
2. the built-in baseline (`include_bytes!` of `target/market/index.bin`,
   written by `tools/nonos-market-index`) is taken first; an empty baseline
   reads as "no catalogue", not a failure.
3. the operator file at `/nonos/marketplace/index.bin`, if present, is taken
   next through the vfs client, so a newer signed catalogue supersedes the
   built-in one.
4. `server::run` then loops on `MkIpcRecv` and answers each op.

## Failure model

- each catalogue goes through `load_verified` (`src/ingest`): `decode_index`,
  then the serial must be newer than the one held (any serial is accepted
  while `last_serial` is 0), then the operator key must be in
  `TRUSTED_OPERATORS`, then the ed25519 signature of the operator over the signed
  bytes must verify. a bad publisher signature blocks that release only, not
  the index.
- at boot a stale serial is silent (it is the ordinary "no operator has
  published since this image" case); `Malformed`, `UntrustedOperator` and
  `SignatureRefused` each write a `[MARKET]` line saying why.
- on `OP_LOAD_INDEX` the same errors map to `E_INVAL` (`-22`), `E_STALE`
  (`-116`) and `E_KEYREJECTED` (`-129`, for both an untrusted operator and a
  refused signature). `OP_INSTALL_READY` with no accepted index, or a listing
  or release that is not found, returns `E_NODATA` (`-61`).
- a build with the `offline-verify` feature swaps `CryptoVerifier` for
  `RejectAll`, which refuses every signature, so no catalogue is ever
  accepted.

## Current implemented surface

the six ops above, the two-stage boot load (`src/boot_index.rs`), the trust
check (`src/bootstrap_trust`), the verifier (`src/verify`) and the readiness
evaluator (`src/install_ready`). nothing else: no fetcher, no installer, no
writeback path.

## Wire format

magic `0x4E4D_4B54`, version 1, a 20-byte little-endian header: magic `u32`,
version `u16`, op `u16`, flags `u16`, two pad bytes, `request_id` `u32`,
`payload_len` `u32`. a reply reuses the header, then a 4-byte `i32` status,
then the body. `OP_INSTALL_READY` returns a 7-byte body: `install_ready`, then
the index signature, package (a URL and both hashes), publisher signature,
validation, arch (and `kernel_abi_min` at most 1) and attestation gates, one
byte each. attestation passes on a `zk_trailer_hash`, or on a `linux.` listing
whose arch includes `x86_64-linux`, whose proof the machine mints after the
installer authenticates the bytes.

The last byte is the code of the bond gate (`nonos_market_proto::BondCode`). For
a sold listing it is read from the bond cache: views 30, 31 and 33 through
settle. For a listing sold under the Work mode it is the work gate
(`src/work`, nox/package/contracts/spec/INSTALL-GATE.md): the work listing by
view 80, the meter OWNED answer (payment_proto op 23), and the order
that answer names by view 82. It is Active only for a paid order of this
machine for that listing, NotBought before the purchase, and WorkDiffers
when the listing on chain is not the one the commerce block describes.
The meter is asked only after a request is answered, with a 300 ms
timeout, so neither capsule waits on the other.

`OP_GET_COMMERCE` takes the same listing and release pair and returns: the
commerce verdict (0 matches, 1 schema 2, 2 mismatch), the binding verdict (0
valid, 1 no commerce, 2 wrong bond, 3 no bond contract on that chain, 4 wrong
signer), the on-chain `listing_id`, `release_id` and `release_hash` (zero for
schema 2), the token chain id, the token contract and the commerce block,
each length-prefixed. A release whose publisher signature did not verify is
reported as a mismatch: an unsigned commerce hash is the word of nobody. The
hashes and the secp256k1 recovery run in this process from pure libraries
(`blake3`, `sha3`, `nonos_secp256k1`), so the capsule needs no Crypto
capability for them.

## State ownership

one `Store` in the capsule heap: the current accepted `MarketplaceIndex`, the
per-release publisher-verified flags, and `last_serial`. it is replaced whole
when a newer catalogue is accepted and is never persisted; the local indexes
and trusted keys beside it are (see privacy and persistence). no file handles, no
sessions, no shared memory.

## Operating rules

- one operator key. there is no rotation list beyond `TRUSTED_OPERATORS`
  (`src/bootstrap_trust/keys.rs`), which holds `NOX_OPERATOR_V1`, the 32-byte
  public key embedded at build from the committed
  `.keys/marketplace_operator_ed25519.pub`.
- any serial is accepted while nothing has been accepted yet; after that only
  a strictly newer serial is taken.
- a newer catalogue reaches a machine only by a rebuild or by a file at
  `/nonos/marketplace/index.bin`. there is no network fetcher.
- readiness is reported, not enforced: the store and the Linux installer act
  on the verdict.

## Release target

0.9.2.

## Release evidence

`userland/market_proofs` drives the index decoder and the request readers with
arbitrary bytes and checks the readiness gates and release selection. `make
nonos-mk-market-smoke` and `make nonos-mk-market-fixtures` build the host smoke
test and its fixtures.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x59`.
- [ ] `TRUSTED_OPERATORS` carries only the committed operator public key and
      the build embeds `.keys/marketplace_operator_ed25519.pub`.
- [ ] the six ops and the readiness gates pass `userland/market_proofs`.
- [ ] no network fetcher and no writeback path have been added.

## Explicit non-goals today

the capsule lists and verifies; it does not fetch, download or install, and it
holds no per-caller state. it runs no key-rotation list, speaks no network,
and its readiness verdict is advisory rather than an install authorization. it
does not re-check the bytes of a package; that is the job of the installer once it has
the file.

## Verification

`src/ingest/load/load_verified.rs` is the trust gate end to end: decode,
serial, trusted operator, operator signature, then per-release publisher
signatures. `src/install_ready/checks.rs` fixes the readiness flags and
`src/server/handlers/load_index.rs` fixes the errno mapping. every number,
op, endpoint and errno above is set in those files and in `nonos_market_proto`,
and `userland/market_proofs` exercises them on the host.
