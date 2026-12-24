# ADR 0024, start conditions: the reviews of the amendment and where each is met

Part of the [start](0024-toolchains-in-a-verified-region-start.md)
amendment of ADR 0024.

## The first review

A security review rejected the first draft with one blocker, six major
findings, seven minor ones and four nits. Each is met; nothing is built.

| # | Finding | Where it is met |
|---|---|---|
| B1 | The children of `cargo` and `cc` had a bound of zero, and the Done line of the plan was narrowed | A chain start of a program of the own bundle alone: depth 2, four live runs, the root of the starter shared, charged to the account of the Terminal, under the ceiling ([chain](0024-toolchains-in-a-verified-region-start-chain.md)). Done asks what it asked; its dependencies are named, the local form among them |
| M1 | The caps bound waived everything for a SpawnWindow caller | `TOOLCHAIN_CEILING` with `strict_missing`, no waiver, at step 13, as the last mask of the install, and at build ([bounds](0024-toolchains-in-a-verified-region-start-bounds.md#the-caps-ceiling)) |
| M2 | A killed caller leaked heap across disk reads | The records in the entry from step 14, the hashes, chunk and bounce in a scratch of the run; the residue of the block transport bounded by `READ_HELD_MAX` ([ends](0024-toolchains-in-a-verified-region-start-ends.md#what-a-killed-caller-leaves)) |
| M3 | The run could outlive its caller and hold `tool.P` | `ends_with` in the block of the run, read by teardown ([ends](0024-toolchains-in-a-verified-region-start-ends.md#the-run-ends-with-its-starter)) |
| M4 | The table lay outside the ledger, `ROOTS` and the reruns | `policy/toolchain_starts.bin`, in the ledger and the proof directories, named in `ROOTS` from the commit of the owner that adds the first sealed table, with its own `rerun-if-changed` ([table](0024-toolchains-in-a-verified-region-start-table.md#where-it-lives-and-the-ledger)) |
| M5 | The route could take every broker entry | One entry of the route in the whole books, chains included; ADR 0004 bounds and installer pages amended ([bounds](0024-toolchains-in-a-verified-region-start-bounds.md#one-broker-entry)) |
| M6 | The units contradicted themselves | A review class and a gate per unit ([units](0024-toolchains-in-a-verified-region-start-units.md)) |
| m1 to m7, nits | Routes and start, name collisions, `Shelf::judge`, a cache hit under the lock, the row hash, the child place, planted reverts; wording; `/toolchains` | Each on the route, table, ends and [tests](0024-toolchains-in-a-verified-region-start-tests.md) pages |

## The second review

The second review accepted the revision with six major conditions and
nine minor ones.

| # | Condition | Where it is met |
|---|---|---|
| R1 | The hashes claim was not given back after step 13 | `finish` gives it back on every return that did not settle the hashes ([ends](0024-toolchains-in-a-verified-region-start-ends.md#the-hashes-claim)); S7 test: EAGAIN at step 15, then vfs reads |
| R2 | The block transport allocates before it yields | Not met in this round: the 8 KiB bound was false for USB, and a copied `spent` did not bound the kills. Met in the third round, C-A and C-B below. Steps 1 to 10 said to allocate without a yield; `list::held` named |
| R3 | Child roots were neither distinct nor under `child/` | Superseded by record G2: a child shares the root of its starter, so no child root is made to nest or collide; a root start waits while any process rooted in its tree is left, so no reclaim takes a root a child holds ([clients](0024-toolchains-in-a-verified-region-start-clients.md)); tested |
| R4 | The dependencies of Done were wrong | The plan names the chain, the local-form record and vendored sources; Done asks what it asked |
| R5 | The lock order of the tie was unstated | `ends_with`, written before the block is shared, read by teardown; no lock of `RUNS`. How the list selects it is C-D below |
| R6 | A run could hold the route entry | Not met in this round: the root-first mark did nothing or could stick. Met in the third round, C-B and C-C below |
| minor | The tree of a chain run; the gate of the table; the ceiling on a development kernel; the cost for Go; length with scratch; the live count again; the record index; member grants; the scratch apart from the image | The chain, route, bounds, table and tests pages say each |

## The third review

The third review found R1, R3 and R4 met and set four major conditions and
three minor ones.

| # | Condition | Where it is met |
|---|---|---|
| C-A | `READ_HELD_MAX` was false for USB, whose read header reserves room for its data | S6 sizes the USB read header at 12 bytes; a table of what each of the ahci, virtio, nvme, wire and usb reads holds, from the code; the S6 proof covers the five; one stale reply a reply inbox counted ([ends](0024-toolchains-in-a-verified-region-start-ends.md#what-a-killed-caller-leaves)) |
| C-B | `spent` lay in each copy of the record | One `Arc<ChainState>` a chain, the token and `spent`; the entry holds it, and the orphan of the books sets it ([chain](0024-toolchains-in-a-verified-region-start-chain.md#the-route-entry)); test: N threads killed, one orphan |
| C-C | The root-first mark did nothing, or could stick | A reservation slot, cleared on take, lapse or death, its lapse and the bar on a lapsed tid as first made both replaced under M-1 below; that root starts can delay or starve the chains of another Terminal is said; booted tests |
| C-D | `list` returned nothing for a block that is no tool, and selected by parent link | `ends_with` is the tgid of the starter; `list` keeps the leader rule, drops the early return, and adds `ended_with`, selecting by that field ([ends](0024-toolchains-in-a-verified-region-start-ends.md#the-run-ends-with-its-starter)); tests for a Terminal that is no tool and a start from a thread that is no leader |
| minor | A block torn down between `add_under` and the queue; the `RUNS` record lost by a kill in `finish`; starvation of the chains of another Terminal | Install refuses to queue a claimed or zombie block, ESRCH; the record written before the queue; the starvation said on the chain page |

## The fourth review

The fourth review found C-A, C-B and C-D met and set one major condition
and five minor ones.

| # | Condition | Where it is met |
|---|---|---|
| M-1 | The reservation lapsed 1 s after it was taken, shorter than a slow stage | The slot holds while an entry of the route is `Live` or `Dying` and 1 s after the last is freed, clearing at once at the death of its tid; the Terminal retries up to 140 s, from 256 MiB at 4 MiB/s; no bar on asking again, as it would stop no abuse; `bundle_hog` on USB and TCG ([chain](0024-toolchains-in-a-verified-region-start-chain.md#the-route-entry)) |
| minor | The slot at step 11; the race of install; `end` and the parent link; the `ChainState` reference in the hold; `spent` in `make_dying` | The slot asked again under the lock of the books; the state lock held across the enqueue; `end` takes `ends_with` ([ends](0024-toolchains-in-a-verified-region-start-ends.md#the-run-ends-with-its-starter)); the reference handed back with the records and dropped outside the hold, in `hold_tests`; `spent` set in `make_dying`; each tested |

## The fifth review

The fifth review set no major condition, and four minor ones and two nits.

| # | Condition | Where it is met |
|---|---|---|
| 1 | A chain caller would take EAGAIN as fatal | `mk_toolchain_start` in libc retries EAGAIN with backoff up to `ROOT_RETRY_S`, for root and chain callers (S9); booted test: a root start in one Terminal during a cargo chain in another, which completes |
| 2 | The cap left out the spawn, the map and the drain, and other root starts could take the freed entry | 140 s marked provisional, to become twice the worst stage S10 measures whole; while the slot holds, the freed entry goes to its tid first, steps 3 and 11 |
| 3 | The delay of chains was understated | The busy time of the route plus 1 s |
| 4 | The lock order of the enqueue | The state of the block, then `PID_RUN_QUEUE`, beside table then state of `add_under`; Ready set in the same hold ([ends](0024-toolchains-in-a-verified-region-start-ends.md#the-run-ends-with-its-starter)) |
| nits | The check of `tool_finish.rs`; the figure of the slowest medium | Item 4 of the ends page replaces that check; the figure is measured in S10 |

