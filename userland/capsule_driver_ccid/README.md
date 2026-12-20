# capsule_driver_ccid

Status: wired and signed, and held to no one. The kernel mirror
(`src/hardware/ccid_capsule`) embeds and spawns it under
`nonos-capsule-driver-ccid` wherever the inventory sees a USB host, after
the hub walker. Its trust set is in `nonos-data/trust/capsules`;
`microkernel-full-gui` does not name it, so no shipped image carries it. Its
endpoint is held `KERNEL_ONLY`: it finds a reader and says so, and serves
nobody until the project names the client.

## Role

`driver.ccid0` drives a USB CCID smart-card reader of the APDU kind (a
desk reader, a token built-in reader) on any USB host port, root or
virtual. One client at a time holds the reader, powers the cards in its
slots and passes them command APDUs, getting back response APDUs. The
APDUs pass through unread: what they say is the card and that of the client.

```text
client --NCCD--> driver.ccid0 --PC_to_RDR (bulk OUT)--> host --> reader --> card
                 driver.ccid0 <--RDR_to_PC (bulk IN)--- host
                 driver.ccid0 <--NotifySlotChange (interrupt IN)-- host
```

The reader finding, the bulk messages, the exchange and the slot memory
are pure (`src/ccid`); the host wire client is `nonos_usbnet`, and the
holder and the framing are `driver.cdc_acm0` (`owner.rs`, `frame.rs`),
mounted by path. This capsule adds the binding (`src/bind.rs`), the card
requests (`src/card.rs`, `src/ops.rs`, `src/session.rs`) and the loop
(`src/run.rs`, `src/pump.rs`, `src/gone.rs`).

## Parts

- [The microkernel and interface contracts, the wire and authority](docs/contracts.md)
- [The implemented surface, state, rules, lifecycle, failures and release](docs/runtime.md)

## Explicit non-goals today

No TPDU or character readers (T=0 and T=1 done on the host), no PIN pad
(Secure, 69h), no escape commands, no abort (control request ABORT), no
clock or data-rate setting, no more than one command in flight, no more
than one reader, and no APDU over one message (4096 bytes at most).

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/ccid_proofs && cargo test --release)` and
`(cd userland/kernel_proofs && cargo test --release)`.
