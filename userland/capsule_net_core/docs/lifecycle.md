# capsule_net_core: lifecycle and failures

This page covers how the capsule starts, runs and stops, how it fails and what
it implements today.

## Runtime lifecycle

At start, the capsule registers its names and serves at once, before any
interface is bound. Once a second `reevaluate` binds the stack to the best NIC
driver whose link is up, Wi-Fi cards first, then wired ones, and rebuilds it
when a better link appears. The same tick runs Wi-Fi autojoin: while no
interface is bound, it joins the first saved network in range, only when the
policy store says this boot keeps state, the radio switch is not off and the
driver can join. smoltcp runs DHCP; the lease sets the address, the default
route and the DNS server. A DNS lookup pumps the interface inside its handler
for up to three seconds, and no other caller is served meanwhile.

## Failure model

No device, link down, missing lease, DNS failure, malformed request, unsupported
operation, socket exhaustion, connection refusal, timeout, receive-empty, and
device TX/RX failure are explicit protocol results. They must not panic the
capsule or leak ownership of a caller socket handle.

## Current implemented surface

- Device RX/TX client modules are present.
- smoltcp interface construction and polling are present.
- DHCP, DNS, UDP, and TCP handler modules are present.
- Request parsing and bounded response helpers are present.
- Unknown operations reply with a protocol error.
