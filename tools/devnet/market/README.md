# The development market catalogue

`index.json` is a schema 3 marketplace catalogue for development images
only. It lets the Marketplace list of a dev image priced listings, so the paid
paths (meter vouchers, an escrow order) can be walked by hand. The release
catalogue, `nonos-data/market/index.json`, is schema 2 and lists only free
Qwen tiers.

## What is in it

Four listings, all `devtest.*`:

- `devtest.free`: free, settle mode `free`.
- `devtest.install`: a one-time price, paid by meter voucher, unit `install`.
- `devtest.metered`: charged per `call` by voucher, with a minimum charge.
- `devtest.escrow`: an escrow package, which pins a chunk root and length.

The Qwen tiers are left out. The seal still signs the model catalogue
(`nonos-data/models/catalogue.bin`) the same way for every image, so a dev
image can still fetch a tier; only its Marketplace listings change.

## Placeholders

None of these values is real, and nobody holds a key for any of them:

- Every `payee` is `0xdddd...dd000N`, a made-up pattern, not a derived
  address.
- Every `binding_sig` is 65 bytes of `0xee`. The local test chain pins a
  bond contract (`nonos_nox_config` `deploy/devnet.rs`, the PublisherBond
  slot), so the binding check has its domain, reads the signature, and
  refuses it as `WrongSigner`, so no priced placeholder listing passes its
  commerce gate.
- `bond_id` is left empty. The CLI derives it from the payee and the
  publisher key.
- Hashes are repeated bytes, and every package URL is under
  `market.devnet.invalid`, a domain reserved so that it never resolves.
- `publisher_pubkey` is `OPERATOR`, which is not valid hex. The seal fills in
  the operator key of the copy it runs in, so an unfilled catalogue fails to
  encode instead of being signed.

## Who reads it

Only `tools/nonos_seal/dev_market.py`, and only when the seal is a
development seal (not `cfg.release`) running in the copy of nonos-dev-image at
`target/dev/tree`. There the index lists the release catalogue first and
these entries after it (`tools/nonos-market-index --extra`,
`tools/nonos_market_catalogue/union.py`), so a development image installs
real apps and walks the paid paths; an id in both is refused at seal time.
That copy signs the whole index with the throwaway operator key
nonos-dev-image made there, and refuses to sign if that key is the one the
checkout holds. A release market trusts only the operator key the
checkout tracks (`userland/capsule_market/src/bootstrap_trust/keys.rs`), so
it refuses this catalogue even if the bytes were copied into a release
image. `nonos-mk/tests/dev_catalogue_*.rs` proves both cases against the
the ingest code of capsule. `scripts/check_dev_catalogue.py` fails if a
release path names this directory.

The signature is the only refusal. Every build reads schema 2 and schema 3
alike, and the market capsule never checks the schema, so nothing refuses
this catalogue for being schema 3: do not count on a schema gate.

Every listing is priced on the local test chain, 31337, so a development
the market of the image reads go to the devnet node behind its TLS proxy and nothing
real. The chain is a plain anvil node holding mainnet NOX as it stood at
the devnet block (`nox/vyper/tools/devnet.py`) with the Vyper set deployed as `nox/vyper/tools/deploy_plan.py` plans it,
and `nonos_nox_config` `deploy/devnet.rs` pins each address and its code:
NOX, the bond, settlement, escrow, listing registry, proof anchor, jury,
release registry and proof bounty. The shield pool and amount policy slots
stay empty. A read needs that node running on the host; with none, a read
stops at the first contract it needs and no payment completes. A catalogue
under nonos-data/market, the one a release seals, may not name 31337
(`scripts/dev_catalogue_chain.py`).
