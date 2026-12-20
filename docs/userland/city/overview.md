# City overview: where it sits and what drives it

The City is one capsule, `city` (`app.city`), that opens full screen on the compositor, writes what it senses of the machine into its own NEVL log, and draws the city folded from that log. Nine crates make it: one capsule, one world and recorder, three renderers, a sensor, a host feed, the Agora protocol and the host proofs. Each element on screen belongs to one record kind, listed below, and nothing else reaches the picture.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    kernel["kernel: MkProcStat, MkAttestEntries, MkLogTail"]:::ring0
    sense["city_sense"]:::ring3
    feed["city_feed on a host"]:::ring3
    forge["agent forge, Tide"]:::ring3
    log["NEVL log of the City"]:::trusted
    world["nonos_city: City and Tape"]:::ring3
    looks["city_neon, nonos_city render, city_scene"]:::ring3
    capsule["capsule_city: modes, HUD, grade"]:::ring3
    comp["compositor window"]:::ring3
    agora["city_agora over net.nym"]:::ring3
    kernel -- "table, registry, log tail" --> sense
    sense -- "capsule_start, refusal, box_run" --> log
    feed -- "task, edit, test_run" --> log
    forge -- "task, test, build, engine records" --> log
    log -- "folded record by record" --> world
    world -- "City at the moment shown" --> looks
    looks -- "frame" --> capsule
    capsule -- "graded pixels" --> comp
    capsule -- "command, permission, sealed_approval" --> log
    agora -- "peer_visit, message" --> log
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## Where it sits

- A ring 3 capsule on `nonos_app_skeleton`, endpoint `service:5230:app.city`. [`Capsule.mk:7`](../../../userland/capsule_city/Capsule.mk#L7 "CAPSULE_SERVICE_ENDPOINT")
- Required capabilities `0x8000185D`: the window, IPC, Network for the line to `net.nym`, FileSystem for `/home/.city` and AttestRead for the unredacted process table, registry and log tail ([capsule README](../../../userland/capsule_city/README.md)). [`Capsule.mk:16`](../../../userland/capsule_city/Capsule.mk#L16 "CAPSULE_REQUIRED_CAPS")
- The kernel does not hold the City to one network service; its code does, and a test fails if any crate it is built from names a network service other than `net.nym`. [`city_proofs/tests/frames/egress.rs:63`](../../../userland/city_proofs/tests/frames/egress.rs#L63 "the_city_names_no_network_service_but_net_nym")
- `city` typed in a Terminal opens it ([`capsule_terminal/src/command/builtin/nox/open_name.rs:31-33`](../../../userland/capsule_terminal/src/command/builtin/nox/open_name.rs#L31-L33 "named")); its Launchpad tile is in no image ([`capsule_desktop_shell/Capsule.mk:33-40`](../../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")). [`capsule_desktop_shell/src/state/apps/table.rs:42`](../../../userland/capsule_desktop_shell/src/state/apps/table.rs#L42 "City")
- It looks at the machine once a second and paints on a 16 ms tick. [`capsule_city/src/city/app.rs:37`](../../../userland/capsule_city/src/city/app.rs#L37 "LOOK_EVERY_MS") [`window.rs:37`](../../../userland/capsule_city/src/city/window.rs#L37 "tick_interval_ms")

## The crates

| Crate | Owns | Entry |
|---|---|---|
| `capsule_city` | the window: the look at the machine, modes and keys, HUD panels, the art direction grade, the time slider, saving to `/home/.city`, the Agora line, the serial lines | [`act.rs:27`](../../../userland/capsule_city/src/city/act.rs#L27 "on_key") |
| `nonos_city` | the world (`City`, the fold, the layout), the model and Blueprint renderers, the flight recorder (`Tape`, `Playhead`, `fork`) | [`lib.rs:29`](../../../userland/nonos_city/src/lib.rs#L29 "Tape") |
| `city_neon` | the neon megacity: isometric, G-buffers, bloom, integers only; the ASCII look over it | [`render.rs:30`](../../../userland/city_neon/src/render.rs#L30 "Neon") |
| `city_scene` | Street: the city in pixel art, the user on foot among the agents | [`scene.rs:52`](../../../userland/city_scene/src/scene.rs#L52 "Scene") |
| `city_sense` | machine records from the bytes the kernel returns: starts, exits, load, refusals, box reports | [`sense.rs:33`](../../../userland/city_sense/src/sense.rs#L33 "Sense") |
| `city_feed` | a host tool writing sealed logs from git history, a source tree or `cargo test` output | [`main.rs:28`](../../../userland/city_feed/src/main.rs#L28 "main") |
| `city_agora` | the `NCTY` frames, addresses and read-only visits proven by seals, over Nym | [`agora.rs:51`](../../../userland/city_agora/src/agora.rs#L51 "Agora") |
| `city_proofs` | host proofs and benchmarks through the shipping renderers | [`userland/city_proofs/src/lib.rs:53`](../../../userland/city_proofs/src/lib.rs#L53 "draw") |
| `nonos_scene` | the Terminal World street of `capsule_terminal`, with the licensed sprite set; the City reuses its baked art | [`renderer_new.rs:56`](../../../userland/nonos_scene/src/renderer_new.rs#L56 "broken_art") |

Each crate has its own README beside its `Cargo.toml`; [nonos_city](../../../userland/nonos_city/README.md), [city_neon](../../../userland/city_neon/README.md) and [city_agora](../../../userland/city_agora/README.md) go deepest.

## Record kinds and the element each drives

`City::apply_event` is the single place a record changes the city. [`nonos_city/src/world/city.rs:86`](../../../userland/nonos_city/src/world/city.rs#L86 "apply_event")

| Kind | Element | Fold |
|---|---|---|
| `task_open`, `task_close` | an agent and its task | [`fold_work.rs:27`](../../../userland/nonos_city/src/world/fold_work.rs#L27 "task_open") |
| `edit` | a building in the district of its path, as tall as its lines; new files open a block when the district is full | [`fold_work.rs:46`](../../../userland/nonos_city/src/world/fold_work.rs#L46 "edit") |
| `test_run` | window light, cracks and smoke on the buildings of the task | [`fold_verdicts.rs:27`](../../../userland/nonos_city/src/world/fold_verdicts.rs#L27 "test_run") |
| `test_sealed`, `sealed_approval` | a suite waiting at the town hall, then approved or refused | [`fold_owner.rs:52`](../../../userland/nonos_city/src/world/fold_owner.rs#L52 "test_sealed") |
| `capsule_start`, `capsule_exit` | a house in the kernel quarter, on the first free plot | [`fold_machine.rs:46`](../../../userland/nonos_city/src/world/fold_machine.rs#L46 "capsule_start") |
| `refusal`, `box_run` | a spark on the invisible wall; a kill ends the house at once | [`fold_machine.rs:69`](../../../userland/nonos_city/src/world/fold_machine.rs#L69 "refusal") |
| `engine_stats`, `compute_load` | the power plant: engine load, or machine load after 10 s with no engine sample | [`fold_machine.rs:29`](../../../userland/nonos_city/src/world/fold_machine.rs#L29 "ENGINE_STALE_MS") |
| `engine_wave`, `engine_replay`, `engine_agent` | Tide waves, tokens, replays matched and live sessions at the plant | [`fold_engine.rs:27`](../../../userland/nonos_city/src/world/fold_engine.rs#L27 "engine_wave") |
| `build_done` | a ship in the harbour, sealed when it carries a receipt digest | [`fold_verdicts.rs:35`](../../../userland/nonos_city/src/world/fold_verdicts.rs#L35 "build_done") |
| `receipt` | the receipt kept for a program, by the BLAKE3 of its ELF, shown in the receipt panel | [`city.rs:103`](../../../userland/nonos_city/src/world/city.rs#L103 "Receipt") |
| `wallet`, `permission`, `command` | the town hall: treasury, grants and withdrawals, laws; `command` also assigns, halts and rezones | [`fold_owner.rs:67`](../../../userland/nonos_city/src/world/fold_owner.rs#L67 "command") |
| `peer_visit`, `message` | the Agora: peers met, visits and messages | [`fold_owner.rs:93`](../../../userland/nonos_city/src/world/fold_owner.rs#L93 "peer_visit") |
| unknown kinds of the agent feed | the Work view: goal, plan, crew, cases, spend | [`fold_feed.rs:28`](../../../userland/nonos_city/src/world/fold_feed.rs#L28 "feed") |
| `seal`, `fork` | nothing | [`city.rs:115`](../../../userland/nonos_city/src/world/city.rs#L115 "Seal") |

Where each kind comes from today (sensor, forge, Tide, the City itself) is the table in section 4 of [abi/event_log.md](../../../abi/event_log.md); the agent feed kinds are in [abi/event_log_agents.md](../../../abi/event_log_agents.md).

## Limits

- Roadmap elements with no record kind and no drawing yet: bridges for grants, walls per capability ceiling, storms for stale backups, unpushed commits, daylight from the real clock ([docs/roadmap/city.md](../../roadmap/city.md)).
- Programs are not opened, paused or stopped from the City; rows I1 and O-A18 are open ([README.md](README.md)).
- Districts come from `edit` paths cut to two directory components, not from a Vault project tree. [`layout.rs:81`](../../../userland/nonos_city/src/world/layout.rs#L81 "district_of")

## Check it yourself

```
cargo test --manifest-path userland/nonos_city/Cargo.toml
cargo test --manifest-path userland/city_sense/Cargo.toml
cargo test --release --manifest-path userland/city_proofs/Cargo.toml --test frames trace
```

Next: [design.md](design.md). Related: [Tide](../tide/README.md), [agents](../agents/README.md).
