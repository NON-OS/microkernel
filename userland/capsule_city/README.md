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

- `src/city/look.rs`: reads `MkProcStat`, `MkAttestEntries` and
  `MkLogTail` into buffers that grow when the kernel says they are too
  small, and hands them to `city_sense`. That crate writes capsule starts
  and exits, the load of the machine, the kernel refusals and the box
  reports.
- `src/city/clock.rs`: log time is monotonic milliseconds since the log
  opened. The header holds the wall-clock moment it opened. The log id
  comes from `crypto_random`.
- `src/city/mode.rs`: five modes.
  - **Work**, on W, the mode the City opens on: the agents at work, in
    plain words. The goal, the five steps (plan, write code, test, review,
    ship) with the one happening now lit, a card per agent with its model,
    what it is doing and what its answers cost, the code it wrote, every
    test case with its result, the words of the reviewer, the story of the
    run, and one sentence of what is happening now (`src/city/hud/work`).
  - **Watch**, on Q: the city as it happens.
  - **Command**: the user picks an agent with Up and Down, and H halts it
    or sets it back to its task. Each act is a `command` record in the log.
  - **Spectate**: cities visited over Nym, read-only.
  - **Street**: the user on foot among the agents, entered and left with
    E (Esc also leaves). It is the neon street of the terminal, in its art,
    drawn by `city_scene`: every file a tower lit by its tests and by work
    at its door, every agent running where its records send it.
    - Left and Right, or A and D, walk while held, paced by the clock
      (`src/city/feet.rs`).
    - Tab goes to stand just behind the next agent.
    - The agent within two strides is picked as the user walks, and H
      halts it or sets it back to its task. On the hall square, Y and N
      approve or refuse the oldest sealed suite. These are the same records
      Command writes.
    - Each agent in sight has a name tag with the file it is writing. A map
      of the whole street runs over the time slider.
- `src/city/timeline.rs`: the time slider. It is live, held or playing at
  1, 4, 16 or 64 times.
  - Left and Right seek by 10 s; Space plays or pauses; `[` and `]` change
    the speed; End goes back to live.
  - F forks the live city at the moment shown. A new log begins with a
    `fork` record naming the chain of its parent. The city goes on from there
    at the present, and the parent is saved.
- `src/city/store.rs`: every log is written whole to
  `/home/.city/<id>.nevl` every half minute it has grown, and when it
  becomes the parent of a fork, then persisted.
- `src/city/recordings.rs`: R lists the kept logs, and Enter replays one.
  - The forks it was cut from are opened too.
  - Each file chain and seals are checked whole before a tape folds it.
  - Each fork is checked against its parent.
  - The replay has its own slider, and Esc returns to the live city.
- `src/city/agora`: the Agora over net.nym, with no account and no
  server.
  - The city opens a session of its own and asks net.nym for its address
    (`OP_ADDRESS`). The user gives that address to people.
  - Once a look it reads what was delivered. `city_agora` decides what
    each frame does:
    - an ask to visit is answered with the log of the city, or refused;
    - the parts of a visit are laid and checked by their seals;
    - a message is recorded;
    - a review is put to the market of this machine (`OP_PUT_REVIEW`),
      which checks it whole (`src/city/agora/reviews.rs`).
  - Once a minute it asks the market for the reviews written here
    (`OP_SHARE_REVIEWS`) and sends each to each peer once, a few frames a
    look, and all again each hour.
  - Messages and visits, made and served, are `message` and `peer_visit`
    records in the log.
  - Keys:
    - A opens the panel. Up and Down pick a peer.
    - P pastes the address of a peer from the clipboard. G greets every peer.
    - V visits the picked peer. M writes it a message (Enter sends).
    - O opens or closes the city to visitors. That is a `visitors` law,
      so the log keeps the choice of the user, and the city is closed until
      opened.
  - Spectate draws the city of the picked peer as far as its seals prove,
    read-only.
- `src/city/hud`: glass panels.
  - The mode chips.
  - The view of agents at work, over the city it hides.
  - The city in numbers (`nonos_city::Stats`).
  - The agents panel in Command.
  - In Street: the walking keys and what the hand of the user can do where
    they stand (`street.rs`), name tags (`tags.rs`) and the street map
    (`map.rs`).
  - The legend of what each thing is, on L.
  - The time slider.
  - The recordings list and the replay banner.
  - The Agora panel.
  - The key line.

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
capsule, but `mk/40-run.mk` packs no store entry for it and no release takes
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

## Frame rate on a booted image

With `city-frametime`, the City opens the 16-agent recorded log
(`city_proofs/vectors/terminal16.nevl`) held at its last record. Every 60
paints it writes `[CITY-FT]` to the serial line: the paints so far and the
milliseconds spent painting them, by the uptime clock, with the heap held,
its high-water mark and its size. `[CITY-FRAMES]` follows with the median,
the 99th percentile and the slowest of those 60 paints, and `[CITY-SLOW]`
with the split of the slowest one: `look_ms` (the moment and its look drawn),
`grade_ms` (the art direction over it), `rest_ms` (the display over that)
and `heap_mapped_kb`, what the heap mapped while it painted.

### The 0.9.4 gate

Measured on the city development image built (SHA-256
`71c08cec0106…`), booted with
`nix run .#qemu -- --image target/dev/tree/target/release/city-dev/nonos.img --fresh --headless --smp 1 --net isolated --size <W>x<H> --serial <log>`
on QEMU 11.1.1 under TCG (no KVM), one vCPU (`-cpu max,-avx2`), 8 GB, on 4
cores of an Intel Xeon at 2.30 GHz, with nothing else running on the host.
The City was opened from the Terminal (`city`) and left on Watch: no key,
no picture. After two minutes, the paints of the next five minutes were
counted from the `[CITY-FT]` lines: the difference between the last line
before the window and the last line in it.

| Screen | Window | Paints | ms painting | Paint rate | Shown |
|---|---|---|---|---|---|
| 1920x1080 | 1918x976 | 4020 | 171,488 | 23.4 per second | about 13.4 per second |
| 3840x2160 | 3836x1994 | 1500 | 111,304 | 13.5 per second | about 5.0 per second |

The paint rate is paints over the time spent painting: how fast the City
draws a frame. "Shown" is paints over the five minutes of the window: how
often a new frame reached the screen, since the City paints when the
compositor takes a frame, not as fast as it can. It is "about" because the
lines come every 60 paints. The readings and every line are kept in
`docs/gate_<size>-71c08cec0106.json` and `.lines.txt`.

These are QEMU figures under software emulation, not hardware ones. The
Agora ran with no network, its Nym client unable to reach a gateway; a run
with it online needs a host whose QEMU user network reaches the internet.
Three earlier boots read 23.7, 23.8
and 22.0 paints per second at 1918x976.

The City as it was drawn on a boot:
[docs/booted_city_1920x1080.png](docs/booted_city_1920x1080.png). The
design review set, at both sizes, is in `docs/release-evidence/0.9.4/city-design-shots/`.

