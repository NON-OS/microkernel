# capsule_market: contracts, authority and privacy

What `capsule_market` asks of the kernel, the interface it serves, the authority it holds and what it keeps; part of [capsule_market](../README.md).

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
| 5 | `OP_INSTALL_READY` | the verdict, the 11 gates and the bond code, 13 bytes ([`row.rs:15`](../src/install_ready/row.rs#L15 "row")) |
| 6 | `OP_HEALTHCHECK` | status |
| 7 | `OP_GET_COMMERCE` | one release commerce: verdicts, on-chain ids, chain, token, block |
| 10 | `OP_PUBLISH_LOCAL` | status; `E_INVAL`, `E_KEYREJECTED`, `E_EXIST` or `E_MSGSIZE` on refusal |
| 11 | `OP_TRUST_LOCAL` | status; `E_PERM` from any sender but the desktop shell, `E_INVAL` or `E_MSGSIZE` |
| 12 | `OP_PUT_REVIEW` | status; `E_PERM` from any sender but the City; a review not kept is refused with the errno of its reason (abi/review.md) |
| 13 | `OP_GET_REVIEWS` | the reviews kept of one listing, from any sender |
| 14 | `OP_WRITE_REVIEW` | status; `E_PERM` from any sender but the desktop shell; `E_INVAL`, `E_ROFS` on a boot that keeps nothing, `E_NODATA` for a listing with no package, `E_STALE`, `E_IO` |
| 15 | `OP_SHARE_REVIEWS` | one page of the reviews written here; `E_PERM` from any sender but the City, `E_INVAL`, `E_STALE` |
| 16 | `OP_GET_REBUILT` | one byte: no anchor, unread, reproduced, not reproduced or withdrawn, as NoxReleaseRegistry views 90 and 91 say for each proof anchor word and the package hash ([`src/work/rebuilt.rs`](../src/work/rebuilt.rs)); `E_INVAL`, `E_NODATA` |
| 17 | `OP_UNTRUST_LOCAL` | status; `E_PERM` from any sender but the desktop shell, `E_INVAL`, `E_NODATA` for a key not trusted, `E_STALE` ([`src/server/handlers/untrust_local.rs`](../src/server/handlers/untrust_local.rs)) |

`OP_PUBLISH_LOCAL` takes a one-entry index that a developer key signed on
this machine (`nonos dev publish`), as both its operator and its publisher
([`src/ingest/load/local.rs`](../src/ingest/load/local.rs)). The market keeps up to sixteen beside the
operator catalogue and lists them after it ([`src/store/state/local.rs`](../src/store/state/local.rs)). A
local index passes the index signature and validation gates only on the
chain ([`src/install_ready/trust.rs`](../src/install_ready/trust.rs)): when settle proves, from storage, that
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
keys are kept ([`src/store/state/trust.rs`](../src/store/state/trust.rs)). Each local index of a trusted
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
process by `nonos_ed25519` ([`src/verify/crypto.rs`](../src/verify/crypto.rs)), not by a syscall, so it
holds no Crypto. it has no driver, MMIO, IRQ, DMA, PIO, network, admin, debug
or loader authority; the kernel installs the mask from the verified manifest
and the capsule cannot widen it.

## Privacy and persistence

the operator catalogue lives only in capsule memory, and the capsule keeps no
per-caller state. the committed operator public key is public by design.

what the person publishes and trusts on this machine is kept across a restart
([`src/local_keep/`](../src/local_keep)): each local index kept is written as published to
`/nonos/marketplace/local/<listing id>.bin`, and the trusted keys to
`trusted.keys` beside it (`NMKTRST1`, then up to sixteen 32-byte keys), each
written afresh and persisted through vfs, which keeps nothing on a boot that
keeps no state. once vfs has read its store, the market reads the keys, then
at most sixteen listing files, each verified again as a new publish is and
named by the id it lists, then applies the trust. a file refused is said on
the log and skipped. only an id of `community.` and a-z, 0-9 or `-` is
written; any other is kept for that boot only.
