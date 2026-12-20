# capsule_net_raw

## Role

`capsule_net_raw` is `net.raw`, the raw sockets of a lab build. A client holding
RawNetInject sends IPv4 packets it built itself on the lab card; a client
holding RawNetCapture reads the frames that card hears. The lab card is a
second card, separate from the uplink of the person, that the kernel holds to
`net.raw` alone. No stack capsule is involved: `net.raw` talks to the lab
card driver directly and builds only the Ethernet and ARP framing around a
the packet of the client.

```text
client capsule (RawNetInject / RawNetCapture)
    |
    | NRAW v1 requests over MkIpc (MkIpcCall -> MkIpcRecvFrom / MkIpcReply)
    v
net.raw -- MkCapCheck on the bits of the caller for every OPEN, SEND, RECV
    |     -- nonos_raw_packet::admit, per-socket token bucket, lab ARP
    |     -- 128-frame capture ring, 32-entry neighbour table
    |
    |-- NNET v1 over MkIpcCall --> driver.virtio_net1 --> lab card (lab segment)
    |
    '-- NCMP op 0x000A over MkIpcCall --> compositor (privacy band, raw network mark)
```

Only a kernel built with `nonos-lab-raw-net` builds it in: the feature
`nonos-capsule-net-raw` requires it, and the `lab` profile is the one profile
that turns it on (`docs/build/profiles.md`).

## Parts

- [The microkernel contract, the interface contract, authority, privacy and the runtime lifecycle](docs/contract.md)
- [The failure model, the implemented surface, the wire format and state ownership](docs/failures.md)
- [Operating rules, release target, evidence and checklist, non-goals and verification](docs/release.md)
