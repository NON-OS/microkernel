# The City

The City draws the software the agents of the user build as a city that grows only from the NEVL event log: every tower, light, ship and spark is folded from a record, and the same log draws the same pixels on every architecture. All of it is new in 0.9.4: the `city` capsule, its world and flight recorder (`nonos_city`), the neon, model, Blueprint and ASCII looks, the Street, the Terminal World street, the sensor that writes machine records, and the gate tools that measure it on a booted image. The desktop around it is in [desktop-and-apps.md](desktop-and-apps.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    K["kernel: MkProcStat, MkAttestEntries, MkLogTail"]:::ring0
    S["city_sense"]:::ring3
    F["city_feed (host)"]:::ring3
    L["NEVL log, chained and sealed"]:::trusted
    T["nonos_city Tape and Playhead"]:::ring3
    R["looks: neon, ASCII, model, Blueprint, Street"]:::ring3
    G["grade: glacier, neon-noir, phosphor"]:::ring3
    C["compositor window"]:::ring3
    D["/home/.city/id.nevl"]:::trusted
    X["fork on another past"]:::refused
    N["net.nym Agora"]:::ring3
    K -- "process table, registry, log tail" --> S
    S -- "capsule_start, refusal, box_run records" --> L
    F -- "task, edit, test_run records" --> L
    L -- "records folded" --> T
    T -- "City at the moment shown" --> R
    R -- "frame" --> G
    G -- "graded pixels" --> C
    L -- "saved every 30 s" --> D
    D -- "chain and seals checked" --> T
    D -- "parent prefix mismatch" --> X
    L -- "log to a visitor" --> N
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### What the City shows, and the record behind each element

- The world is a fold of the log: `City::apply_event` gives each record kind its effect. A file `edit` raises a building as tall as its lines, `test_run` lights its windows or cracks them, `capsule_start` and `capsule_exit` house programs in the kernel quarter, `refusal` and `box_run` spark on the invisible wall, `engine_stats` drives the power plant, `build_done` docks a ship, `sealed_approval`, `permission`, `command` and `wallet` drive the town hall, and `peer_visit` and `message` the Agora. [`nonos_city/src/world/city.rs:86`](../../../userland/nonos_city/src/world/city.rs#L86 "apply_event")
- Time alone animates nothing. A host test holds that an empty city is one frame at every moment, that each drawn kind changes the frame, and that seals, forks and unknown kinds change nothing. [`city_proofs/tests/frames/trace.rs:48`](../../../userland/city_proofs/tests/frames/trace.rs#L48 "every_kind_the_city_draws_changes_its_frame")
- Machine records come from `city_sense`: each look compares the kernel process table with the last one and writes starts, exits and load, and reads `[CAP-DENY]`, `[CAP-KILL]` and `[BOX]` lines of the log tail into refusal and box records. A test checks that after every look the City shows exactly what the process table lists. [`city_sense/src/watch.rs:33`](../../../userland/city_sense/src/watch.rs#L33 "Watcher"), [`city_sense/tests/agree.rs:73`](../../../userland/city_sense/tests/agree.rs#L73 "every_look_leaves_the_city_showing_what_the_table_lists")
- Agent work records come, until agents write their own, from the host tool `city_feed`, which turns git history, a source tree or `cargo test` output into a sealed log. [`city_feed/src/main.rs:28`](../../../userland/city_feed/src/main.rs#L28 "main")
- The proof panel gives every running program a row with its capabilities and its measurement, shown as unmeasured when the registry has none, and the receipt panel shows each of the seven receipt links as passed, failed or not checked. [`nonos_city/src/world/proof_rows.rs:39`](../../../userland/nonos_city/src/world/proof_rows.rs#L39 "proof_rows"), [`userland/capsule_city/src/city/hud/receipt.rs:62`](../../../userland/capsule_city/src/city/hud/receipt.rs#L62 "paint")

### Modes and looks

- Five modes: Work (W, the mode it opens on: the goal, the five steps, a card per agent, its code, tests and reviewer), Watch, Command (halt or resume an agent, each act a `command` record), Spectate and Street. [`userland/capsule_city/src/city/mode.rs:97`](../../../userland/capsule_city/src/city/mode.rs#L97 "Work")
- Four looks, stepped with D: ASCII, the neon megacity, the model city and the Blueprint schematic. The neon look (`city_neon`) is isometric, drawn in software into G-buffers and lit with bloom, integers only; the ASCII look sets that lit picture as type. [`capsule_city/src/city/looks.rs:34`](../../../userland/capsule_city/src/city/looks.rs#L34 "Blueprint"), [`userland/city_neon/src/render.rs:78`](../../../userland/city_neon/src/render.rs#L78 "render"), [`userland/city_neon/src/ascii_present.rs:27`](../../../userland/city_neon/src/ascii_present.rs#L27 "present_ascii"), [`nonos_city/src/render/blueprint/draw.rs:98`](../../../userland/nonos_city/src/render/blueprint/draw.rs#L98 "draw")
- Three art directions (glacier, neon-noir, phosphor) are toolkit themes, stepped with T and applied by the grade of the City; glacier is the default (DS-2). Z holds the decoration still. [`toolkit/src/design/city_theme.rs:109`](../../../userland/toolkit/src/design/city_theme.rs#L109 "CITY_THEMES"), [`userland/capsule_city/src/city/grade.rs:82`](../../../userland/capsule_city/src/city/grade.rs#L82 "apply"), [`userland/capsule_city/src/city/mode.rs:130`](../../../userland/capsule_city/src/city/mode.rs#L130 "Still")
- A builder drone lights only the pixels where it shows, so a hidden drone never lights a nearer wall; host renders and the before and after crops are in `docs/userland/city/`. [`city_neon/src/drones.rs:34`](../../../userland/city_neon/src/drones.rs#L34 "glow")
- Street puts the user on foot among the agents in pixel art (`city_scene`), with the same halt and approval acts as Command. [`city_scene/src/scene.rs:92`](../../../userland/city_scene/src/scene.rs#L92 "render")
- Terminal World: `nonos_scene` draws the neon street of the terminal, graded in glacier by default, with the original licensed sprite set; art that does not decode is named, not drawn. [`capsule_terminal/src/world/look.rs:26`](../../../userland/capsule_terminal/src/world/look.rs#L26 "grade"), [`nonos_scene/src/renderer_new.rs:56`](../../../userland/nonos_scene/src/renderer_new.rs#L56 "broken_art"), [`nonos_scene/tests/city_original_art.rs:7`](../../../userland/nonos_scene/tests/city_original_art.rs#L7 "the_street_keeps_the_original_neon_and_catwalk_palette")

### Rewind, fork and replay

- The `Tape` folds a growing log and keeps at most 48 keyframes; `at_record` stands the city at any record, and the playhead is live, held, or playing at 1, 4, 16 or 64 times. [`nonos_city/src/recorder/tape.rs:112`](../../../userland/nonos_city/src/recorder/tape.rs#L112 "at_record"), [`nonos_city/src/recorder/playhead.rs:23`](../../../userland/nonos_city/src/recorder/playhead.rs#L23 "SPEEDS")
- F forks at the moment shown: a new log opens with a `fork` record naming the parent chain, and the parent is saved. Opening a fork checks the parent prefix against that chain and refuses a fork laid on any other past. [`capsule_city/src/city/timeline.rs:54`](../../../userland/capsule_city/src/city/timeline.rs#L54 "fork"), [`nonos_city/src/recorder/fork.rs:52`](../../../userland/nonos_city/src/recorder/fork.rs#L52 "fork_tape")
- Logs are written whole to `/home/.city` every 30 s they grow; R lists them and replays one with its whole fork chain, each chain and seal checked before it is folded. [`userland/capsule_city/src/city/store.rs:30`](../../../userland/capsule_city/src/city/store.rs#L30 "SAVE_EVERY_MS"), [`capsule_city/src/city/recordings.rs:96`](../../../userland/capsule_city/src/city/recordings.rs#L96 "fork_tape")
- Host proofs: a rewind is the city as it was, the fixture frame has one SHA-256, and a recorded game forked and replayed on its parent draws every frame it drew. [`city_proofs/tests/frames/replay.rs:61`](../../../userland/city_proofs/tests/frames/replay.rs#L61 "a_rewind_is_the_city_as_it_was"), [`city_proofs/tests/frames/recorder.rs:79`](../../../userland/city_proofs/tests/frames/recorder.rs#L79 "a_forked_game_replays_exactly_on_its_parent")

### The Agora

- Cities meet over `net.nym` with no account or server: the City asks for its own address, answers or refuses visits, and checks every visited log by its seals. A test fails if any crate of the City names a network service other than `net.nym`. [`capsule_city/src/city/agora/line.rs:88`](../../../userland/capsule_city/src/city/agora/line.rs#L88 "OP_ADDRESS"), [`city_proofs/tests/frames/egress.rs:63`](../../../userland/city_proofs/tests/frames/egress.rs#L63 "the_city_names_no_network_service_but_net_nym")

### Measuring it

- With `city-frametime` the City opens the 16-agent log and prints `[CITY-FT]` every 60 paints, with `[CITY-FRAMES]` and `[CITY-SLOW]` splitting the slowest paint by stage. [`capsule_city/src/city/frametime.rs:78`](../../../userland/capsule_city/src/city/frametime.rs#L78 "CITY-FT")
- `tools/nonos-city-gate` boots the city image and runs the frame rate, recorder, Agora, art direction, app screenshot and input latency gates. [`tools/nonos_city_gate/latency.py:32`](../../../tools/nonos_city_gate/latency.py#L32 "run_latency")

## Changed

- Nothing of the City existed at 0.9.3.5. The terminal now opens on its Terminal World street, and `city` typed in it opens the City ([`capsule_terminal/src/command/builtin/nox/open_name.rs:32-36`](../../../userland/capsule_terminal/src/command/builtin/nox/open_name.rs#L32-L36 "named")); its Launchpad tile is in no image ([`capsule_desktop_shell/Capsule.mk:33-40`](../../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")). [`capsule_terminal/src/world/new.rs:26`](../../../userland/capsule_terminal/src/world/new.rs#L26 "glacier"), [`capsule_desktop_shell/src/state/apps/table.rs:42`](../../../userland/capsule_desktop_shell/src/state/apps/table.rs#L42 "City")

## Status and limits

| Row | Status (as the 0.9.4 pages state it) |
|---|---|
| D1 every moving element traced to a real record | built |
| D2 60 frames per second with 16 agents, 1080p and 4K, under KVM | built (23.4 and 13.5 under TCG, not the gate; the KVM gate run drew the city at 1080p and 4K, image e559defb…2b7db2, frame times not yet reported; the 4K neon shot showed the model view) |
| D3 rewind, fork, replay; the city survives a reboot | built (part) |
| D4 the Agora between two machines over Nym | open |
| I1 a program stopped from the City; process list and City agree every frame | open |
| I3 fork, two solutions, the tests choose, replay matches | open |
| I8 the history of the city signed by the TPM and verified offline | open |
| DS-1 one design system for every window, the City and the terminal | built |
| DS-2 three booted art directions; glacier the default City and terminal look | built |
| DS-5, U6, O-A1 60 frames per second on every screen | open |
| DS-7 first-party street art; Terminal World keeps the licensed scene | open |
| O-A18 process manager and kernel list agree every frame | open |
| O-A19 proof panel | open |
| O-A20 the Agora window | open |
| A-3, A-12 the City on the M5 panel, at 60 frames per second | open |

The City is a development capsule: no store entry packs it and no release takes it until its publisher key, certificate, seal enrollment and receipts exist ([`Capsule.mk:1`](../../../userland/capsule_city/Capsule.mk#L1 "CAPSULE_SLUG")). The measured run is under TCG, not KVM, and not on hardware. Agent records still come from `city_feed`, not from agents.

## Check it yourself

```
cargo test --manifest-path userland/nonos_city/Cargo.toml
cargo test --manifest-path userland/city_sense/Cargo.toml
cargo test --manifest-path userland/nonos_scene/Cargo.toml
cargo test --manifest-path userland/city_proofs/Cargo.toml
cargo run --release --manifest-path userland/city_proofs/Cargo.toml --example bench
tools/nonos-dev-image --profile city
tools/nonos-city-gate --size 1920x1080 --out gate/gate-1920x1080.json --smp 4
tools/nonos-city-gate --recorder --size 1920x1080 --out gate/recorder.json
```
