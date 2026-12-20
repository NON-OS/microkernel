# capsule_driver_ccid: runtime and release

What the driver implements, the state it owns, its operating rules, privacy, lifecycle and failures, and its release gates.

## Current implemented surface

- One reader: an interface of class 0Bh with a bulk pair and its CCID
  class descriptor, whose dwFeatures say short or extended APDU exchange.
- Every slot it has up to 63, one command at a time, each under its own
  sequence number; an answer to another is let go. A slot past 63 is
  refused (-22): the driver could not remember it was powered, and CLOSE
  would leave its card live.
- Each bulk IN transfer one message: an answer whose dwLength runs past
  the transfer that brought it was cut short and is passed over, never
  joined to the next.
- Time extensions from the card, up to 64 in a row, each waited 3 s.
- Slot changes from the interrupt IN endpoint where it has one.

## State ownership

The capsule owns the slot of the reader from bind until it leaves, the holder,
the sequence number, and which slots the holder powered or the reader
said changed.

## Operating rules

One holder at a time. A card is never handed from one holder to the next
in the state the first left it (a PIN verified, an application chosen):
every slot a holder powered is powered off when it closes, when the kernel
says it is gone, or when another opens after it died. APDUs are not read,
kept or logged.

## Privacy and persistence

Nothing a card says is kept past the reply it rides in, and nothing is
written anywhere. The log names the reader (vendor and product) and never
an ATR or an APDU.

## Runtime lifecycle

Spawned once, after the USB hosts and usb_hub0. It looks for a reader every
second until one binds. While the reader is held it looks at slot changes
every 20 ms between requests; otherwise it waits in the kernel.

## Failure model

A reader whose bulk pipes or configuration is refused is not bound and is
tried again. A TPDU or character reader is named once and left. A refused
slot-change endpoint leaves the reader working without `changed`. A halted
pipe is cleared and the command answered -5. A holder the kernel says is
gone is let go within a second, its cards powered off. A reader that
leaves its port is given back and its holder let go.

## Release target

Desk readers and readers built into tokens, for one client the project
names: an OpenPGP or PIV card agent, or a national ID client.

## Release evidence

`ccid_proofs` covers the reader finding, the messages, the length of the ATR,
the exchange (each transfer one message, an answer cut short passed over
and never joined to the next, late answers, time extensions and their
bound, time running out, halted pipes) and the slot memory. The held-table proofs
in `kernel_proofs`. No boot yet.

## Release checklist

- the project names the client the endpoint is held to.
- Signed as a separate step and added to the features of an image.
- A boot with a reader. QEMU `usb-ccid` (as recalled, unverified) is one
  to try first.

## Real hardware bring-up checklist

- A desk reader: an ATR read, SELECT of a PIV applet answered 90 00.
- A card pulled and another put in between two STATUS: `changed` is 1.
- The holder killed with a card powered: the card is powered off.
