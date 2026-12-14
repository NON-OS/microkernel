# nonos_htp_time

The offset of the local clock, worked out from HTTP `Date` answers fetched
through Tor or Nym, as htpdate reads them, with no clear NTP. Each answer
bounds the offset to an interval, the interval most hosts agree on is kept
(Marzullo), and each request is timed to land on a server second boundary so
the interval halves with every answer ([`src/lib.rs:18`](src/lib.rs#L18 "htpdate")).
It is `no_std` with `alloc` and has no dependencies ([`Cargo.toml`](Cargo.toml)).
In this tree only `net_proofs` depends on it; no capsule links it yet.

## What it holds

| Function | Role |
|---|---|
| [`date::parse`](src/date.rs#L29 "parse") | an IMF-fixdate `Date` value (RFC 9110 5.6.7) as Unix seconds; obsolete forms are not read |
| [`interval::bounds`](src/interval.rs#L32 "bounds") | the offsets one answer allows, server minus local in ms; `None` for an answer that came back before it went |
| [`interval::agreed`](src/interval.rs#L43 "agreed") | the interval inside the most answers, and how many that is |
| [`interval::offset`](src/interval.rs#L71 "offset") | one offset, when the agreed interval is narrow enough |
| [`aim::wait_ms`](src/aim.rs#L24 "wait_ms") | how long to wait so the next request reaches the server as its second turns |

## Run it

The crate has no tests of its own: `cargo test` on it ran 0 tests on
2026-12-14. Its proofs are in `net_proofs`, where the filter below ran 5
tests, all passed, on 2026-12-14
([`../net_proofs/src/lib.rs`](../net_proofs/src/lib.rs#L63 "htp")):

| Property | Cite |
|---|---|
| Every answer holds the true offset | [bounds](../net_proofs/src/htp_tests.rs#L32 "every_answer_holds_the_true_offset") |
| Most hosts outvote a liar | [agreed](../net_proofs/src/htp_tests.rs#L45 "most_hosts_outvote_a_liar") |
| Aimed requests bring one host within half a second | [aim](../net_proofs/src/htp_tests.rs#L62 "aimed_requests_bring_one_host_within_half_a_second") |
| The RFC example and every day of four centuries read back; nothing but a real IMF-fixdate is read | [date](../net_proofs/src/htp_date_tests.rs#L45 "the_rfc_example_and_every_day_of_four_centuries_read_back") |

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/net_proofs/Cargo.toml htp
```

## Limits

It fetches nothing and sets no clock: the caller brings the answers and their
local send and receive times. A majority of lying hosts moves the agreed
interval. Nothing in the tree calls it at boot yet.
