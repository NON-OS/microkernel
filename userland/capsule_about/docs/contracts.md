# capsule_about: contracts and authority

What the window needs from the kernel, what it serves, the authority it holds and what it keeps.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS = 0x80001819`: CoreExec (`0x1`), IPC (`0x8`), Memory
  (`0x10`), GraphicsDisplayQuery (`0x800`), GraphicsSurfaceCreate (`0x1000`) and
  AttestRead (`0x80000000`). `CAPSULE_OPTIONAL_CAPS = 0x100`, Debug, is folded in
  only by a `capsule-serial-debug` kernel through `serial_debug_cap()` for its
  `[APP]` log lines; it is not in the required mask. The kernel mirror is
  `src/userspace/capsule_about`.
- Service `service:4710:app.about`, reply `reply:4711:endpoint.app.about.reply`,
  with instance endpoints `service:4846/4848:app.about.1/2` for up to two more
  windows. The window itself serves no IPC; these are its skeleton endpoints.
- The window, input and frame loop come from `nonos_app_skeleton::run`
  ([`src/main.rs`](../src/main.rs)). The feature is `nonos-capsule-about` (in `microkernel-about`,
  which builds on `microkernel-desktop-gui`, and in `microkernel-desktop-offline`).

## Interface contract

The window serves no IPC. It is a client that reads kernel records and two
services:

- `MkCapCheck` on its own pid compares the word it holds with the one it was
  built to ask for ([`src/about/data/verify/own_mask.rs`](../src/about/data/verify/own_mask.rs)).
- `MkBootAttest` gives what the kernel found about its loader, `MkAttestStatus`
  the record of the loader about the kernel, and `MkAttestPolicy` the roots and
  epochs both were held against ([`src/about/data/proofs/read/boot.rs`](../src/about/data/proofs/read/boot.rs)).
- `MkAttestEntries` gives the admitted programs with their measurements, and
  `MkProcStat` the processes they are held against; System and This window read
  the second too. `MkThreadGroup` tells a thread from a program.
- `MkAttestDoc` asks for a TPM-signed document over 32 bytes of `CryptoRandom`
  after the first frame, on `R`, when the list of programs is no longer the
  signed one and before the document is five minutes old
  ([`src/about/data/proofs/read/ask.rs`](../src/about/data/proofs/read/ask.rs)). A worker thread (`MkThreadSpawn`)
  makes the call, and the window looks for the answer on each tick. The kernel
  signs one a second at most and gives no reason for a refusal, so the window
  names both causes a refusal can have.
- `MkServiceLookup` with `MkIpcCall` reaches `policy` and `attest` for the
  chosen route and the last report of its transport, and the clipboard for `C`;
  a lookup of `driver.virtio_gpu0` (no call) tells System which present path is
  live. `MkTimeMillis` and `MkTimeMonotonic` give the clock and uptime.
- `MkBootFacts` with selectors 1 and 2 serves the kernel's and the loader's
  proof trailers, under the AttestRead this window holds. `V`, Check it
  yourself, verifies them with the gates' own check (`nonos-boot-check`)
  over the statement built from the records above, and `X` does the same on a
  copy with one byte changed
  ([`src/about/data/proofs/read/live.rs`](../src/about/data/proofs/read/live.rs)).

## Authority

`CAPSULE_REQUIRED_CAPS = 0x80001819` is the whole authority the window asks for.
CoreExec runs user code; IPC reaches policy, attest, the clipboard and the window services;
Memory is the heap; GraphicsDisplayQuery reads the framebuffer size for System;
GraphicsSurfaceCreate makes its window surface; AttestRead reads the attestation
entries and the mask of every live capsule from `MkProcStat`. No Network, FileSystem,
Crypto, Driver, Admin or RegisterService capability is requested: the window
draws conclusions from what it reads and never reaches a transport. The kernel
installs the mask from the verified manifest at spawn; the capsule cannot widen
it.

## Privacy and persistence

The capsule reads no user data and writes nothing. Each request to the TPM
carries a random challenge. Nothing is persisted between runs.

`C` copies every line, reason and value. After the TPM answered, the copy holds
the key of the TPM, which names this machine for as long as the TPM keeps it, and
the window says so at the foot and copies on the second press. The code of `Q`
holds the version, the measurements and the roots. Machines that run the same
image show the same code, apart from whether the loader was measured.
