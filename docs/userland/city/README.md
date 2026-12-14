# The City

The City is the NØNOS desktop view of the work on a machine: the software that agents build, the programs the kernel runs and the refusals it makes, drawn as a city that is folded only from the NEVL event log ([abi/event_log.md](../../../abi/event_log.md)). It guarantees two things a test can check: every element on screen traces to a record, so the same log draws the same pixels on every architecture, and nothing moves when nothing happens. In 0.9.4 it is a development capsule, built into development images and not into a release.

## What it guarantees

- The city is a function of its records alone. `City::apply` folds one record at a time, and replaying a log draws the same city. [`nonos_city/src/world/city.rs:70`](../../../userland/nonos_city/src/world/city.rs#L70 "replaying") [`city.rs:71`](../../../userland/nonos_city/src/world/city.rs#L71 "apply")
- An empty city is one frame at every moment; every kind the city draws changes its frame; seals, forks and unknown kinds change nothing. [`city_proofs/tests/frames/trace.rs:39`](../../../userland/city_proofs/tests/frames/trace.rs#L39 "an_empty_city_is_the_same_frame_at_every_moment") [`trace.rs:48`](../../../userland/city_proofs/tests/frames/trace.rs#L48 "every_kind_the_city_draws_changes_its_frame") [`trace.rs:58`](../../../userland/city_proofs/tests/frames/trace.rs#L58 "the_logs_own_records_and_unknown_kinds_draw_nothing")
- The fixture frame has one SHA-256, held in the test, because the renderer uses integers only. [`city_proofs/tests/frames/replay.rs:73`](../../../userland/city_proofs/tests/frames/replay.rs#L73 "the_fixture_frame_has_its_hash")
- A rewind is the city as it was, and a forked game replayed on its parent draws every frame it drew. [`replay.rs:61`](../../../userland/city_proofs/tests/frames/replay.rs#L61 "a_rewind_is_the_city_as_it_was") [`recorder.rs:79`](../../../userland/city_proofs/tests/frames/recorder.rs#L79 "a_forked_game_replays_exactly_on_its_parent")
- After every look at the kernel process table the City shows exactly the programs the table lists. [`city_sense/tests/agree.rs:73`](../../../userland/city_sense/tests/agree.rs#L73 "every_look_leaves_the_city_showing_what_the_table_lists")

## Pages

| Page | What it answers |
|---|---|
| [overview.md](overview.md) | Where the City sits, the nine crates and what each owns, and the record kind behind each element |
| [design.md](design.md) | How records become the city: the fold, the layout, rewind, fork and replay, modes, looks, art directions and the frame budget |
| [operations.md](operations.md) | How to build, open, drive and measure it: the development profile, the keys, `tools/nonos-city-gate`, the serial lines and the host tests |
| [directions/](directions/README.md) | Host renders of the three art directions in each look at 1920x1080 and 3840x2160, and the Terminal World street |
| [drone-glow/](drone-glow/README.md) | Before and after crops of the builder drone glow, lit only where the drone shows |

What 0.9.4 added is in [the-city.md](../../release/0.9.4-what-is-new/the-city.md). The vision, with rows not yet in the release tables, is [docs/roadmap/city.md](../../roadmap/city.md). The booted design review set is in [city-design-shots](../../release-evidence/0.9.4/city-design-shots/README.md).

## Status

The City is marked a development capsule, `CAPSULE_DEV_ONLY := 1` in [`Capsule.mk:21`](../../../userland/capsule_city/Capsule.mk#L21 "CAPSULE_DEV_ONLY"). No store entry packs it and no release takes it until its publisher key, certificate, seal enrollment and receipts exist ([capsule README](../../../userland/capsule_city/README.md)). The rows, as the 0.9.4 pages state them:

| Row | Gate | Status | Source |
|---|---|---|---|
| D1 | every moving element traced to a real record | built | [gates-city](../../release/0.9.4-gates-city.md) |
| D2 | 60 frames per second with 16 agents, 1080p and 4K, under KVM | built (23.4 and 13.5 under TCG, not the gate; the KVM gate run drew the city at 1080p and 4K, image e559defb…2b7db2, frame times not yet reported) | [gates-city](../../release/0.9.4-gates-city.md) |
| D3 | rewind, fork, replay; the city survives a reboot | built (part) | [gates-city](../../release/0.9.4-gates-city.md) |
| D4 | the Agora between two machines over Nym | open | [gates-city](../../release/0.9.4-gates-city.md) |
| I1, O-A18 | a program stopped from the City; process list and City agree every frame | open | [gates-city](../../release/0.9.4-gates-city.md), [os-apps](../../release/0.9.4/os-apps.md) |
| I2 | removing a bridge revokes the capability of the running program | open | [gates-city](../../release/0.9.4-gates-city.md) |
| I3 | fork, two solutions, the tests choose, replay matches | open | [gates-city](../../release/0.9.4-gates-city.md) |
| I8 | the history of the city signed by the TPM and verified offline by a visitor | open | [gates-city](../../release/0.9.4-gates-city.md) |
| DS-1 | one design system in the toolkit for every window, the City and the terminal | built | [design](../../release/0.9.4/design.md) |
| DS-2 | three booted art directions; glacier the default City and terminal look | built | [design](../../release/0.9.4/design.md) |
| DS-5, U6, O-A1 | 60 frames per second on every screen | open | [design](../../release/0.9.4/design.md), [os-apps](../../release/0.9.4/os-apps.md) |
| DS-7 | first-party City street art; Terminal World keeps the licensed scene | open | [design](../../release/0.9.4/design.md) |
| O-T8 | reduced motion honoured by the City and every animation | open | [os-apps](../../release/0.9.4/os-apps.md) |
| A-3, A-12 | the City on the M5 panel, at 60 frames per second | open | [m5](../../release/0.9.4/m5.md) |

## Related

- [Tide](../tide/README.md): the engine whose `engine_stats`, `engine_wave` and `engine_agent` records drive the power plant.
- [Agents](../agents/README.md): the forge whose task, test, build and wallet records raise and light the towers.
- The Agora: [docs/roadmap/nox-agora.md](../../roadmap/nox-agora.md) and [nox-and-the-agora.md](../../release/0.9.4-what-is-new/nox-and-the-agora.md); the City side is `city_agora`, in [overview.md](overview.md).

## Limits

- Not enrolled: the City runs only on a development image signed with the scratch keys of that image ([capsule README](../../../userland/capsule_city/README.md)).
- The only frame rates measured are under QEMU TCG, not KVM and not on hardware (D2 above).
- Agent edit records still come from the host tool `city_feed`, not from agents writing them. [`city_feed/src/main.rs:28`](../../../userland/city_feed/src/main.rs#L28 "main")
- The open world of the roadmap (rows W1 to W5: street view at 60 frames per second, published districts, paid installs) has no 0.9.4 release row and is not built.

## Check it yourself

```
cargo test --manifest-path userland/nonos_city/Cargo.toml
cargo test --release --manifest-path userland/city_proofs/Cargo.toml
tools/nonos-dev-image --profile city
tools/nonos-city-gate --size 1920x1080 --out gate/gate-1920x1080.json --smp 4
```
