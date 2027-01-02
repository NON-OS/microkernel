# M5 coprocessors: the boot handshake, a session and its memory

This page covers how a coprocessor is woken and served, and how the memory
its RTKit asks for is given.

## The boot handshake

[`rtkit_boot.rs`](../../src/arch/aarch64/apple/rtkit_boot.rs#L81 "step") follows the order of the Linux `apple_rtkit_wake` and
`apple_rtkit_boot` ([`rtkit_boot.rs:19`](../../src/arch/aarch64/apple/rtkit_boot.rs#L19 "apple_rtkit_wake"); the endpoints started are
[`STARTED`](../../src/arch/aarch64/apple/rtkit_boot.rs#L33 "STARTED")). One whose CPU was
started just now says HELLO of itself, and the first message is left out
([`listen`](../../src/arch/aarch64/apple/rtkit_boot.rs#L72 "listen")):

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

A power report is recorded whenever it comes ([`rtkit_boot.rs:102`](../../src/arch/aarch64/apple/rtkit_boot.rs#L102 "Power")). An IOP power ON
before the last map page sends AP power ON right after the reply of that page
([`rtkit_boot.rs:111`](../../src/arch/aarch64/apple/rtkit_boot.rs#L111 "on")). A second
HELLO, a map page out of turn, or a version neither side speaks is a
[`Fault`](../../src/arch/aarch64/apple/rtkit_boot.rs#L45 "Fault"), and the coprocessor is not used. [`running()`](../../src/arch/aarch64/apple/rtkit_boot.rs#L119 "running") holds only once AP
power ON was sent and both power states read ON. The AP power answered must be
the one sent, whole; of an IOP power only the low byte is read.

## A session

[`Session`](../../src/arch/aarch64/apple/rtkit_session.rs#L31 "Session") runs one coprocessor. [`wake`](../../src/arch/aarch64/apple/rtkit_session.rs#L45 "wake") posts IOP power INIT; each
[`poll`](../../src/arch/aarch64/apple/rtkit_session.rs#L114 "poll_once") posts what is held, then reads one message and answers it:

- management goes to the handshake, and its replies are posted;
- a buffer request (crash log, syslog, I/O report, OS log) is answered
  with memory from the `Buffers` of the caller, which maps it through the
  coprocessor IOMMU at the address the coprocessor chose, or anywhere
  when it chose none; one MTP chose is its own or refused ([codes](input-codes.md)). The buffer of each endpoint is given once. The crash log
  asking again means the coprocessor crashed, as Linux reads it
  ([`rtkit_session_system.rs:41`](../../src/arch/aarch64/apple/rtkit_session_system.rs#L41 "given"));
- an I/O report of type 0x8 or 0xc is sent back as it came;
- a syslog entry is handed to the caller and acknowledged on the next
  poll, so the caller may read it before the coprocessor reuses it
  ([`rtkit_session.rs:115`](../../src/arch/aarch64/apple/rtkit_session.rs#L115 "ack"));
- a message for one of the endpoints of the coprocessor goes to its
  driver, and before the handshake finishes it stops the session
  ([`rtkit_session.rs:131`](../../src/arch/aarch64/apple/rtkit_session.rs#L131 "system")).

Messages the FIFO has no room for are held, up to 16
([`HELD_MAX`](../../src/arch/aarch64/apple/rtkit_session_types.rs#L24 "HELD_MAX")), and posted in order. A session that fails stops and
posts nothing more ([`rtkit_session.rs:105`](../../src/arch/aarch64/apple/rtkit_session.rs#L105 "poll")). The buffer of an endpoint bit is
taken with a checked shift ([`rtkit_session_system.rs:38`](../../src/arch/aarch64/apple/rtkit_session_system.rs#L38 "checked_shl")), and the endpoints of
only RTKit (below 0x20) reach the buffer service ([`rtkit_system.rs:72`](../../src/arch/aarch64/apple/rtkit_system.rs#L72 "APP_FIRST")).

## A coprocessor memory

[`CoprocMemory`](../../src/arch/aarch64/apple/coproc_memory.rs#L33 "CoprocMemory") is the [`Buffers`](../../src/arch/aarch64/apple/rtkit_session_types.rs#L40 "Buffers") a session is given
([`coproc_memory.rs:139`](../../src/arch/aarch64/apple/coproc_memory.rs#L139 "give")).
The address of the coprocessor is not trusted: one it asks for is used only if
it is 16 KiB aligned, its whole run lies in the window of the coprocessor and
clear of every run already given. Otherwise the run goes at the lowest
free address of the window ([`lowest`](../../src/arch/aarch64/apple/coproc_memory.rs#L72 "lowest")), never at 0, which RTKit reads as
"the application processor chooses" ([`coproc_memory.rs:44`](../../src/arch/aarch64/apple/coproc_memory.rs#L44 "Address")). Sizes round up to
16 KiB, the page of the DART ([`RUN`](../../src/arch/aarch64/apple/coproc_memory_types.rs#L20 "RUN")).
Memory comes zeroed from the frame allocator ([`coproc_memory_kernel.rs:62`](../../src/arch/aarch64/apple/coproc_memory_kernel.rs#L62 "take"))
and is mapped in the IOMMU domain the stream of the coprocessor is attached to
([`coproc_memory_kernel.rs:35`](../../src/arch/aarch64/apple/coproc_memory_kernel.rs#L35 "map")). At stop every run is unmapped, then scrubbed and freed
([`stop`](../../src/arch/aarch64/apple/coproc_memory.rs#L123 "stop")). A run whose unmap
fails is kept, and so is one whose map failed partway: its address is
never given again and its memory is freed only once an unmap succeeds.

The driver of a coprocessor can lend it a file the same way
([`lend`](../../src/arch/aarch64/apple/coproc_memory.rs#L87 "lend")): a run that starts with the bytes and is zero past them,
written before it is mapped, so the store barrier of the map orders the two
([`barrier`](../../src/arch/aarch64/iommu/dart/set_map.rs#L80 "barrier")), and kept until stop.
