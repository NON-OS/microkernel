# City operations: build, run and measure

The City is built only into development images, through the `city` profile, with three cargo features that make it say on the serial line what it painted, rewound and exchanged. `tools/nonos-city-gate` boots such an image in QEMU, drives the City with the keys a user presses and reads those lines back; every gate result comes from a booted image, never from the host. Host tests cover the fold, the recorder, the renderers and the gate arithmetic.

## Build

- `tools/nonos-dev-image --profile city` builds the development twin `city-dev`, whose feature list enables `nonos-capsule-city`, and prints `make dev-boot PROFILE=city` to boot it. [`tools/nonos-dev-image:51`](../../../tools/nonos-dev-image#L51 "attr") [`tools/nix/profiles.json:338`](../../../tools/nix/profiles.json#L338 "city-dev")
- A development image builds the capsule with `city-frametime`, `city-recorder` and `city-agora`. [`Capsule.mk:24`](../../../userland/capsule_city/Capsule.mk#L24 "CAPSULE_DEV_CARGO_FEATURES")
- `city-frametime` opens the 16-agent load fixture `city_proofs/vectors/terminal16.nevl`, built in, held at its last record; that log is `capsule_terminal` files dealt to 16 builders by `city_feed`, not a record of who wrote them. [`frametime.rs:37`](../../../userland/capsule_city/src/city/frametime.rs#L37 "RECORDED")

## Keys

One key map serves every mode; H, Y and N act only in Command and Street. [`userland/capsule_city/src/city/mode.rs:93`](../../../userland/capsule_city/src/city/mode.rs#L93 "on_key")

| Key | Action | Key | Action |
|---|---|---|---|
| W, Q, C, S | Work, Watch, Command, Spectate | E | enter or leave Street |
| D | next look | T | next art direction |
| + and - | neon view closer or farther | Z | hold the decoration still |
| Left, Right | seek 10 s back or on | Space | play or pause |
| `[` and `]` | slower or faster | End | back to live |
| F | fork at the moment shown | R, Enter | recordings list, open the picked one |
| Up, Down | pick an agent, recording, receipt or peer | Esc | close the top layer, then the window |
| H | halt or resume the picked agent | Y, N | approve or refuse the oldest sealed suite |
| A | Agora panel | P, G, V, M, O | paste a peer, greet, visit, message, open to visitors |
| K | receipt panel | I | proof panel |
| L | legend | Tab | in Street, stand behind the next agent |

A recording opened with R and taken back to live with End follows its file: it is read again every
two seconds and the records it gained are drawn, so an agent run, which keeps its log whole in
`/home/.city` after each step, is drawn as it goes ([`recordings.rs:105`](../../../userland/capsule_city/src/city/recordings.rs#L105 "follow_tick"), [`follow.rs:42`](../../../userland/nonos_city/src/recorder/follow.rs#L42 "pub fn follow")).

In Street, Left and Right walk while held instead of moving the playhead; A and D keep the Agora and the look there too. [`userland/capsule_city/src/city/feet.rs:50`](../../../userland/capsule_city/src/city/feet.rs#L50 "held") Esc steps back one layer at a time. [`userland/capsule_city/src/city/act.rs:108`](../../../userland/capsule_city/src/city/act.rs#L108 "close") H, Y and N write `command` and `sealed_approval` records, so the recorder keeps them. [`command.rs:16`](../../../userland/capsule_city/src/city/command.rs#L16 "Command")

## Serial lines

| Line | Feature | Says | Source |
|---|---|---|---|
| `[CITY-FT]` | `city-frametime` | every 60 paints: paints so far, ms painting, paint rate, window size, heap used, peak and size | [`frametime.rs:78`](../../../userland/capsule_city/src/city/frametime.rs#L78 "CITY-FT") |
| `[CITY-FRAMES]` | `city-frametime` | p50, p99 and max ms of those 60 paints | [`frametime.rs:84`](../../../userland/capsule_city/src/city/frametime.rs#L84 "CITY-FRAMES") |
| `[CITY-SLOW]` | `city-frametime` | the slowest of the 60 split into `look_ms`, `grade_ms`, `rest_ms`, `heap_mapped_kb` | [`frame_slow.rs:64`](../../../userland/capsule_city/src/city/frame_slow.rs#L64 "CITY-SLOW") |
| `[CITY-REC]` | `city-recorder` | playhead moves, forks and whether the parent was kept, recordings listed, `same city` for a replay of the live log | [`recorder_lines.rs:83`](../../../userland/capsule_city/src/city/recorder_lines.rs#L83 "same city") |
| `[CITY-AGORA]` | `city-agora` | the Nym address, why the city is off the mixnet, peers, visits and messages | [`agora_lines.rs:39`](../../../userland/capsule_city/src/city/agora_lines.rs#L39 "CITY-AGORA") |
| `[CITY-LOOK]`, `[CITY-THEME]`, `[CITY-MOTION]` | always | the look, art direction or motion state once its first frame is painted | [`look_lines.rs:34`](../../../userland/capsule_city/src/city/look_lines.rs#L34 "CITY-LOOK") |

## The gate tool

`tools/nonos-city-gate` takes one gate per run; its options are in [`tools/nonos_city_gate/__main__.py:60`](../../../tools/nonos_city_gate/__main__.py#L60 "add_mutually_exclusive_group") and its walkthrough in [tools/nonos_city_gate/README.md](../../../tools/nonos_city_gate/README.md).

| Gate | Option | Reads |
|---|---|---|
| frame rate | none | two `[CITY-FT]` lines `--window` (300) s apart after `--warm` (120) s: paint rate and shown rate |
| recorder | `--recorder` | rewinds 30 s, forks, opens the fork from disk, needs the `[CITY-REC]` same-city verdict |
| Agora | `--agora --peer-at <worktree>` | two guests over Nym; the visit served and made, through a record |
| looks | `--shots` | a screendump of each look after `[CITY-LOOK]` |
| one direction | `--direction <name>` | the looks in one art direction |
| panels | `--showcase` | screendumps of the desktop and each screen below |
| input latency | `--latency` | p50, p99, max of input posted to frame flipped |

`--showcase` shoots, in order: the desktop, the City, its Agora panel (A), its receipt panel (A then K), the Terminal, Files, the browser, Settings, Processes and the wallet; `--apps` names others, the lock last. [`showcase.py:42`](../../../tools/nonos_city_gate/showcase.py#L42 "SCREENS") [`showcase_apps.py:27`](../../../tools/nonos_city_gate/showcase_apps.py#L27 "APPS") `--motion off` presses Z and waits for `[CITY-MOTION] off` before it counts or shoots. On the KVM build host, `tools/kvm-host/gate.sh`, `city-direction.sh` and `city-showcase.sh` wrap these runs.

## Host tests

Run on 2026-12-14 from this tree on a Linux x86_64 host:

| Command | Result |
|---|---|
| `cargo test --manifest-path userland/nonos_city/Cargo.toml` and the same for `city_sense` | every test target ok |
| `cargo test --release --manifest-path userland/city_proofs/Cargo.toml` | 112 passed, 0 failed, 1 ignored |
| `python3 -m unittest discover -s tools/nonos_city_gate -t tools -p 'test_*.py'` | 66 tests, OK |

`city_proofs` covers replay, the recorder, the trace, bounds, the neon and ASCII looks, the grade, heap at 4K, the drone glow and the HUD keys and layout. [`tests/hud/keys.rs:56`](../../../userland/city_proofs/tests/hud/keys.rs#L56 "the_time_sliders_keys_work_in_every_mode")

## Limits

- The frame-rate figures in [design.md](design.md) are TCG on one vCPU; D2 and DS-5 need KVM and hardware runs, not yet reported.
- The Agora gate needs a host whose QEMU user network reaches the Nym mixnet; D4 is open.
- No gate stops a program from the City; I1 is open.

## Check it yourself

```
tools/nonos-dev-image --profile city
tools/nonos-city-gate --size 1920x1080 --out gate/gate-1920x1080.json --smp 4
tools/nonos-city-gate --recorder --size 1920x1080 --out gate/recorder.json
tools/nonos-city-gate --showcase --size 1920x1080 --out gate/showcase
python3 -m unittest discover -s tools/nonos_city_gate -t tools -p 'test_*.py'
```

Related: [README.md](README.md), [design.md](design.md), [Tide operations](../tide/operations.md), [agents operations](../agents/operations.md).
