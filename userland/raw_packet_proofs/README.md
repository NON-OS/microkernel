# raw_packet_proofs

Host proofs for [`nonos_raw_packet`](../nonos_raw_packet/src/lib.rs), the packet rule and readers of `net.raw`: what a client may send through the lab card and how frames off it are read ([`Cargo.toml:4`](Cargo.toml#L4 "nonos_raw_packet")). Each reader is checked against packets built here and against the readers of `smoltcp`, which `net.core` runs; the admission rule is checked against every way a packet can fail it. No other crate depends on it; the flake runs it as `proofs-raw_packet_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it holds

| File | Role |
|---|---|
| [`build.rs`](src/build.rs#L27 "syn") | whole IPv4 packets with TCP, UDP or ICMP payloads and right checksums; [`build/header.rs`](src/build/header.rs#L26 "reheader") edits that keep the header checksum right |
| [`admit_tests.rs`](src/admit_tests.rs#L38 "a_syn_a_datagram_and_an_echo_from_the_card_to_a_lab_host_go") with `reach.rs`, `whole.rs` | the admission rule, one refusal at a time |
| [`read_tests.rs`](src/read_tests.rs#L32 "the_checksum_is_rfc_1071s") with `ip.rs`, `link.rs`, `strict.rs` | the readers |
| [`fuzz/fuzz_targets/`](fuzz/fuzz_targets/raw_admit.rs#L16 "net.raw") | `raw_admit`, `raw_frame`, `raw_ipv4_vs_smoltcp` |

## What it proves

| Property | Test |
|---|---|
| A SYN, a datagram and an echo from the card address to a lab host are admitted; any other source address is refused | [`admit_tests.rs:38`](src/admit_tests.rs#L38 "a_syn_a_datagram_and_an_echo_from_the_card_to_a_lab_host_go"), [`:50`](src/admit_tests.rs#L50 "a_packet_from_any_other_address_is_refused") |
| Only hosts on lab networks are reached; other protocols and ICMP error reports are refused | [`reach.rs:25`](src/admit_tests/reach.rs#L25 "only_hosts_on_lab_networks_are_reached"), [`:49`](src/admit_tests/reach.rs#L49 "other_protocols_and_icmp_error_reports_are_refused") |
| A packet that does not read whole, or whose UDP length disagrees, is refused | [`whole.rs:25`](src/admit_tests/whole.rs#L25 "a_packet_that_does_not_read_whole_is_refused"), [`:53`](src/admit_tests/whole.rs#L53 "a_datagram_whose_length_disagrees_with_the_packet_is_refused") |
| The checksum is that of RFC 1071; a network refuses host bits in its address; the rate is a burst then a steady flow, and a clock going back adds nothing | [`read_tests.rs:32`](src/read_tests.rs#L32 "the_checksum_is_rfc_1071s"), [`:46`](src/read_tests.rs#L46 "a_network_holds_its_hosts_and_refuses_host_bits_in_its_address"), [`:59`](src/read_tests.rs#L59 "the_rate_is_a_burst_then_a_steady_flow_and_a_clock_going_back_adds_nothing") |
| IPv4, TCP, UDP and ICMP read back what was written, and `smoltcp` agrees | [`ip.rs:29`](src/read_tests/ip.rs#L29 "ipv4_tcp_udp_and_icmp_read_back_what_was_written_and_smoltcp_agrees") |
| Ethernet and ARP read back and refuse what they do not carry | [`link.rs:24`](src/read_tests/link.rs#L24 "ethernet_and_arp_read_back_and_refuse_what_they_do_not_carry") |
| Every single bit flipped in an IPv4 header is caught; a UDP checksum of zero means none; an ICMP error quotes its header | [`strict.rs:24`](src/read_tests/strict.rs#L24 "every_single_bit_flipped_in_an_ipv4_header_is_caught"), [`:38`](src/read_tests/strict.rs#L38 "a_udp_checksum_of_zero_means_none_and_any_other_must_hold"), [`:51`](src/read_tests/strict.rs#L51 "an_icmp_error_quotes_the_header_it_is_about") |

The fuzz targets widen these to any bytes: the rule never panics and admits only whole TCP, UDP or non-error ICMP from the card to a lab host ([`raw_admit.rs:16`](fuzz/fuzz_targets/raw_admit.rs#L16 "panics")), and the IPv4 reader accepts nothing `smoltcp` refuses ([`raw_ipv4_vs_smoltcp.rs:16`](fuzz/fuzz_targets/raw_ipv4_vs_smoltcp.rs#L16 "smoltcp")).

## Run it

```sh
cargo test --manifest-path userland/raw_packet_proofs/Cargo.toml
```

Not run here on 2026-12-14: the offline registry has no `smoltcp`. The tree holds 14 `#[test]` functions.

## Limits

- `smoltcp` is the reference, not a specification; where both readers agree on a wrong answer, these tests pass.
- It checks the rule and the readers, not the `net.raw` capsule loop or the card driver; see [the frame path](../../docs/drivers/ethernet/frame-path.md).
