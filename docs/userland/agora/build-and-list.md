# Build and list

A person builds an app on the machine with `nonos dev`, and `nonos dev publish` turns what the build left into a listing sealed by a developer key that only the keyring holds, after the person approves it on the kernel strip. The market lists it under `community.`, never as signed by the operator, and no install proceeds until the market answers that every gate of the release passes. A listing sold for NOX is a second, on-chain step from the wallet of a bonded machine ([earning.md](earning.md)).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    term[Terminal: nonos dev]:::ring3
    kernel[kernel strip and grant code]:::ring0
    keyring[keyring developer key]:::trusted
    market[market.index]:::ring3
    shell[desktop shell trust prompt]:::trusted
    store[Marketplace window]:::ring3
    refused[not listed or not ready]:::refused
    term -->|grant asks, code typed back| kernel
    term -->|proposal of the release| keyring
    keyring -->|ask with digest and nonce| kernel
    kernel -->|approved| keyring
    keyring -->|sealed one-entry index| term
    term -->|OP_PUBLISH_LOCAL| market
    shell -->|trust the key| market
    market -->|listing and gates| store
    market -->|bad signature or name| refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## nonos dev

The Terminal command has six subcommands ([`userland/capsule_terminal/src/command/builtin/dev/run.rs:29`](../../../userland/capsule_terminal/src/command/builtin/dev/run.rs#L29 "USAGE")). Build, run and publish are jobs and each takes a line of its own ([`userland/capsule_terminal/src/command/builtin/dev/run.rs:33`](../../../userland/capsule_terminal/src/command/builtin/dev/run.rs#L33 "run")).

| Command | What it does | Code |
|---|---|---|
| `nonos dev new NAME LANGUAGE` | a new app in folder NAME from the template of rust, c, go or python; a name the manifest refuses writes nothing, and an existing folder is left alone | [new](../../../userland/capsule_terminal/src/command/builtin/dev/new.rs#L30 "new") |
| `nonos dev build NAME` | reads the manifest, holds it to what this machine alone can tag, packs the sources as one archive and runs the build for its language | [plan](../../../userland/capsule_terminal/src/command/builtin/dev/build.rs#L41 "plan") |
| `nonos dev run NAME [ARGS...]` | starts what the build made | [`userland/capsule_terminal/src/command/builtin/dev/start.rs:52`](../../../userland/capsule_terminal/src/command/builtin/dev/start.rs#L52 "start") |
| `nonos dev grant NAME PHRASE` | asks for one capability the manifest may ask for; the kernel writes a code to the console, which the Terminal cannot read | [grant](../../../userland/capsule_terminal/src/command/builtin/dev/grant.rs#L32 "grant") |
| `nonos dev confirm CODE` | the six digits typed back grant it; a wrong code grants nothing and the kernel logs it | [confirm](../../../userland/capsule_terminal/src/command/builtin/dev/confirm.rs#L35 "mk_dev_grant_confirm") |
| `nonos dev publish NAME [DESCRIPTION]` | proposes the listing to the keyring and waits for the answer; a program its trailer does not fold for is refused first ([`publish.rs:67`](../../../userland/nonos_dev_release_check/src/publish.rs#L67 "proves")) | [`userland/capsule_terminal/src/command/builtin/dev/publish.rs:44`](../../../userland/capsule_terminal/src/command/builtin/dev/publish.rs#L44 "prepare") |

## The developer key

Each app has its own Ed25519 developer key, derived from the machine root of the keyring and the app name under the context `NONOS keyring developer key v2 per app`, so two apps of one machine have keys no listing links, and the same app keeps its key across boots ([`userland/capsule_keyring/src/devkey/derive.rs:29`](../../../userland/capsule_keyring/src/devkey/derive.rs#L29 "CONTEXT")). Nothing stores it: it is derived for one operation and wiped.

[`userland/capsule_keyring/src/devkey/derive.rs:42-50`](../../../userland/capsule_keyring/src/devkey/derive.rs#L42-L50 "keypair")

```rust
pub fn keypair(root: &[u8; 32], app: &[u8]) -> KeyPair {
    let mut material = material(root, app);
    let mut seed = blake3::derive_key(CONTEXT, &material);
    wipe(&mut material);
    let key = KeyPair::from_seed(seed);
    wipe(&mut seed);
    key
}
```

- Only a Terminal may ask: the four names `app.terminal` to `app.terminal.3`, matched against the pid the kernel stamps ([`userland/capsule_keyring/src/devkey/callers.rs:21`](../../../userland/capsule_keyring/src/devkey/callers.rs#L21 "TERMINALS"), [`userland/capsule_keyring/src/devkey/handle.rs:72`](../../../userland/capsule_keyring/src/devkey/handle.rs#L72 "handle")).
- The module is built only with the `dev-publish` feature, so a release keyring has no signing path ([`userland/capsule_keyring/src/main.rs:24`](../../../userland/capsule_keyring/src/main.rs#L24 "dev-publish")). `nonos dev publish` then says that a development image holds the key ([`userland/capsule_terminal/src/command/builtin/dev/publish.rs:72`](../../../userland/capsule_terminal/src/command/builtin/dev/publish.rs#L72 "public_key")).

## Sealing a listing

1. The Terminal builds a proposal: the entry document with its one release unsigned ([`userland/nonos_dev_listing/src/seal.rs:46`](../../../userland/nonos_dev_listing/src/seal.rs#L46 "proposal")).
2. The keyring checks it strictly, draws a 16-byte nonce and asks the kernel to put the app, release and digest on its own strip; it answers `EINPROGRESS` with a ticket ([`userland/capsule_keyring/src/devkey/handle_publish.rs:50`](../../../userland/capsule_keyring/src/devkey/handle_publish.rs#L50 "ask"), [`userland/capsule_keyring/src/devkey/consent.rs:34`](../../../userland/capsule_keyring/src/devkey/consent.rs#L34 "ask")).
3. The Terminal polls about twice a second for up to 70 s; Ctrl+C or the end of the wait leaves nothing signed ([`userland/capsule_terminal/src/command/builtin/dev/publish_job.rs:37`](../../../userland/capsule_terminal/src/command/builtin/dev/publish_job.rs#L37 "WAIT_MS")).
4. Once the kernel answers yes for exactly that digest and nonce, the keyring signs the release and then a one-entry index whose operator is `local` ([`userland/capsule_keyring/src/devkey/handle_publish.rs:82`](../../../userland/capsule_keyring/src/devkey/handle_publish.rs#L82 "done"), [`userland/nonos_dev_listing/src/seal.rs:76`](../../../userland/nonos_dev_listing/src/seal.rs#L76 "seal")).
5. The Terminal hands the index to the market with `OP_PUBLISH_LOCAL` ([`userland/capsule_terminal/src/command/builtin/dev/publish_job.rs:99`](../../../userland/capsule_terminal/src/command/builtin/dev/publish_job.rs#L99 "OP_PUBLISH_LOCAL")). The market keeps it beside the operator catalogue and on disk for the next boot ([`userland/capsule_market/src/server/handlers/publish_local.rs:31`](../../../userland/capsule_market/src/server/handlers/publish_local.rs#L31 "handle")). When the write to the disk fails the market answers `EIO` ([`publish_local.rs:42`](../../../userland/capsule_market/src/server/handlers/publish_local.rs#L42 "E_IO")), and the Terminal says the listing is listed `for this boot only` ([`userland/capsule_terminal/src/command/builtin/dev/publish_said.rs:32`](../../../userland/capsule_terminal/src/command/builtin/dev/publish_said.rs#L32 "said")); a listing id outside `community.` is refused ([`userland/capsule_market/src/ingest/load/local.rs:38`](../../../userland/capsule_market/src/ingest/load/local.rs#L38 "COMMUNITY")).

The key vouches for its listings only after the person clicks Trust on the prompt the desktop shell raises; the market takes a key only from the shell ([`userland/capsule_market/src/store/state/trust.rs:53`](../../../userland/capsule_market/src/store/state/trust.rs#L53 "trust"), [`userland/capsule_market/src/server/handlers/trust_local.rs:40`](../../../userland/capsule_market/src/server/handlers/trust_local.rs#L40 "handle")). The words of the prompt, the card and the way back (`t`, Stop trusting) are in [the Marketplace window](../../using/marketplace.md).

## The receipt chain

A build writes an NRC v1 receipt beside the program ([abi/receipt_chain.md](../../../abi/receipt_chain.md)). It has seven links: tests, source, build, proofs, admission, results and quote ([`userland/nonos_receipt/src/link.rs:19`](../../../userland/nonos_receipt/src/link.rs#L19 "Link")). Each link hashes the one before it under BLAKE3, and L7 is the receipt id ([`userland/nonos_receipt/src/chain.rs:42`](../../../userland/nonos_receipt/src/chain.rs#L42 "step")). The receipt of `nonos dev build` leaves the quote empty, since a build quotes no machine, so a checker refuses it at the quote and names it ([`userland/nonos_dev/src/receipt.rs:28`](../../../userland/nonos_dev/src/receipt.rs#L28 "KIND_LOCAL")).

The receipt gate admits a receipt only when every step passes and its ELF is the one about to be installed; anything else is refused with the step that failed ([`userland/nonos_receipt_check/src/gate.rs:53`](../../../userland/nonos_receipt_check/src/gate.rs#L53 "admit")). What another machine would check of such a release before it enrols its developer root is five checks in order: the package hash, the trailer hash, the receipt named by its anchor, the receipt gate, then the capability word and the trailer fold under the named root ([`userland/nonos_dev_release_check/src/check.rs:51`](../../../userland/nonos_dev_release_check/src/check.rs#L51 "check")).

## What a buyer machine checks before install

The market answers `OP_INSTALL_READY` with a verdict and eleven gates ([`userland/market_proto/src/readiness.rs:24`](../../../userland/market_proto/src/readiness.rs#L24 "GATES")). The first six hold for every release ([`userland/capsule_market/src/install_ready/checks.rs:29`](../../../userland/capsule_market/src/install_ready/checks.rs#L29 "evaluate")):

1. Index signature: the operator signature over the catalogue verifies, or the registry row of a community release is proven to hold it ([`userland/capsule_market/src/install_ready/trust.rs:56`](../../../userland/capsule_market/src/install_ready/trust.rs#L56 "on_chain")).
2. Package present: the release names a package URL, a package hash and a manifest hash.
3. Publisher signature: the publisher signature over the release verifies.
4. Operator validation: the operator marked the release validated, or bonded machines reproduced a community release that the chain lists.
5. Architecture: the release runs on this kind of machine and needs kernel ABI 1 at most.
6. Attestation: the release carries a proof trailer hash, or is a `linux.` package whose proof this machine makes after checking its bytes, or was tagged at build on this machine.

Five more cover commerce, the release attest of the payee, guest policy, price and the bond of the seller; [the Marketplace window](../../using/marketplace.md) gives every row in its words. Beyond the gates:

- A release whose claim a jury refuted on the release registry is withdrawn, and INSTALL_READY answers not ready ([`userland/capsule_market/src/install_ready/withdrawn.rs:27`](../../../userland/capsule_market/src/install_ready/withdrawn.rs#L27 "withdrawn")).
- A paid install rests on PURCHASED, which settle answers only when the order the `Purchased` event names is proven from Settlement storage at the anchor ([`userland/capsule_nox_settle/src/handlers/purchased.rs:35`](../../../userland/capsule_nox_settle/src/handlers/purchased.rs#L35 "purchased")). One host serves the receipt, so the most a lying host can name is another real order of the same buyer, listing and price.
- The kernel asks the market again at install time; the window only queues the request ([the Marketplace window](../../using/marketplace.md)).

## Listing on chain

A sale for NOX is a work listing on `NoxWorkSettlement`. The wallet takes the entry, the bonded machine typed on the publisher screen (read back with `machineOf`) and the stake, has the keyring sign a LISTING statement, and only then builds the `list` call for the person to review ([`userland/capsule_wallet_nonos/src/wallet/publish/work_flow.rs:103`](../../../userland/capsule_wallet_nonos/src/wallet/publish/work_flow.rs#L103 "ENTRY_STATEMENT")). `list` requires an active machine signing under its current release and newest attestation, and a stake of at least one seat lock ([`nox/vyper/src/settle_listings.vy:67`](../../../nox/vyper/src/settle_listings.vy#L67 "list")). Each release row goes to `NoxListingRegistry.publish`, sent by the operator of an active machine, and a `withdraw` is final ([`nox/vyper/src/NoxListingRegistry.vy:100`](../../../nox/vyper/src/NoxListingRegistry.vy#L100 "publish"), [`nox/vyper/src/NoxListingRegistry.vy:135`](../../../nox/vyper/src/NoxListingRegistry.vy#L135 "withdraw")).

## Limits

- A local listing is proved by its start tag at build and never installs on another machine; it runs through the Terminal ([the Marketplace window](../../using/marketplace.md)).
- E8 is open: a `nonos dev build` receipt fails at the quote until `nonos dev publish` has the keyring quote it. The quoted receipt passes all seven links of `nonos-verify` with the note `quoted at publish, key not certified` ([`receipt_pass_tests.rs:55`](../../../nonos-verify/src/receipt_pass_tests.rs#L55 "a_receipt_quoted_at_publish_prints_its_note_and_both_values")), as no certificate yet ties the quoting key to the TPM of the machine ([gates](../../release/0.9.4-gates-city.md)).
- `nonos_dev_release_check` is a library no capsule depends on in this tree, and `verify_purchase` ([`userland/nonos_nox_receipt/src/verify/decide.rs:53`](../../../userland/nonos_nox_receipt/src/verify/decide.rs#L53 "verify_purchase")) has no caller outside its crate.
- The Agora between two machines over Nym (D4) is open.
- No on-chain listing exists: the contracts are not deployed ([README](README.md#status-first)).

## Check it yourself

```sh
cargo test --manifest-path userland/nonos_dev_listing/Cargo.toml
cargo test --manifest-path userland/nonos_receipt_check/Cargo.toml
cargo test --manifest-path userland/nonos_dev_release_check/Cargo.toml
cargo test --manifest-path userland/market_proofs/Cargo.toml
cargo run --manifest-path nonos-verify/Cargo.toml -- <receipt or proof bundle>
```
