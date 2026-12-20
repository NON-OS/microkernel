# capsule_net_dns

## Role

`capsule_net_dns` is the DNS resolver of the split network stack. it builds a
query, sends it over `net.udp` to one upstream resolver, checks that the answer
is a reply to that query, and keeps a small cache of A records.

```text
net.sockets / client capsule
    |
    | net.dns requests over MkIpc (20-byte "NDNS" envelope)
    v
net.dns -- query, answer check, cache --> net.udp --> upstream resolver
            (MkIpcCall to net.udp; MkServiceLookup finds it)
```

the desktop image does not carry it: there `net.core` registers the `net.dns`
name and answers A lookups through smoltcp. it is built into the
`microkernel-input-e2e-ps2` test image.

## Parts

- [The microkernel contract, the interface contract, authority, privacy, lifecycle, failures and the implemented surface](docs/contract.md)
- [The wire format, state ownership, operating rules, release and verification](docs/release.md)
