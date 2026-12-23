# l2_proofs fuzz

A cargo-fuzz target for the requests net.l2 reads and the replies its NIC driver sends it, through
the capsule's own decode and receive, mounted by path as they ship over the stand-in nonos_libc of
the net proofs.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`l2_wire`](fuzz_targets/l2_wire.rs#L104 "fuzz_target!(") | Any bytes as a request: [`parse`](../../capsule_net_l2/src/protocol/decode.rs#L23 "pub fn parse") takes one exactly when its magic, version and declared payload hold, its op, id and payload then the bytes at their places ([`l2_wire.rs:66`](fuzz_targets/l2_wire.rs#L66 "the payload")), and a refused one names the same op and id. Any bytes as the NIC driver's reply to a receive: [`poll_frame`](../../capsule_net_l2/src/nic_client/rx/poll_frame.rs#L31 "pub fn poll_frame") asks once with a header of the receive op and no payload, takes a frame only from a reply of that op under the magic and version holding a zero status and the whole frame it declares, and reads a nonzero status as no frame ([`l2_wire.rs:101`](fuzz_targets/l2_wire.rs#L101 "a receive of a")). | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The handlers behind the decode, the ARP cache and the send path are not fuzzed here; ARP packets
  are read by `net_packets` of [net_proofs](../../net_proofs/fuzz/README.md).
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/l2_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run l2_wire -- -max_total_time=1800
```
