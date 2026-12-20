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
- `MkAttestStatus` gives the boot verdicts and `MkAttestEntries` the attested
  capsules with their measurements; `MkProcStat` and `MkGetPid` feed System,
  Trust and the live process board.
- On open, `MkAttestDoc` asks once for a TPM-signed attestation document over a
  fresh challenge ([`src/about/data/attest_doc.rs`](../src/about/data/attest_doc.rs)); a machine without a TPM shows
  the refusal as a refusal.
- `MkServiceLookup` with `MkIpcCall` reaches `policy` and `attest` for the Proofs
  board and the chosen route; a lookup of `driver.virtio_gpu0` (no call) tells
  Display which present path is live. `MkTimeMillis` and `MkTimeMonotonic` give
  the clock and uptime.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x80001819` is the whole authority the window asks for.
CoreExec runs user code; IPC reaches policy, attest and the window services;
Memory is the heap; GraphicsDisplayQuery reads the framebuffer size for Display;
GraphicsSurfaceCreate makes its window surface; AttestRead reads the attestation
entries and the mask of every live capsule from `MkProcStat`. No Network, FileSystem,
Crypto, Driver, Admin or RegisterService capability is requested: the window
draws conclusions from what it reads and never reaches a transport. The kernel
installs the mask from the verified manifest at spawn; the capsule cannot widen
it.

## Privacy and persistence

The capsule reads no user data and writes nothing. The attestation challenge is
fresh each time the window opens. Nothing is persisted between runs.
