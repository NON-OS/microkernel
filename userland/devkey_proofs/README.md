# devkey_proofs

Host proofs for the developer key of the keyring, the key that signs `nonos dev publish` listings. The pure files of `capsule_keyring/src/devkey` are compiled here by path, so the tests run the code the keyring runs, and the shipping handler, dispatch and build switches that make calls are held to their source as text ([`Cargo.toml:3`](Cargo.toml#L3 "devkey"), [`src/lib.rs:17`](src/lib.rs#L17 "keyring")). They show that only a terminal may ask, that the person is asked on the kernel strip and nowhere else, that only an approval of exactly the asked digest seals, and that a release build has no signing path. The publish flow is in [developer tools](../../docs/release/0.9.4-what-is-new/developer-tools.md). 30 tests pass.

## What it holds

| Path | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `audit`, `callers`, `derive`, `flow`, `pending`, `publish`, `release`, `serial` and `wipe` from [`capsule_keyring`](../capsule_keyring/README.md) |
| [`tests/`](tests) | the tests below, run against `nonos_dev_listing`, `nonos_devkey` and the marketplace ABI ([`Cargo.toml:19`](Cargo.toml#L19 "nonos_dev_listing")) |

## What it proves

| File | Property |
|---|---|
| [`gate.rs`](tests/gate.rs) | only a terminal may ask; caller and build are checked before the root is touched; a release build has no signing path; the audit line holds nothing secret ([`gate.rs:78`](tests/gate.rs#L78 "a_release_build_has_no_signing_path")) |
| [`consent.rs`](tests/consent.rs) | the person is asked on the kernel strip and nowhere else ([`consent.rs:28`](tests/consent.rs#L28 "the_person_is_asked_on_the_kernel_strip_and_nowhere_else")) |
| [`names.rs`](tests/names.rs) | the name on the strip, the name the key is derived from and the name of the kept proposal are one value, so approving one app never signs for another ([`names.rs:65`](tests/names.rs#L65 "the_strip_the_key_and_the_kept_proposal_share_one_name")) |
| [`flow.rs`](tests/flow.rs) | an ask hands the kernel digest, nonce, release and app; an unreadable proposal never reaches the kernel; the table of waiting asks is bounded ([`flow.rs:60`](tests/flow.rs#L60 "a_proposal_or_release_that_does_not_read_never_reaches_the_kernel")) |
| [`poll.rs`](tests/poll.rs) | only the asker polls and only an approval seals; a decline or lapse signs nothing ([`poll.rs:49`](tests/poll.rs#L49 "a_decline_or_lapse_drops_the_ask_and_signs_nothing")) |
| [`withdraw.rs`](tests/withdraw.rs) | a second ask from one asker is busy; only the asker withdraws and the kernel is told once ([`withdraw.rs:45`](tests/withdraw.rs#L45 "only_the_asker_withdraws_and_the_kernel_is_told_once")) |
| [`publish.rs`](tests/publish.rs) | an approved publish is an index that verifies under the developer key; the key is this machine and app alone, the same every boot; two apps have unlinkable keys ([`publish.rs:94`](tests/publish.rs#L94 "two_apps_of_one_machine_have_keys_no_listing_links")) |
| [`trust.rs`](tests/trust.rs) | a versioned derivation context; the seed wiped on every path; the kernel hears a withdraw before the ask is dropped ([`trust.rs:61`](tests/trust.rs#L61 "the_seed_and_its_material_are_wiped_on_every_path")) |

## Run it

```sh
cargo test --manifest-path userland/devkey_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-devkey_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 30 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- The files that make calls (handler, dispatch, the publish ask) are checked as source text, not executed ([`consent.rs:19`](tests/consent.rs#L19 "include_str")).
- The kernel strip and its consent dialog are not run; the tests stop at the call the keyring makes.
- A signed listing says nothing about the Agora contracts; none is deployed.
