# agentproof_receipt_proofs

Host proofs for [`agentproof_receipt`](../agentproof_receipt/README.md). A fixture builds a whole receipt signed by a P-256 attestation key the proofs hold, using the builders of `nsh_attest_proofs` mounted unchanged, and each test changes one thing and shows the verifier refuses it by name ([`Cargo.toml:18`](Cargo.toml#L18 "P-256"), [`src/lib.rs:24`](src/lib.rs#L24 "nsh_attest_proofs")). The crate is `cfg(test)` only ([`src/lib.rs:19`](src/lib.rs#L19 "cfg")).

## What it holds

| Path | Holds |
|---|---|
| [`src/fixture.rs`](src/fixture.rs) | a supervisor whose slot 0 binds this app to this box, and a v6 document for the challenge of the receipt |
| [`src/fixture_bytes.rs`](src/fixture_bytes.rs) | the fixture written as the job writes it |
| [`src/fixture_trust.rs`](src/fixture_trust.rs) | the trust the fixture verifies under |
| [`src/tests/`](src/tests/mod.rs) | the tests below |

## What it proves

| File | Property |
|---|---|
| [`verifies.rs`](src/tests/verifies.rs) | a whole receipt verifies ([`verifies.rs:26`](src/tests/verifies.rs#L26 "a_whole_receipt_verifies")) |
| [`encoding.rs`](src/tests/encoding.rs) | any one byte flipped, any cut, tail or other version is refused ([`encoding.rs:26`](src/tests/encoding.rs#L26 "any_one_byte_flipped_is_refused")) |
| [`refusals.rs`](src/tests/refusals.rs) | the record must be a finished seal by a trusted supervisor; slot 0 must be this app in this box ([`refusals.rs:45`](src/tests/refusals.rs#L45 "slot_0_must_be_this_app_in_this_box")) |
| [`doc_refusals.rs`](src/tests/doc_refusals.rs) | the document is signed for this receipt by the pinned AK from a trusted release, with the IOMMU enforcing; unsigned parts carried are refused ([`doc_refusals.rs:31`](src/tests/doc_refusals.rs#L31 "the_doc_must_be_signed_for_this_receipt_by_the_pinned_ak_and_release")) |
| [`doc_clear_tests.rs`](src/tests/doc_clear_tests.rs) | the writer clear by layout equals the reader clear ([`doc_clear_tests.rs:29`](src/tests/doc_clear_tests.rs#L29 "the_layout_clear_is_the_readers_clear")) |
| [`registry.rs`](src/tests/registry.rs) | entries must fold to the signed root; the verdict names each capsule that held Network ([`registry.rs:48`](src/tests/registry.rs#L48 "entries_that_do_not_fold_to_the_signed_root_are_refused")) |
| [`release.rs`](src/tests/release.rs) | a development image verifies and is not a release; a boot with no capsule is not a release ([`release.rs:52`](src/tests/release.rs#L52 "a_development_image_verifies_and_is_not_a_release")) |
| [`release_bodies.rs`](src/tests/release_bodies.rs), [`release_walk.rs`](src/tests/release_walk.rs) | the walk takes PCR 14 events alone, as the `nsh_attest` replay does; capsules that do not replay are refused ([`release_walk.rs:51`](src/tests/release_walk.rs#L51 "capsules_that_do_not_replay_are_refused")) |
| [`pin.rs`](src/tests/pin.rs) | a pin is given only for a receipt that verifies under it, and trusts no receipt signed by another key ([`pin.rs:64`](src/tests/pin.rs#L64 "a_pin_trusts_no_other_receipt_signed_by_another_key")) |
| [`says.rs`](src/tests/says.rs), [`cli.rs`](src/tests/cli.rs) | what the command prints; exit 0, 1 by name, 2 for a bad trust file ([`cli.rs:52`](src/tests/cli.rs#L52 "a_refusal_exits_1_by_name_and_a_bad_trust_file_2")) |
| [`vectors.rs`](src/tests/vectors.rs) | the box field cap of 255 bytes, the challenge from its definition, the fuzz corpus holds a whole receipt ([`vectors.rs:36`](src/tests/vectors.rs#L36 "the_challenge_is_its_definition")) |
| [`sweep.rs`](src/tests/sweep.rs) | the seeded sweep the fuzz target shares: no mutated receipt panics or verifies ([`sweep.rs:41`](src/tests/sweep.rs#L41 "no_mutated_receipt_panics_or_verifies")) |

## Run it

```sh
cargo test --manifest-path userland/agentproof_receipt_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-agentproof_receipt_proofs -L
```

Not run here on 2026-12-14: the offline build passed four minutes without finishing. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- The attestation key, quotes and documents are made by the fixture, not by a TPM; no hardware TPM is exercised.
- The receipt status in [the receipt page](../../docs/agentproof/receipt.md) stands: nothing has run on hardware and no release image has made a receipt.
