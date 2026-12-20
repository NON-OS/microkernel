# fido_proofs

Host proofs for the FIDO2 security key driver (`capsule_driver_fido`). The
CTAPHID core of the driver is mounted with `#[path]` at the path the driver
names, `crate::ctaphid`, and driven over the mock USB bus of
`usbnet_proofs`, so the tests run the key finding, framing, channel INIT and
request job that the capsule builds ([`src/lib.rs:10`](src/lib.rs#L10 "ctaphid"),
[`Cargo.toml`](Cargo.toml)). No other crate depends on it.

## What it holds

| Path | Role |
|---|---|
| [`src/ctaphid/mod.rs`](src/ctaphid/mod.rs#L22 "assemble") | the CTAPHID files of the driver, mounted once each |
| [`src/keyside.rs`](src/keyside.rs#L6 "ep") | a key as the host sees it, written from the specification, not from the driver |
| [`src/frame_sweep/model.rs`](src/frame_sweep/model.rs#L17 "Hearing") | what a sound host hears on one channel, stated apart from the assembler |
| [`src/frame_sweep/build.rs`](src/frame_sweep/build.rs#L12 "CID"), [`lie.rs`](src/frame_sweep/lie.rs#L13 "tell") | seeded report streams, and one lie told in each |

## What it proves

| File | Property | Cite |
|---|---|---|
| `key_tests.rs` | a HID interface is a candidate key only with both 64-byte interrupt endpoints | [key](src/key_tests.rs#L9 "a_key_has_its_in_and_out_endpoints") |
| `talk_tests.rs` | a request goes out as whole 64-byte reports; a channel is taken only from the INIT answer carrying the host nonce | [talk](src/talk_tests.rs#L23 "a_request_is_its_first_report_then_continuations") |
| `job_tests.rs` | keep-alives say why a request waits; the answer is taken once; other channels never touch it | [job](src/job_tests.rs#L12 "keep_alives_say_the_key_waits_for_a_touch") |
| `hostile_tests.rs` | a keep-alive is taken only with a known status and one byte; a channel of zeroes is no channel | [hostile](src/hostile_tests.rs#L15 "a_keep_alive_is_taken_only_with_a_known_status_and_one_byte") |
| `frame_sweep_tests.rs` | over seeded streams the assembler hears exactly what the model hears, and after any one lie exactly the honest messages | [sweep](src/frame_sweep_tests.rs#L26 "every_sound_stream_is_heard_message_by_message") |
| `getinfo_tests.rs` | a GetInfo answer gives the versions its key names; a failure status, a cut, an indefinite length, a count past the bytes or nesting past `DEPTH` is refused; the request goes out once and keep-alives are waited through | [getinfo](src/getinfo_tests.rs#L48 "a_key_answer_gives_its_versions"), [wire](src/getinfo_wire_tests.rs#L31 "get_info_asks_once") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/fido_proofs/Cargo.toml
```

Run on 2026-12-14: 18 tests passed, 0 failed.

## Limits

The key model and the sweep rule cite CTAP 2.x section 11.2 as recalled and
unverified ([`src/keyside.rs`](src/keyside.rs#L6 "ep")); no real key has been
run against these tests. The capsule files outside `ctaphid/` (bind, pump,
session, the IPC wire) are not mounted here, and of the CTAP2 a message carries
only the versions of a GetInfo answer are read ([`src/lib.rs:12`](src/lib.rs#L12 "getinfo"));
the rest is passed through, not decoded. The GetInfo reader has a fuzz target ([fuzz](fuzz/README.md)).
