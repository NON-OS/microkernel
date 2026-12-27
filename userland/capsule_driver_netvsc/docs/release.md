# capsule_driver_netvsc: release

This page covers the release target, the release evidence, the release
checklist, explicit non-goals today, and verification.

## Release target

Network on a Hyper-V Generation 2 guest (and Azure): a DHCP lease and
traffic through net.core, on the drawn address where MAC spoofing is on and
on the host-assigned one, said so, where it is off ([Capsule.mk](../Capsule.mk#L1-L6 "netvsc")).

## Release evidence

`netvsc_proofs` runs the shipping source ([`lib.rs:17-19`](../../netvsc_proofs/src/lib.rs#L17-L19 "netvsc")) against a Hyper-V network host
model: the `nonos_vmbus` host model for the GPADLs, the open and the close,
and a network VSP written from the netvsp of OpenVMM (the host side Microsoft
publishes); past it, a switch with a DHCP server ([`mod.rs:17-22`](../../netvsc_proofs/src/model/mod.rs#L17-L22 "Hyper")), each netvsp behaviour cited
to its line ([`netvsp.rs:17-19`](../../netvsc_proofs/src/model/netvsp.rs#L17-L19 "netvsp")). It covers the
start in the order of netvsp and an older version with its NDIS version ([`start.rs:26`](../../netvsc_proofs/src/tests/start.rs#L26 "the_start_goes_in_netvsps_order_on_the_newest_version"),
[`start.rs:43`](../../netvsc_proofs/src/tests/start.rs#L43 "an_older_host_is_spoken_to_in_its_version_with_its_ndis")),
frames both ways and every receive range given back ([`frames.rs:38`](../../netvsc_proofs/src/tests/frames.rs#L38 "frames_come_in_and_every_range_is_given_back")),
a range past the buffer ([`frames.rs:67`](../../netvsc_proofs/src/tests/frames.rs#L67 "a_range_past_the_receive_buffer_is_passed_over_and_still_completed")),
sections held by the host ([`frames.rs:83`](../../netvsc_proofs/src/tests/frames.rs#L83 "sections_held_by_the_host_run_out_and_a_send_waits_its_bound")),
a broken ring ([`frames.rs:116`](../../netvsc_proofs/src/tests/frames.rs#L116 "a_broken_host_ring_kills_the_link")), the
messages held to their lengths ([`messages.rs:83`](../../netvsc_proofs/src/tests/messages.rs#L83 "messages_from_the_host_are_held_to_their_own_lengths")),
the DISCOVER against the egress rules ([`messages.rs:109`](../../netvsc_proofs/src/tests/messages.rs#L109 "the_discover_carries_only_what_the_egress_rules_allow")), and the
station address: kept where the host carries it, refused at once, and
fallen back only after the whole bounded wait ([`station.rs:43-70`](../../netvsc_proofs/src/tests/station.rs#L43-L70 "a_host_that_carries_the_drawn_address_keeps_it")).
QEMU has no network VSP, so a boot is on Hyper-V.

## Release checklist

- Signed manifest and kernel mirror present (`driver_netvsc` keys, [`embed.rs:23-25`](../../../src/hardware/netvsc_capsule/embed.rs#L23-L25 "userland")).
- `netvsc_proofs` and `nonos_vmbus` tests pass ([Cargo.toml](../../netvsc_proofs/Cargo.toml#L12 "netvsc_proofs")).
- A Hyper-V Generation 2 guest gets a DHCP lease through it, with MAC
  spoofing on (the drawn address) and off (the fallback, and its line).

## Explicit non-goals today

No sub-channels or receive-side scaling (one adapter, one channel, [`discover.rs:39`](../src/discover.rs#L39 "first")), no checksum or
segmentation offload, no VLAN, no SR-IOV data path switch, no interrupts ([Capsule.mk](../Capsule.mk#L20-L21 "Irq")).

## Verification

- Build: `make -B nonos-mk-driver-netvsc` ([`nonos-mk/capsule.mk:255`](../../../nonos-mk/capsule.mk#L255 "nonos"))
- Proofs: `cd userland/netvsc_proofs && cargo test --release` ([Cargo.toml](../../netvsc_proofs/Cargo.toml#L12 "netvsc_proofs"))
- Static gate: `bash nonos-ci/run-static-checks.sh` ([`run-static-checks.sh:2`](../../../nonos-ci/run-static-checks.sh#L2 "Static"))
