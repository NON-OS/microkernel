# M5 coprocessors: the boot handshake, a session and its memory

This page covers how a coprocessor is woken and served, and how the memory
its RTKit asks for is given.

## The boot handshake

`rtkit_boot.rs` follows the order of the Linux `apple_rtkit_wake` and
`apple_rtkit_boot`:

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant AP as Application processor
    participant IOP as Coprocessor (RTKit)
    AP->>IOP: IOP power INIT (0x220)
    IOP->>AP: HELLO min, max
    AP->>IOP: HELLO reply, the highest version both speak
    IOP->>AP: endpoint map page(s)
    AP->>IOP: each page reply
    AP->>IOP: start crash log, syslog, debug, I/O report, OS log (those announced)
    IOP->>AP: IOP power ON
    AP->>IOP: AP power ON
    IOP->>AP: AP power ON
```

A power report is recorded whenever it comes. An IOP power ON before the
last map page sends AP power ON right after the reply of that page. A second
HELLO, a map page out of turn, or a version neither side speaks is a
`Fault`, and the coprocessor is not used. `running()` holds only once AP
power ON was sent and both power states read ON.

## A session

`Session` runs one coprocessor. `wake` posts IOP power INIT; each `poll`
posts what is held, then reads one message and answers it:

- management goes to the handshake, and its replies are posted;
- a buffer request (crash log, syslog, I/O report, OS log) is answered
  with memory from the `Buffers` of the caller, which maps it through the
  coprocessor IOMMU at the address the coprocessor chose, or anywhere
  when it chose none. The buffer of each endpoint is given once. The crash log
  asking again means the coprocessor crashed, as Linux reads it;
- an I/O report of type 0x8 or 0xc is sent back as it came;
- a syslog entry is handed to the caller and acknowledged on the next
  poll, so the caller may read it before the coprocessor reuses it;
- a message for one of the endpoints of the coprocessor goes to its
  driver, and before the handshake finishes it stops the session.

Messages the FIFO has no room for are held, up to 16, and posted in order.
A session that fails stops and posts nothing more. The buffer of an endpoint
bit is taken with a checked shift, and the endpoints of only RTKit (below
0x20) reach the buffer service.

## A coprocessor memory

`CoprocMemory` (`coproc_memory.rs`) is the `Buffers` a session is given.
The address of the coprocessor is not trusted: one it asks for is used only if
it is 16 KiB aligned, its whole run lies in the window of the coprocessor and
clear of every run already given. Otherwise the run goes at the lowest
free address of the window, never at 0, which RTKit reads as "the
application processor chooses". Sizes round up to 16 KiB, the page of the DART.
Memory comes zeroed from the frame allocator (`coproc_memory_kernel.rs`)
and is mapped in the IOMMU domain the stream of the coprocessor is attached to.
At stop every run is unmapped, then scrubbed and freed. A run whose unmap
fails is kept, and so is one whose map failed partway: its address is
never given again and its memory is freed only once an unmap succeeds.
