# gitcred_proofs

Host proofs for [`nonos_gitcred`](../nonos_gitcred/README.md), the git
credential table that `capsule_keyring` keeps sealed and that
`capsule_terminal` asks for a token with RELEASE. The tests run the real
`nonos_gitcred` source as a dependency and hold every field rule at its limit,
path matching by whole segments, the sealed entry and index formats, the
refusal to roll one entry back, each release rule, and the wire frames
([`Cargo.toml`](Cargo.toml), [`src/lib.rs:21`](src/lib.rs#L21 "client_tests")).
No other crate depends on it; the fuzz target `gitcred_wire` builds on it.

## What it holds

| File | Role |
|---|---|
| [`src/rules_tests.rs`](src/rules_tests.rs#L23 "entry") | every rule of the credential table, at its edges |
| [`src/client_tests.rs`](src/client_tests.rs#L27 "reply") | the terminal side of RELEASE, and the HTTP header it builds |
| [`fuzz/fuzz_targets/gitcred_wire.rs`](fuzz/fuzz_targets/gitcred_wire.rs) | every frame, sealed entry and index the keyring could be handed |

## What it proves

| Property | Cite |
|---|---|
| Each field is taken at its limit and refused one byte past it | [limits](src/rules_tests.rs#L45 "each_field_is_taken_at_its_limit_and_refused_one_past_it") |
| A host, user or token that would break a header or a match is refused | [header bytes](src/rules_tests.rs#L68 "hosts_users_and_tokens_refuse_what_would_break_a_header_or_a_match") |
| Every spelling that could climb or alias a path is refused; a prefix covers whole segments only | [climb](src/rules_tests.rs#L81 "every_spelling_that_could_climb_or_alias_a_path_is_refused"), [segments](src/rules_tests.rs#L111 "a_prefix_covers_whole_segments_only") |
| A sealed plaintext reads back whole and nothing else does | [sealed](src/rules_tests.rs#L123 "a_sealed_plaintext_reads_back_whole_and_nothing_else_does") |
| The index refuses a slot ahead of its counter; only the latest blob for a slot loads | [index](src/rules_tests.rs#L166 "the_index_reads_back_and_refuses_a_slot_ahead_of_its_counter"), [rollback](src/rules_tests.rs#L206 "only_the_latest_blob_for_a_slot_loads_even_after_removal_and_reenrolment") |
| The table fills at sixteen entries; the same host and prefix replaces | [table](src/rules_tests.rs#L188 "enrolling_the_same_host_and_prefix_replaces_and_the_table_fills_at_sixteen") |
| A release needs every rule to hold and names the one that failed; tokens go to HTTPS alone; the longest prefix wins | [release](src/rules_tests.rs#L244 "a_release_needs_every_rule_to_hold_and_says_which_failed"), [https](src/rules_tests.rs#L302 "a_token_is_released_for_https_alone") |
| Removal needs the current generation | [removal](src/rules_tests.rs#L332 "removal_needs_the_current_generation") |
| Every frame is refused short of its last field or with a byte past it | [frames](src/rules_tests.rs#L346 "every_frame_is_refused_short_of_its_last_field_or_with_a_byte_past_it") |
| An entry wipes its token on drop | [wipe](src/rules_tests.rs#L382 "an_entry_wipes_its_token_and_drop_does_so") |
| The terminal request reads back as the keyring parses it; the header is spelled as RFC 7617 gives it | [client](src/client_tests.rs#L44 "the_request_reads_back_as_the_keyring_parses_it") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/gitcred_proofs/Cargo.toml
```

Run on 2026-12-14: 21 tests passed, 0 failed.

## Limits

The keyring and terminal capsules are not run: the tests call the shared
crate their code uses. The seal itself, its key and the store underneath are
outside this crate. No git server is contacted.
