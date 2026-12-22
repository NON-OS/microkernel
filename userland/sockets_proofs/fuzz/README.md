# sockets_proofs fuzz targets

cargo-fuzz targets for net.sockets (`userland/capsule_net_sockets`): its
request header, its doorbells, its UDP POLL reply and its watch table. Each target runs the
shipped source, mounted by path, on arbitrary input and checks the
properties its file states at the top, beyond the absence of a panic.

| Target | Input and property |
|---|---|
| `sockets_core_doorbell` | Any bytes arriving from the pid of the net.core, taken as its doorbell by net.sockets' own intake: it never panics, and every doorbell it then rings in a client thread reads back as one, goes only to the waiter a client named, and carries the tokens of only that client and defined bits |
| `sockets_doorbell` | Any bytes a waiter thread could find in its inbox, read as a doorbell: the decode never panics, never names an entry past the bytes it has, and what it accepts encodes back to exactly the bytes it read |
| `sockets_request` | Any frame a client can send: the header decode never panics, agrees with an independent reading of the same 20 bytes in the order the checks are made, and the refusal reply names what the frame named |
| `sockets_udp_poll_reply` | Any reply net.core could send to net.sockets' UDP POLL: the call of the capsule and reply decode never panic, and accept exactly one well-formed answer, the one byte of an OK reply to the POLL it asked, and nothing else |
| `sockets_watch_body` | Any body a client can send to WATCH, UNWATCH or ARM: the reads never panic, and each agrees with an independent reading of the same bytes, the pad included |
| `sockets_watch_ops` | Any sequence of what clients and transports do to the watch table, from any number of processes and threads: it never panics, never holds more than its bounds, never has two doorbells out for one waiter, never hands out a sequence number twice, and never hands over bits nobody asked for |

Every target here is registered in `fuzz/targets.json` under `ci`.

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/sockets_proofs/fuzz
    cargo fuzz run sockets_core_doorbell -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`. See [fuzz/README.md](../../../fuzz/README.md)
for how CI runs them.
