# apple_proofs

Unit tests for the pure parts of the Apple silicon support of the kernel, mounted by
`#[path]` from `src/arch/aarch64/apple/`:

- `fiq_lost.rs`: a FIQ no source explains is let go, and a source that stays
  up is said after a bounded run of them.
- `fiq_sources.rs`: which of the FIQ sources of a core is raising a FIQ (the
  fast IPI, the EL0 physical and virtual timers, the core and uncore
  performance counters), and the register values that quiet a counter or mask
  a timer. Each source is checked against values with every interrupt mode and
  unrelated bits set and clear, so a decision that reads a field it should not
  fails; a quieted source can no longer raise one, with its other fields kept.
- `aic_layout.rs`: the interrupt counts of the AIC from its capability registers,
  refused when no layout could hold them; where the tables of each revision sit,
  each die after the last; one mask bit per interrupt, shared with no other;
  the kernel line of each interrupt, one to one and inside the shared range;
  the event register fields; and which fast IPI register a request goes
  through, with only the CPU and cluster set.
- `aic_open.rs` and the interrupt broker (`src/hardware/broker/irq/aarch64`,
  `interrupt_controller/lines.rs`), over a chip of the size of that of an M5
  or a recorded GIC: a device interrupt is counted once and stays masked past
  its end until its driver acknowledges it, a line let go of while it is
  served stays masked, and a device gets no line but its own.
- `aic.rs`: the driver itself, against a model AIC whose offsets are worked
  out by hand rather than taken from `aic_layout.rs`. An AIC is refused
  unless its registers fit the windows it was given, and probing writes
  nothing; reset masks every interrupt on every die and clears every software
  trigger before it switches AIC2 and AIC3 on, keeping the other bits of CONFIG,
  and points each of the interrupts of AIC1 at the first CPU; a line masks and
  unmasks only its own bit, and a line with no interrupt behind it writes
  nothing; an event read leaves its interrupt masked, even when it is raised
  again, until it is finished; an interrupt past the last line stays masked;
  The IPIs of AIC1 are acknowledged and masked.
- `sart*.rs`: the entries of the SART in the three layouts Linux documents,
  against its registers by plain numbers. The M5 `sart,coastguard` is refused
  by name with no register touched, an entry of the firmware is never
  written, and a write that does not hold is found.
- `coproc_memory_kernel.rs`: the memory of a coprocessor over the IOMMU
  contract of the kernel, the DART set and the frames of its tables. Whichever
  allocation of a start fails, its stream is off and every frame is back;
  while a flush sticks, nothing the device could reach is.
  A run is aligned wherever the allocator puts it, with every spare frame
  given back at once.
- `ans_*.rs`: the NVMe controller of Apple against a model machine with a
  disk, a coprocessor and a SART. The model panics on any I/O command but a
  read of namespace 1, on DMA the TCB does not name, on a tag used while its
  TCB stands, and on memory given back while the SART allows it. A fault at
  each step of the start leaves nothing in the SART; memory is kept only when
  the part that could reach it was not seen to stop. Any run of 512-byte
  sectors is read as it is on the disk, and a drive stopped with nothing kept
  is started again and reads the same.

These pin the decisions and register writes against the register fields and offsets Linux AIC
driver and Apple PMU header give. They say nothing about the hardware itself:
none of it has run on an Apple machine.

Run with `RUST_TEST_THREADS=1 cargo test --release --config
profile.release.overflow-checks=true` from this directory. `nix flake check`
runs the same as `proofs-apple_proofs`, with clippy.
