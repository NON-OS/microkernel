# capsule_city

`city` is the city: the software the agents of the owner build, drawn as a city
that grows only from the NEVL event log (`abi/event_log.md`). It opens full
screen on the compositor. Once a second it looks at the machine and writes
what changed into its own log. It folds that log into the city
(`nonos_city::Follow`) and draws a frame on every 16 ms tick through
`nonos_city::Renderer`, with the heads-up display over it.

## Role

A `no_std` application on `nonos_app_skeleton`. `src/main.rs` calls
`nonos_app_skeleton::run`.

- `src/city/look.rs`: reads `MkProcStat`, `MkAttestEntries` and
  `MkLogTail` into buffers that grow when the kernel says they are too
  small, and hands them to `city_sense`. That crate writes capsule starts
  and exits, the load of the machine, the kernel refusals and the box
  reports.
- `src/city/clock.rs`: log time is monotonic milliseconds since the log
  opened. The header holds the wall-clock moment it opened. The log id
  comes from `crypto_random`.
- `src/city/mode.rs`: three modes.
  - **Watch**: the city as it happens.
  - **Command**: the owner picks an agent with Up and Down, and H halts it
    or sets it back to its task. Each act is a `command` record in the log.
  - **Spectate**: cities visited over Nym, read-only.
- `src/city/hud`: glass panels.
  - The mode chips.
  - The city in numbers (`nonos_city::Stats`).
  - The agents panel in Command.
  - The legend of what each thing is, on L.
  - The key line.

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x80001819`:
- CoreExec, IPC, Memory, GraphicsDisplayQuery and GraphicsSurfaceCreate for
  the window.
- AttestRead for an unredacted process table, the attestation registry
  and the log tail.

Endpoints: service `service:5230:app.city`, reply
`reply:5231:endpoint.app.city.reply`.

## State and privacy

The log is kept in memory, and so is everything the city shows. It reads
no files and holds no FileSystem, Network or Debug bit.

## Build and test

The crate builds with zero warnings of its own for `x86_64-nonos-user`,
`aarch64-nonos-user` and `riscv64-nonos-user`:

```
cargo build --release --target ../<target>.json \
    -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem
```

`userland/city_proofs/tests/hud` mounts the modes and the display whole and
paints them over the city on the host. `city_proofs`' benchmark measures
the renderer the window draws through.

## Not enrolled yet

`Capsule.mk` declares the capsule, but it is not yet included by
`mk/20-build.mk` or packed into the store by `mk/40-run.mk`. Enrolling a
capsule takes four things:
- a publisher key pair, with the seed in `.keys/` and the public half in
  `nonos-data/trust/keys/`;
- its signed certificate and manifest;
- the STARK enrollment of the seal;
- the receipts.

Those are the owner to make. With them in place, the include line and
the store entries like game_2048 are all that remain. The QEMU frame
rate is measured once the image carries the capsule.
