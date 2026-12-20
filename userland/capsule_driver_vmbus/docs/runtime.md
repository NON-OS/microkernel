# capsule_driver_vmbus: lifecycle, failures, the wire and operating rules

This page covers the runtime lifecycle, the failure model, the surface implemented today, the wire format, state ownership and the operating rules.

## Runtime lifecycle

1. The claim and the grant.
2. INITIATE_CONTACT, versions newest first: 5.3, 5.2, 5.1, 5.0, 4.1, 4.0,
   3.0, 2.4. From 5.0 it goes on connection 4 and names SINT 2. Before 5.0
   it goes on connection 1 and names the interrupt page. Both forms name
   the two monitor pages and aim at VP 0.
3. The first version the host takes, and the message connection it names:
   1 or 4, or 4 when it names none. Another is refused, because the kernel
   would refuse the posts.
4. REQUESTOFFERS, then the offers gathered until ALLOFFERS_DELIVERED. A
   withdrawal among them is answered with RELID_RELEASED.
5. Each network, SCSI or IDE offer given a record (`MkHvChannel`).
6. The serve loop: a new offer is kept, named and given, and a withdrawn
   one is forgotten and its relid released. The kernel retires its record,
   revoking what its driver held.

## Failure model

Every bring-up step names its failure and gives back the grant and the
claim. A host contacted but whose offers do not all arrive is sent UNLOAD
first, so it forgets the contact. A host that does not answer the contact
in 5 s, or the offers in 10 s, fails that attempt. Attempts follow the
shared bounded schedule (`nonos_libc::start_driver`).

Until the gate lands of the SynIC, a message reaches the core only when it
polls from VP 0. That is always the case on a one-CPU guest.

## Current implemented surface

- VMBus 2.4 to 5.3, the contact in both forms, offers and withdrawals.
- The channel table, by relid, with interface, instance, sub-channel,
  connection, monitor and the record given.
- Storage and network channels given records for their drivers.

## Wire format

SynIC messages of type 1, 16 bytes of header and up to 240 of payload. The
channel messages are Linux `vmbus_channel_*` layouts: an 8-byte header,
then the fields.
- `initiate_contact`: 40 bytes.
- `version_response`: 16 bytes.
- `offer_channel`: 196 bytes. The interface GUID is at 8, the instance at
  24, the sub-channel index at 180, the relid at 184, the monitor at
  188/189, and the connection at 192.
- `rescind`: 12 bytes.
- `relid_released`: 12 bytes.

## State ownership

The host owns the channels; the core owns its view of them, and the
the pages of the contact for its life.

## Operating rules

- Open no channel and start no service from here; give only storage and
  network channels, each once.
- Print interface names, never instance GUIDs.
- Release a withdrawn relid at once.
