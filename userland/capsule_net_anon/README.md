# capsule_net_anon

## Role

`capsule_net_anon` is the Tor onion routing client (`net.anon`). What it takes from Tor, and
from where, is recorded in `PROTOCOL.md`. The capsule fetches and verifies Tor
microdescriptor consensus from the nine directory authorities of Tor, keeps one TLS link
to one guard, builds three-hop circuits with ntor over CREATE2 and EXTEND2, and carries
RELAY_BEGIN streams to an exit. It sits beside `net.nym` as the second privacy transport and
reaches the network only through `net.tcp`.

```text
SOCKS5 caller (frames 0, 1, 2) API caller (ANO1 header)
 \ /
 +------ service:4484 --------+
 |
 v
+--------------------------- net.anon ----------------------------+
| directory: fetch, inflate, RSA quorum, microdesc match |
| path: guard / middle / exit draw by consensus weights |
| link: one TLS session to the guard, CERTS + Ed25519 chain |
| circuits: CREATE2 / EXTEND2 with ntor, AES-128-CTR, SHA-1 digest |
| streams: RELAY_BEGIN, DATA, END, authenticated v1 SENDME |
+-----------------------------------------------------------------+
 | MkIpcCall | MkIpcCall
 v v
 net.tcp crypto_pool (RSA verify)
 |
 +--> authority DirPort (HTTP) +--> guard ORPort (TLS)
```

## Parts

- [The microkernel contract, the interface contract and authority](docs/contract.md)
- [Privacy, persistence and the runtime lifecycle](docs/lifecycle.md)
- [The failure model, the implemented surface and the wire format](docs/failures.md)
- [State ownership, operating rules, release and verification](docs/release.md)
