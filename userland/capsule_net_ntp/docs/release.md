# capsule_net_ntp: wire, state, rules and release

This page gives the wire format, the state the capsule owns, its operating rules, and its release target, evidence and checklist.

## Wire format

two layers. the IPC leg to `net.udp` is the shared 20 byte little-endian stack
header (`userland/capsule_net_ntp/src/udp_client/header.rs`):

```text
offset  size  field
0       4     magic = 0x4E554450 ("NUDP")
4       2     version = 1
6       2     op
8       2     errno (reply only; zero in a request)
10      2     reserved
12      4     request_id
16      4     payload_len
20      ...   payload
```

the payload is the 48 byte SNTP packet (`userland/capsule_net_ntp/src/sntp.rs`). `build_request` writes a
version 4 client request whose transmit time is a random word from the CPU
(`src/nonce.rs`); that value is the 8 byte nonce the reply must echo. `parse_reply` takes a reply
only when it is 48 bytes, mode 4, version 3 or 4, stratum 1 to 15, leap indicator
not 3, and its originate timestamp equals the nonce. the transmit seconds are
read across the 2036 era rollover.

## State ownership

stateless across turns beyond the request buffer and the last nonce held for the
pending exchange. no table, no files, no sessions. the one piece of system state
it writes is the kernel wall clock offset, through `MkTimeAdjust`, which the
kernel owns.

## Operating rules

- ask `direct_refusal()` every turn; touch the network only once Direct is the
  default.
- bind local port 50123; treat `E_PORT_IN_USE` as success.
- accept a reply only from 162.159.200.1 port 123 that passes every check and
  echoes the nonce.
- refuse a transmit time before 1970; leave the out-of-range guard to the kernel.
- apply the accepted time with `MkTimeAdjust` and sleep 15 minutes.

## Release target

0.9.2.

## Release evidence

`userland/net_proofs` includes `userland/capsule_net_ntp/src/sntp.rs` and checks the request and the
reply rules. `userland/route_link_proofs` includes `userland/capsule_net_ntp/src/decide.rs` and holds it,
with `direct_refused`, for every default. the `nonos-ntp-smoketest` feature adds
`capsule-serial-debug` so the `[NTP]` markers can be read.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x40001C`.
- [ ] the capsule stays silent on an anonymous-network default (`route_link_proofs`).
- [ ] the reply rules in `userland/capsule_net_ntp/src/sntp.rs` hold (`net_proofs`).
- [ ] the kernel mirror `src/userspace/capsule_net_ntp` requests the same mask
      plus optional Debug.
