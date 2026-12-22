# capsule_city

`city` is the city: the software the agents of the user build, drawn as a city
that grows only from the NEVL event log (`abi/event_log.md`). It opens full
screen on the compositor. Once a second it looks at the machine and writes
what changed into its own log. It folds that log onto the flight
the tape of the recorder (`nonos_city::Tape`). On every 16 ms tick it draws, through
`nonos_city::Renderer`, the moment the time slider stands at, with the
heads-up display over it.

## Role

A `no_std` application on `nonos_app_skeleton`. `src/main.rs` calls
`nonos_app_skeleton::run`.

## Parts

- [The modules: what each source file of the City does](docs/modules.md)
- [Frame rate on a booted image, and the 0.9.4 gate](docs/frame-rate.md)

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x8000185D`:
- CoreExec, IPC, Memory, GraphicsDisplayQuery and GraphicsSurfaceCreate for
  the window.
- Network, beside IPC, for the line of the Agora to `net.nym`: the kernel refuses
  a send to net.nym from a capsule that holds IPC alone. Network lets a
  capsule send to any network service, and the kernel has no rule that keeps
  the City to one. What keeps it to net.nym is its code, which names no
  other network service: `city_proofs/tests/frames/egress.rs` follows every
  crate the City is built from and fails if one does.
- FileSystem for the flight recorder logs under `/home/.city`.
- AttestRead for an unredacted process table, the attestation registry
  and the log tail.

Endpoints: service `service:5230:app.city`, reply
`reply:5231:endpoint.app.city.reply`.

## State and privacy

The live log is kept in memory and saved under `/home/.city`, and so are
the logs it was forked from. A log holds:
- the names, pids, capability words and measurements of the capsules that
  ran;
- the refusals of the kernel;
- the commands of the user.

It holds no Network or Debug bit. The Agora goes through net.nym over
IPC. A visitor sees the log of the city only while its user keeps the city
open.

## Build and test

The crate builds with zero warnings of its own for `x86_64-nonos-user`,
`aarch64-nonos-user` and `riscv64-nonos-user`:

```
cargo build --release --target ../<target>.json \
    -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem
```

`userland/city_proofs/tests/hud` mounts the modes, the display and the
timeline whole. It paints them over the city on the host and checks
seeking and forking against the recorder. `city_proofs`' benchmark measures
the renderer the window draws through.

## Not enrolled yet

`mk/20-build.mk` includes `Capsule.mk`, which marks the City a development
capsule, but `mk/40-boot-disk.mk` packs no store entry for it and no release takes
it. Enrolling a capsule takes four things:
- a publisher key pair, with the seed in `.keys/` and the public half in
  `nonos-data/trust/keys/`;
- its signed certificate and manifest;
- the STARK enrollment of the seal;
- the receipts.

The release signer makes them. With them in place, the include line and
the store entries like game_2048 are all that remain. Until then the
City runs on a development image, signed with the scratch keys of that image:
`tools/nonos-dev-image --profile city` builds it with `city-frametime` on.

