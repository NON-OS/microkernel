# route_choice

The crate `nonos_route_choice`: the one place the network choice of the person is read from the policy store and mapped to Nym, Tor or Direct ([`lib.rs:17`](src/lib.rs#L17 "once")). Every reader of the choice calls it, among them `capsule_net_core`, `capsule_net_dns`, `capsule_net_sockets`, `capsule_browser`, `capsule_settings` and `shield_core`; [`check-route-choice.py`](../../nonos-ci/check-route-choice.py#L7 "outside") fails a build in which any other Rust file names the stored field. It is `no_std` with no allocation, and no failure enters it, so a refusal elsewhere can never become a different route here.

## What it holds

| File | Role |
|---|---|
| [`choice.rs`](src/choice.rs#L56 "choice") | the stored byte to a `Chosen`: the route and how it was reached (`Stored`, `Unknown`, `Unread`, `NotBuilt`) |
| [`app.rs`](src/app.rs#L28 "choice_for") | the route an app grant names, Nym or Tor, over the system default |
| [`read.rs`](src/read.rs#L27 "read") | asks the policy store afresh on each call, so a change in Settings holds from the next connection |

## How it maps

An unknown byte or a store that did not answer is Nym, never Direct ([`choice.rs:64`](src/choice.rs#L64 "Unknown")):

[`src/choice.rs:59-65`](src/choice.rs#L59 "DIRECT")
```rust
        Some(route::DIRECT) => Chosen { choice: Choice::Direct, how: How::Stored },
        #[cfg(not(feature = "direct-route"))]
        Some(route::DIRECT) => Chosen { choice: Choice::Nym, how: How::NotBuilt },
        Some(route::TOR) => Chosen { choice: Choice::Tor, how: How::Stored },
        Some(route::NYM) => Chosen { choice: Choice::Nym, how: How::Stored },
        Some(_) => Chosen { choice: Choice::Nym, how: How::Unknown },
        None => Chosen { choice: Choice::Nym, how: How::Unread },
```

`Direct`, the route that leaves in the clear, exists only with the `direct-route` feature, which development and lab builds alone carry ([`Cargo.toml:26`](Cargo.toml#L26 "direct-route")); in a release build a stored Direct byte reads as Nym.

## Run it

```sh
cargo test --manifest-path userland/route_choice/Cargo.toml
```

Run on 2026-12-14: it builds and runs 0 tests; the crate has none. Its behaviour is held by the proofs of its users, for example `route_link_proofs` and `capsule_settings_proofs`, and by `check-route-choice.py --selftest`.

## Limits

- It names the route; it does not open a connection or check that Nym or Tor is up.
- See [networking and privacy routes](../../docs/09-networking-and-privacy-routes.md).
