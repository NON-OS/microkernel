# capsule_input_proof

## Role

`capsule_input_proof` is the input end-to-end proof capsule. It is an app on
`nonos_app_skeleton` ([`main.rs`](src/main.rs#L30 "run")): it opens a plain window, takes input
through the skeleton, and records the first key press, pointer motion and click it is
delivered ([`markers.rs:22-31`](src/proof/markers.rs#L22-L31 "on_input")), so a boot validation
can assert that a hardware event observed by a driver capsule reaches a focused window. It owns
no hardware and paints only a background ([`app.rs:45-50`](src/proof/app.rs#L45-L50 "paint")).
Its product is a sequence of `MkDebug` lines tagged `[INPUT-PROOF]`
([`emit.rs:19`](src/proof/emit.rs#L19 "TAG")): "surface composited", "surface ready",
"key down", "pointer motion", "click dispatch" and "focus routed" (a key after the click),
ending in a PASS line once all six have been seen
([`markers.rs:36-68`](src/proof/markers.rs#L36-L68 "surface"),
[`state.rs:33-40`](src/proof/state.rs#L33-L40 "complete")). The input path is described in
[Compositor](../../docs/using/desktop.md).

```text
driver.ps2_kbd0 / driver.usb_hid0
        |
        v
input_router -- OP_SUBSCRIBE / NINP delivery --> capsule_input_proof (window)
        |
        `-- MkDebug markers, then PASS
```

## Microkernel contract

```text
CAPSULE_REQUIRED_CAPS = 0x1819
CAPSULE_OPTIONAL_CAPS = 0x100
```

Both are set in [Capsule.mk](Capsule.mk#L20 "CAPSULE_REQUIRED_CAPS") and
[Capsule.mk](Capsule.mk#L23 "CAPSULE_OPTIONAL_CAPS"). The optional bit is `Debug`
([`caps.toml:14`](../../abi/caps.toml#L14 "DEBUG")). Only a `capsule-serial-debug` build grants
it, so a kernel profile that runs this proof must compile that feature for the markers to appear.

The required bits are CoreExec, IPC, Memory, GraphicsDisplayQuery and GraphicsSurfaceCreate, for
the window ([`caps.toml:6-18`](../../abi/caps.toml#L6-L18 "CORE_EXEC")). `nonos_app_skeleton::run`
does the service lookups, the window, the subscription and the receive loop; the code of the
capsule adds only the debug line write for the markers
([`emit.rs:64`](src/proof/emit.rs#L64 "debug_line")).

## Interface contract

The capsule is a client, not a server. It exposes no operations of its own
([`app.rs:39-42`](src/proof/app.rs#L39-L42 "on_event")). Endpoints:
`service:4790:app.input_proof`, reply `4791`
([Capsule.mk](Capsule.mk#L16-L17 "CAPSULE_SERVICE_ENDPOINT")); the kernel mirror is
`src/userspace/capsule_input_proof` ([Capsule.mk](Capsule.mk#L24 "CAPSULE_KERNEL_MIRROR")).

## Authority

The capsule may talk to the desktop services over IPC
([Capsule.mk](Capsule.mk#L26 "CAPSULE_IPC_PEERS")), draw its own window and, on a serial-debug
build, write to the debug surface. It has no PCI, MMIO, IRQ, DMA, PIO, filesystem, network or
focus-routing authority: none of those bits is in `0x1819`.

## Privacy and persistence

The capsule keeps no state across boots and writes no events to disk: its only state is the
latches in memory ([`state.rs:18`](src/proof/state.rs#L18 "Latches")). The markers it emits exist
only on the debug surface.
