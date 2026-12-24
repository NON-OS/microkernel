# City design: from records to pixels

The City state is a pure fold of an NEVL log, its layout is a function of the order things first happened, and every renderer draws with integers only, so one log gives one picture everywhere. The flight recorder keeps the fold seekable: it stands the city at any record, forks a new timeline from a moment shown, and refuses a fork laid on any other past. The look, the art direction and the decoration change how a record looks, never what is drawn.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    live["live log in memory"]:::trusted
    tape["Tape: head and keyframes"]:::ring3
    head["Playhead: live, held, playing"]:::ring3
    city["City at the moment"]:::ring3
    disk["/home/.city id.nevl"]:::trusted
    forked["fork log, record 0 names parent"]:::trusted
    other["fork on another past"]:::refused
    live -- "catch_up folds new records" --> tape
    head -- "moment to stand in" --> tape
    tape -- "keyframe, then fold forward" --> city
    live -- "every 30 s it grew" --> disk
    tape -- "F at a held moment" --> forked
    forked -- "parent saved first" --> disk
    disk -- "chain and seals checked, fork_tape" --> tape
    disk -- "parent prefix mismatch" --> other
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## The fold

- Each record is folded by `apply_shifted`: its time plus the shift of a fork, its event folded if it reads, the record count and clock moved on whether or not it does. [`nonos_city/src/world/city.rs:77`](../../../userland/nonos_city/src/world/city.rs#L77 "apply_shifted")
- Lists that grow without bound are kept to their last entries: 64 sparks, 12 ships, 32 peers. [`city.rs:28`](../../../userland/nonos_city/src/world/city.rs#L28 "SPARKS_KEPT")
- Motion is a function of the replay clock and record times: a new building rises for 900 ms and keeps scaffolding 1500 ms after its last write, or while an agent works on it. [`render/building.rs:31`](../../../userland/nonos_city/src/render/building.rs#L31 "RISE_MS") [`building.rs:109`](../../../userland/nonos_city/src/render/building.rs#L109 "SCAFFOLD_MS")

## Deterministic layout

- The world is a grid of 8-tile blocks, seven plots and a road, placed on a square spiral out from the centre. [`layout.rs:22`](../../../userland/nonos_city/src/world/layout.rs#L22 "BLOCK") [`layout.rs:37`](../../../userland/nonos_city/src/world/layout.rs#L37 "spiral")
- Spiral blocks 0 to 4 are the town hall, power plant, kernel quarter, harbour and Agora; districts take blocks from 5 on, in the order their first file appears. [`layout.rs:27`](../../../userland/nonos_city/src/world/layout.rs#L27 "HALL_BLOCK") [`layout.rs:33`](../../../userland/nonos_city/src/world/layout.rs#L33 "FIRST_DISTRICT")
- A district is the directory of a path cut to two components, unless a `command` rezoned its task. [`layout.rs:81`](../../../userland/nonos_city/src/world/layout.rs#L81 "district_of") [`fold_work.rs:64`](../../../userland/nonos_city/src/world/fold_work.rs#L64 "raise")

## Rewind and the playhead

- The `Tape` folds a growing log and keeps a keyframe every 256 records at first, thinned to every other when there are more than 48, so a long run costs a bounded number of copies. [`recorder/tape.rs:30`](../../../userland/nonos_city/src/recorder/tape.rs#L30 "MAX_KEYS") [`tape.rs:31`](../../../userland/nonos_city/src/recorder/tape.rs#L31 "FIRST_EVERY")
- `at_record` takes the last keyframe before a record and folds forward, which equals a replay from the start. [`tape.rs:112`](../../../userland/nonos_city/src/recorder/tape.rs#L112 "at_record")
- The playhead is live, held, or playing at 1, 4, 16 or 64 times, and settles to live when it catches up. [`recorder/playhead.rs:23`](../../../userland/nonos_city/src/recorder/playhead.rs#L23 "SPEEDS") [`playhead.rs:26`](../../../userland/nonos_city/src/recorder/playhead.rs#L26 "Playhead")

## Fork, saving and replay

- F forks only a held or playing moment; on a live playhead it does nothing. The fork log starts with a `fork` record naming the parent id, the last parent record kept and the parent chain after it; its clock starts at the cut. [`capsule_city/src/city/timeline.rs:61`](../../../userland/capsule_city/src/city/timeline.rs#L61 "Live") [`recorder/fork.rs:43`](../../../userland/nonos_city/src/recorder/fork.rs#L43 "fork")
- The parent is saved at once; every log is written whole to `/home/.city/<id>.nevl` each 30 s that it has grown, and a refused save is retried. [`userland/capsule_city/src/city/store.rs:30`](../../../userland/capsule_city/src/city/store.rs#L30 "SAVE_EVERY_MS") [`userland/capsule_city/src/city/store.rs:84`](../../../userland/capsule_city/src/city/store.rs#L84 "forked")
- A recording is opened with its whole fork chain. Each file is read whole, chain and seals checked, before a tape folds it. [`recordings.rs:84`](../../../userland/capsule_city/src/city/recordings.rs#L84 "from_logs")

`fork_tape` refuses a fork whose parent prefix is not the past it names, [`fork.rs:55`](../../../userland/nonos_city/src/recorder/fork.rs#L55 "first"):

```rust
    let first = reader.next().ok_or(LogError::Truncated)??;
    let Event::Fork(f) = first.event()? else { return Err(LogError::Misplaced) };
    let (chain, t, parent_header) = cut(parent, f.parent_seq)?;
    if parent_header.log_id != f.parent || chain != f.parent_chain {
        return Err(LogError::SealMismatch);
    }
```

The wire rules for seals and forks are in sections 2 and 5 of [abi/event_log.md](../../../abi/event_log.md).

## Modes, looks and art directions

- Modes: Work (the default: goal, five steps, agent cards, code, tests, reviewer), Watch, Command, Spectate and Street. [`userland/capsule_city/src/city/mode.rs:30`](../../../userland/capsule_city/src/city/mode.rs#L30 "Mode") [`userland/capsule_city/src/city/hud/state.rs:68`](../../../userland/capsule_city/src/city/hud/state.rs#L68 "Work")
- Looks, stepped with D: ASCII (the first shown), neon megacity, model city, Blueprint. [`looks.rs:38`](../../../userland/capsule_city/src/city/looks.rs#L38 "next") [`userland/capsule_city/src/city/app.rs:95`](../../../userland/capsule_city/src/city/app.rs#L95 "Ascii")
- Art directions, stepped with T: glacier (the default), neon-noir, phosphor, toolkit themes applied by the grade after the look and before the HUD. [`toolkit/src/design/city_theme.rs:109`](../../../userland/toolkit/src/design/city_theme.rs#L109 "CITY_THEMES") [`userland/capsule_city/src/city/grade.rs:65`](../../../userland/capsule_city/src/city/grade.rs#L65 "apply")
- Z holds the decoration still in every mode, and a still city leaves no trail. [`city_proofs/tests/deco/still.rs:29`](../../../userland/city_proofs/tests/deco/still.rs#L29 "z_stills_the_decoration_in_every_mode")

Pictures of each direction in each look: [directions/](directions/README.md).

## Frame budget

- The paint tick is 16 ms; the gate is 60 frames shown per second (D2). [`window.rs:37`](../../../userland/capsule_city/src/city/window.rs#L37 "tick_interval_ms")
- The heap is capped at 128 MiB and maps 8 MiB first; caches are taken only while a quarter of the heap stays free, and a cache that does not fit is drawn the uncached way. [`main.rs:37`](../../../userland/capsule_city/src/main.rs#L37 "CITY_HEAP") [`budget.rs:26`](../../../userland/capsule_city/src/city/budget.rs#L26 "RESERVE_SHARE")
- Frames are timed by the uptime clock around each paint, split into look, grade and the rest ([operations.md](operations.md)). [`frametime.rs:58`](../../../userland/capsule_city/src/city/frametime.rs#L58 "end")

Measured on the city development image (SHA-256 `71c08cec0106…`) under QEMU 11.1.1 TCG, one vCPU, Watch over the 16-agent log ([capsule README](../../../userland/capsule_city/README.md)):

| Screen | Paint rate | Shown |
|---|---|---|
| 1920x1080 | 23.4 per second | about 13.4 per second |
| 3840x2160 | 13.5 per second | about 5.0 per second |

## Limits

- Under TCG neither size reaches 60 shown per second; no KVM or hardware frame time is reported (D2, DS-5, U6, O-A1 open).
- Reduced motion from the desktop setting is row O-T8, open; Z is a key of the City alone.
- A fork whose parent file is missing cannot be replayed from the start (section 5 of the ABI).

## Check it yourself

```
cargo test --release --manifest-path userland/city_proofs/Cargo.toml --test frames -- replay recorder
cargo run --release --manifest-path userland/city_proofs/Cargo.toml --example bench
```

Related: [overview.md](overview.md), [operations.md](operations.md), [Tide](../tide/README.md), [agents](../agents/README.md).
