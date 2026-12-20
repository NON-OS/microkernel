# capsule_driver_fido: surface, state, privacy, lifecycle and failures

This page covers the surface implemented today, state ownership, the operating rules, privacy and persistence, the runtime lifecycle and the failure model.

## Current implemented surface

- A HID interface with 64-byte interrupt IN and OUT endpoints whose
  report descriptor opens with usage page F1D0h, usage 1.
- A channel of its own from INIT at bind; CTAP2 keys only (the CBOR
  capability); a CTAP1-only key is not bound.
- One request at a time, keep-alives passed on, CANCEL.
- A composite key (an OTP keyboard beside the FIDO interface) is shared:
  usb_hid0 binds and configures it and claims its keyboard; this driver
  finds the shared slot (OP_SLOT_OF_PORT), never configures it again,
  claims the FIDO interface and drives only that. Either may leave first;
  the host keeps the slot until both have.

## State ownership

The capsule owns the slot of the key from bind until it leaves, its channel,
the holder and the request in flight.

## Operating rules

One holder at a time. Nothing is synthesised: no answer, no keep-alive,
no user presence. A request that ends without its answer (its client
gone, the key quiet) is cancelled and costs the channel; the next request
goes on a new one, so the late answer can never pass for its own. An
unread answer is dropped when its holder leaves.

## Privacy and persistence

Requests and answers are held only while in flight, for their holder, and
never logged or written anywhere. The log names the key (vendor and
product) and nothing it says.

## Runtime lifecycle

Spawned once, after the USB hosts and usb_hub0. It looks for a key every
second until one binds. While a request runs it reads the key every 5 ms
between requests; otherwise it waits in the kernel.

## Failure model

A key whose configuration, endpoints or INIT fails is not bound and is
tried again. A key quiet for 5 s mid-request fails it (-110). A holder
the kernel says is gone is let go within a second, its request cancelled.
A key that leaves its port is given back and its holder let go.
