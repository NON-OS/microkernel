# nsh_front_proofs

`nsh_front_proofs` compiles the pure modules of the `nsh.front` and `nsh.attest` capsules from their own sources, by `#[path]`, and tests them on the host ([`lib.rs:17`](src/lib.rs#L17 "nsh")): how an IPC reply is judged before it is read, how a session read ends, who is turned away while a session runs, what is said on the serial line, and that `nsh.front` holds no host secret. The enrolment challenge is checked against the operator tool `tools/nsh-enrol` itself (`Cargo.toml`). Protocol pages are in [nsh](../../docs/nsh/README.md).

## What it proves

| File | Tests | Property |
|---|---|---|
| [`turn_away.rs`](src/tests/turn_away.rs#L17 "BUSY") | 15 | a connection during a session is told BUSY and held until its peer goes or `HOLD_MS` passes, never more than `HELD_MAX` at once |
| [`read.rs`](src/tests/read.rs#L17 "read") | 8 | an empty read ends a session only when POLL says the client finished or left |
| [`net_rule.rs`](src/tests/net_rule.rs#L17 "nslookup") | 7 | `nslookup` and `ping` frames: every length checked before reading; only the reply to this echo counts |
| [`records.rs`](src/tests/records.rs#L17 "OP_RECORDS") | 6 | the `OP_RECORDS` frame splits only whole and within caps |
| [`accepted.rs`](src/tests/accepted.rs#L17 "accept") | 5 | the listener is reopened only when `net.sockets` says it is gone |
| [`attest_reply.rs`](src/tests/attest_reply.rs#L17 "frames") | 5 | `nsh.attest` answers are whole frames that `nsh.front` parses |
| [`relay_said.rs`](src/tests/relay_said.rs#L17 "relay"), [`refused_said.rs`](src/tests/refused_said.rs#L17 "refusal"), [`said.rs`](src/tests/said.rs#L17 "serial") | 5, 4, 4 | failures and refusals are said on the serial line, one line each |
| [`no_identity.rs`](src/tests/no_identity.rs#L17 "secret") | 4 | `nsh.front` compiles in no `include_bytes!`, no secret key type, no identity file path |
| [`unready.rs`](src/tests/unready.rs#L17 "plaintext") | 4 | a host that cannot serve says why in plaintext with a reason nsh/1 allows before keys |
| [`hello.rs`](src/tests/hello.rs#L17 "NKA") | 3 | a silent connection is closed at `HELLO_MS` (NKA-2026-010) |
| [`marks.rs`](src/tests/marks.rs#L17 "revocation") | 3 | a role table or revocation list older than one already served is refused |
| [`reply.rs`](src/tests/reply.rs#L17 "reply"), [`challenge.rs`](src/tests/challenge.rs#L17 "challenge") | 3, 3 | a reply is read only as far as written; the enrolment challenge is the one `nsh-enrol` computes |
| [`anchor.rs`](src/tests/anchor.rs#L17 "anchor"), [`host_keys.rs`](src/tests/host_keys.rs#L17 "sealed") | 2, 2 | anchor file forms; the host key sealed layout and label |

## Run it

```
cargo test --manifest-path userland/nsh_front_proofs/Cargo.toml
```

Run here on 2026-12-14: 83 tests passed, 0 failed.

## Limits

- Only the pure modules are mounted; the IPC, sockets and TPM calls of the capsules are not run here.
- The wire itself is [nsh_front_wire](../nsh_front_wire/README.md).
