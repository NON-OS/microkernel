# capsule_driver_fido

Status: wired and signed, and held to no one. The kernel mirror
(`src/hardware/fido_capsule`) embeds and spawns it under
`nonos-capsule-driver-fido` wherever the inventory sees a USB host, after
the hub walker. Its trust set is in `nonos-data/trust/capsules`;
`microkernel-full-gui` does not name it, so no shipped image carries it. Its
endpoint is held `KERNEL_ONLY`: it finds a key and says so, and serves
nobody until the project names who may ask a key to sign.

## Role

`driver.fido0` drives a FIDO2 security key on CTAPHID, on any USB host
port, root or virtual. One client at a time holds the key and passes it
CTAP2 requests (command byte and CBOR), getting back the answers of the key.
Both pass through unread. The user of the key says yes by touching it; this
driver never answers for the key or for its user, and never sends a
request of its own but INIT and CANCEL.

```text
client --NFID--> driver.fido0 --CTAPHID reports (interrupt OUT)--> host --> key
                 driver.fido0 <--answer / KEEPALIVE (interrupt IN)--- host
```

The CTAPHID framing, reassembly, channel INIT and the request in flight
are pure (`src/ctaphid`). The application reader of the report descriptor is
`driver.usb_hid0` and the holder and framing are `driver.cdc_acm0`,
mounted by path. This capsule adds the binding (`src/bind.rs`,
`src/up.rs`), the requests (`src/request.rs`, `src/ops.rs`,
`src/session.rs`) and the loop (`src/run.rs`, `src/pump.rs`,
`src/gone.rs`).

## Parts

- [The microkernel and interface contracts, the wire format and authority](docs/contract.md)
- [The implemented surface, state, operating rules, privacy, the lifecycle and failures](docs/runtime.md)
- [Release target, evidence, checklists and verification](docs/release.md)

## Explicit non-goals today

No CTAP1/U2F messages (MSG, 83h), no WINK or LOCK, no answers over 4000
bytes, no more than one key, no NFC or BLE. A shared device is read in
its first configuration, the one usb_hid0 sets.
