# The City: the desktop drawn from kernel state

Code: `capsule_desktop_shell`, `compositor`, `capsule_wm`, `toolkit`, the
event log (`abi/event_log.md`) and the flight recorder.

The City is the NØNOS desktop. It is drawn live from the state of the kernel,
and every pixel traces to a real record. Nothing is animated from invented
data: when nothing happens on the machine, nothing moves.

## What each element shows

| On screen | What it is | Source |
|---|---|---|
| district | a project or module | Vault project tree |
| building, height | a file, its size | Vault |
| lit, dark, cracked windows | tests passing, not run, failing | `agent_forge` test records |
| scaffolding | unsaved or unmerged work | Vault, `agent_graph` |
| a figure in the street | a thought: planner, coder, tester, reviewer, juror, visitor | the thought table |
| the badge of a figure | model, adapters, tokens per second, wave, spend left | `engine_wave` records |
| wall | a capability ceiling | the kernel capability table |
| bridge | a grant the person made | capability grant records |
| spark on a wall | a refusal, with the reason of the kernel | refusal records |
| power plant | Tide: waves, load, saturation | `tide_engine` |
| harbour, ships | finished builds with receipts; unpushed commits | Vault, receipts |
| storm | a stale backup | Vault |
| town hall | the person: goals, approvals, grants, reminders | the shell |
| seal on a building | a proven program; opens its receipt trail | [proofs.md](proofs.md) |
| time slider | the flight recorder: rewind, fork, replay | the event log |
| Agora plaza | the market, other machines, bounties, juries | [nox-agora.md](nox-agora.md) |
| daylight, weather | the real clock, the real load | the kernel |

Every running program is also a building, so the City is the task manager:
programs are opened, paused and stopped from it, and the kernel process
list and the City agree on every frame.

## How it is fed and drawn

1. Every subsystem writes event-log records (typed, timestamped, signed in
   batches). The City reads them live through one read-only capability.
2. A model in the shell turns records into an entity graph. Layout is
   deterministic from the project tree, so the same history draws the same
   city on every machine.
3. The renderer draws isometric tiles and sprites on the CPU into the
   the buffers of the compositor: SIMD blits, dirty rectangles, atlas caches, frame
   pacing on the vblank of the display. Text goes through the toolkit at 1080p,
   4K and the panel of the M5. The target is 60 frames per second with 16 agents
   working, CPU only, with Tide running and the renderer on one core.
4. The camera moves from world map to city, street, building, one file
   code, and the live token stream of one agent.
5. Rewind replays the event log into a fresh model; fork starts a separate
   timeline; replay must match byte for byte.

## The open world

The City is also a place people go. The city of each machine is a district of
one public world, and the world is entered, not watched.

1. Explore. The camera leaves the isometric map for a street-level view
   that walks and drives through the city: the buildings are the
   programs and files of the table above, the traffic is real IPC and
   network flows, and every door opens what it stands for. The isometric
   map stays the overview.
2. Built live. An agent given a prompt builds the program on the machine
   (plan, code, compile with the native toolchains of
   [runtimes.md](runtimes.md), test), and its building rises while it
   works, floor by floor as files land and lit as tests pass.
3. Published, the building joins the public map. A published program
   listing, its receipt and the shape of its building are carried by the mesh
   ([mesh.md](mesh.md)) over Nym, with no server: each machine keeps the
   listings it has fetched, checks every one against its signature and
   receipt, and draws the districts of other machines from them. Visiting
   a district fetches nothing that is not signed by the machine that
   published it.
4. Paid. Each listing names the bonded machine of the publisher; an install
   settles through `NoxWorkSettlement`, and the share of the creator is paid per
   verified install ([nox-agora.md](nox-agora.md)).

| Row | Gate |
|---|---|
| W1 | the street-level view: walk and drive a booted city at 60 frames per second at 1080p under KVM, every building and vehicle traced to a record |
| W2 | one prompt, and an agent builds, compiles and tests a C, a Python and a Rust program on the machine while its building rises on screen; recorded |
| W3 | three booted machines, no server reachable: one publishes, the other two see its district on their public map within a minute over Nym, and refuse a forged listing |
| W4 | an install from a visited district settles on a mainnet fork and the share of the creator is paid; recorded |
| W5 | the public map with 10,000 listings from a test mesh: entry under a second, 60 frames per second while moving |

## Design system

One design system serves every window, the City and the terminal: type
scale, colour, spacing, motion, icons and components live in the toolkit,
and no application draws its own chrome. Every screen is reviewed from
booted screenshots at 1080p and 4K before it ships.

## Release gates

| Row | Gate |
|---|---|
| D1 | a 30-minute recording on a fresh image: goal typed, tests approved, agents building on screen; every moving element traced to an event-log record by replay |
| D2 | 60 frames per second reaching the screen at 1080p and 4K with 16 agents working and Tide running, CPU only |
| D3 | after a reboot the city is the one it was; rewind, fork and replay work |
| D4 | two booted machines: publish, see the listing, buy on a fork, visit the city of the seller over Nym; a bounty posted, worked and judged |
| I1 | a program stopped from the City; process list and City agree every frame |
| I2 | removing a bridge revokes the capability of the running program |
| I3 | fork, two solutions, the tests choose, replay matches |
| I8 | the history of the city signed by the TPM and verified offline by a visitor |
| U1 | the design system in the toolkit; every shipped window uses it |
| U2 | 1080p, 1440p and 4K read at the same physical size |
| U5 | keyboard reaches everything; contrast at least 4.5:1; text scaling; reduced motion |
| U6 | every screen holds 60 frames per second at 1080p and 4K under KVM |
| n/a | the City at 60 frames per second on the panel of the MacBook Air M5, native |
