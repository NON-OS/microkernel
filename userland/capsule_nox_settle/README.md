# capsule_nox_settle

## Role

`capsule_nox_settle` reads the chain and broadcasts for the meter, the wallet
and the store. It holds no key. It reads views from a fixed table,
checks and quotes intents against a fixed kind table (refusing any that sends
ETH, as no call of any kind is payable), fetches a release
bytes and verifies their hash, and sends transactions a key holder signed. Its
wire is `settle_proto`.

```text
meter (payment) / wallet / store
        |  settle_proto: READ, INTENT, GAS, CHANNEL_STATE, OPENED, BROADCAST, FETCH, SETTLE
        v
capsule_nox_settle --> Route::for_wallet(): the Nym mixnet or Tor
                   --> an RPC host (TLS by nonos_tls, the chain checked)
```

## Parts

- [The microkernel contract and the route](docs/route.md)
- [The contracts it names, and its ops](docs/ops.md)
