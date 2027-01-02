# shootdown_proofs

An exhaustive search of the x86_64 TLB shootdown protocol
(`src/memory/paging/manager/shootdown/`) over every interleaving of one round
with the CPUs it must reach. It also covers the APs that are brought up, or
given up on, while the round runs (`src/smp/init/ap_unit.rs`, `src/smp/ap/`).

The model is a state machine written from the code, not the code itself. Each
step is one atomic action that the code takes:

- the page-table write;
- `select` reading one descriptor;
- marking one target;
- a target taking its mark, flushing and acknowledging;
- an AP being started, woken by INIT, claiming its start and publishing
  `Online`;
- the boot CPU giving up on an AP before it claimed;
- the boot CPU asking an AP that claimed and missed its online deadline to
  park, the AP parking at a checkpoint of its bring-up, and INIT resetting it
  once it has (`src/smp/init/ap_unit.rs`, `src/smp/ap/park.rs`).

The hardware may fill or evict a TLB entry at any step on any CPU that runs
kernel code. INIT empties a TLB.

Three properties are checked in every reachable state:

- Once the round returns, no CPU that can still run kernel code holds the
  old translation.
- While the round waits, every outstanding acknowledgement belongs to a target
  that will answer it, so the wait ends.
- No AP can park while it holds a lock taken in `bring_up`.

`src/tests/owing_tests.rs` runs the kernel file that names the CPUs a slow or
timed-out round waits for: those that are online and marked, and no other.

## A fault that came too early

`src/tests/early_walk_tests.rs` runs the aarch64 files
`exceptions/early_walk/` over a walker, a clock and CPUs of its own. A kernel
load or store that found no translation for a kernel address runs again when
the walker finds the page now, for the access that was made. Every other
exception takes the path it had. One instruction goes back for one address 8
times within 10 ms at most. PAR_EL1 is put back, for a walk the exception came
in between, and each CPU counts what it ran again for the log.

`src/tests/early_user_tests.rs` does the same for a load, a store and a fetch
of EL0. There the walker is asked only whether the page is there: what it
allows is found by the instruction. A fault of EL0 on a kernel address asks
nothing. `verification/host_mutants/early-walk.json` has a
mutant for each rule.

## What a change owes

`src/tests/owed_tests.rs` and `src/tests/owed_run_tests.rs` run the kernel
files themselves (`mapping/install.rs`, `install_in_asid.rs`, `remove.rs`,
`remove_in_asid.rs`, `pending_flush.rs`, `pending_flush_install.rs` and
`shootdown/flush.rs`) over one page table and a TLB that writes down each
request. They run on a machine whose invalidation reaches every CPU, as on
aarch64, and on one where it does not:

- a page mapped over an invalid entry asks the CPU that maps it alone;
- a valid entry that is replaced is dropped on every CPU;
- where one invalidation reaches every CPU, a cleared entry has been dropped
  on all of them before the paging lock is free;
- no round is asked for before the invalidation it is about.

`verification/host_mutants/tlb-owed.json` has a mutant for each rule.

## What a target does

`src/tests/answer_tests.rs` runs the handler of the kernel
(`shootdown/handle.rs`). Where one invalidation reaches every CPU the
initiator has made it before it asks, so a target synchronizes, acknowledges
and drops nothing; elsewhere it drops the pages first. The model searches the
first kind of machine too (`Reach::Every`), up to 4 CPUs, and finds the stale
entry when the invalidation did not go that far (`Reach::OwnUntold`).
`verification/host_mutants/tlb-answer.json` has a mutant for each rule.

## CPUs that leave the process

A round for a page of a process skips a CPU that runs another one.
`src/switching.rs` lets two CPUs leave and come back at every step of such a
round. On x86_64 the load of the root drops the entries. On aarch64 they are
tagged and stay, and the invalidation of the originator drops them wherever
the CPU is. Tagged entries without such an invalidation leave the old page
behind, and so does a CPU that records the space after it loads the root.

## Results

Every machine from 2 to 4 CPUs is searched, with every number of APs online
at the start and both flush kinds (`invlpg` and a CR3 reload). Five CPUs are
searched once for the rules of the kernel. With the park path in play, where the
boot CPU may ask any AP to park at any step of its bring-up, the step counter
multiplies the states (395 thousand at three CPUs), so that path is searched
up to three CPUs.

Each rule has a mutant that removes it, and the search must find a
counterexample for each one:

| Mutant | What breaks |
|---|---|
| target `Online` only, as the code did before | an AP that woke and cached the old page before the write keeps it after the round |
| no acknowledgement for an abandoned target | the wait never ends |
| select before the write | an AP that comes up in between keeps the old page |
| acknowledge before the flush | the round returns before the target flushed |
| CR4.PGE on the initiator with a CR3-reload flush | the GLOBAL kernel entry survives the reload |
| leave the set at the park request, before `Parked` and INIT | the AP still runs with the old page after the round |
| a checkpoint inside a lock | an AP can park holding it |

`scripts/check_ap_checkpoints.py` holds the kernel `bring_up` to the
those of model: every step followed by a checkpoint, and no lock held across its
statements.

Memory is sequentially consistent in the model. The code gets that from its
`SeqCst` fences. They sit before `select`, between marking a target and
sending to it, and between the boot CPU `Starting` store and INIT.

## Run

```
cargo test --release
cargo clippy --release --tests -- -D warnings
```

50 tests, about a minute on one core, most of it the five-CPU search.
