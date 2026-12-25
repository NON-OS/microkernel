# xhci_proofs: the event ring

This page covers the event ring, the one structure the controller writes and
the driver reads, and what is proved about it.

## Event ring

The event ring is the one structure the controller writes and the driver
reads, so every field of an event TRB is that of the controller: the cycle bit,
the type, the completion code, the slot and endpoint ids, the residual length
and the 64-bit pointer. `src/event_ring/` runs the `EventRing` of the driver
and every function that reads it (the interrupt drain, the command and
transfer completion waits, the interrupt-IN poll, the bulk transfer and
Enable Slot) over host memory. The shim `mk_dma_map` hands the driver
`DmaPool` page-aligned host memory at a bus address of its own, above 4 GiB,
so a driver that gave the controller a virtual address, or dropped the high
half of a bus address, would fail here.

The other side is a producer written from xHCI 1.2 section 4.9.4. It finds
the segment through the ERSTBA and ERSTSZ the driver programmed, posts events
with its own producer cycle state, flips that state at the end of the
segment, refuses to write over an event the driver has not handed back
through ERDP, and fills the rest of the page of the segment with TRBs that look
valid under either cycle state, so a read past the segment shows.

- Dequeue (`dequeue_tests`, `dequeue_start_tests`): a TRB whose cycle bit
  does not match is not read. From every starting dequeue index, three laps
  in batches of 1, 7 and 63 read every event once, in order, never past the
  segment, with the cycle state flipped at each wrap; after a full lap
  nothing is read until the controller writes again.
- Hand-back (`erdp_tests`, `erdp_poll_tests`): programming leaves ERDP at the segment base with
  EHB clear. Every consumer then writes back the next unread TRB, inside the
  segment, with DESI zero and EHB written as one, which is how EHB is
  cleared.
- Matching (the `match_*` files): a command completion naming another
  command, or a transfer event at the address of the command, does not complete
  the command. An Enable Slot answer of slot 0 is refused, and one past
  MaxSlots is refused by the slot table before anything is indexed. A
  transfer event completes a control, bulk or interrupt-IN transfer only
  when its pointer, slot id and endpoint id all name the issued TRB;
  anything else is parked for its owner and never handed to a later
  transfer. Pointer bits 3:0 are reserved and ignored.
- Residual (the `residual_*` files): the length handed up is the request
  less the residual clamped to the request, so it never exceeds the request
  or the buffer, and a residual past the request hands up nothing.
- Boundaries (the `boundary_*` files): slot 0 and 255, endpoint 0 and 31, a
  residual of u32::MAX read as 24 bits, a null pointer, a pointer of all
  ones, and pointers 8 bytes into the issued TRB and into each neighbour,
  each through every wait it reaches.
- Armed places (`armed_tests`, `parked_tests`, `armed_place/`, the
  `bulk_poll_*` and `isoch_*` files): an interrupt report, the polled bulk
  IN and the last TD of an isoch batch each keep a place for their event, so a
  wait that reads it first parks it for them, and with every place taken
  nothing is queued. The polled IN answers at once while nothing came and
  consumes a command completion nobody waits for. An isoch batch is a TD per
  packet in a free slot of its buffer; up to twelve full batches sit on the
  isoch ring at once, the oldest waited for (or, IN, collected and answered
  with) only then, and a batch it has no room for is refused whole.
- Fuzz (`fuzz_tests`): 200,000 xorshift rounds of up to four random events,
  their steering fields biased to the edges above, handed to a random
  consumer, with half-written TRBs left at the enqueue slot. After every
  round nothing has panicked, the dequeue pointer and ERDP lie in the
  segment, no TRB from past the segment was read, every length is within its
  request and its buffer, and every slot id handed out fits the slot table.
- libFuzzer (`fuzz/`, target `xhci_event_ring`, built with the `fuzzing`
  feature, which mounts the producer and fixture without the tests): the
  same consumers and a second slot armed on the same endpoint id, every
  field of every event taken from the input. Each round is checked against
  the log of what the producer wrote: nothing is read before it is written,
  the dequeue pointer and ERDP follow the count read round the segment, the
  drain hands up exactly what was written, a report comes only from the
  first event naming its own TRB, slot and endpoint since it was armed, and
  Enable Slot answers with the slot its own completion names.

Each rule was checked by breaking it in the driver source (clearing read
TRBs, wrapping late, not flipping the cycle, dropping EHB or DESI, ignoring
the pointer, slot or endpoint, comparing reserved pointer bits, handing up
an unclamped residual) and seeing these tests fail.

What these do not show is timing against a live controller, the interrupt
line, or the errata of a part; those need a boot.
