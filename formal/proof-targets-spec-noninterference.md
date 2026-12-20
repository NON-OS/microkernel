# Proof targets: F6

Noninterference between capsules, proved over the specification.

### F6. Noninterference between capsules: proved over the specification

The policy (`formal/Formal/Cap/Domain.lean`): process `a` may interfere with
a set of processes `D` when it is a member, holds a capability to an object a
member also holds, or has a reply owed between one of its threads and a
thread of a member. `Apart s D a` says none holds. `Kept D s s'` says
everything of `D` in `s` is the same in `s'`: every slot of every member; the
class mask, scheduling maximum and object count of a live member; what a
thread of a live member is doing, its inbox, reply right, wait bits and table;
the notification word, thread level, frames and seal of an object only
members hold; the mappings of an address space only members hold that maps
only such memory objects. The ghost clock and derivation times are global
and are no part of it.

```lean
theorem local_respect {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s) (K : SpaceInv s)
    {st : Step P s s'} {a : Pid} (hb : StepBy st a) {D : Pid → Prop} (A : Apart s D a) :
    Kept D s s'
theorem sep_step {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s) (st : Step P s s')
    {D : Pid → Prop} (S : Sep s D) : Sep s' D
theorem outside_run_kept {P : Plat} {D : Pid → Prop} {s s' : St} (hr : Reachable P s)
    (S : Sep s D) (r : OutRun P D s s') : Kept D s s' ∧ Sep s' D
```

Proved: `local_respect` (`LocalRespect.lean`), the first unwinding condition,
from the locality theorems with the actor named: `table_by`, `thread_by`,
`rest_by`, `proc_by`, `obj_by`, `maps_by`. `Sep s D` (`Sep.lean`): no outsider
may interfere with `D`; `sep_step` (`SepStep.lean`): every step, by a member
or an outsider, keeps it. `outside_run_kept` (`OutRun.lean`): from a reachable
state where `D` is separated, any run of steps each taken by a process outside
`D` keeps everything of `D`. Axioms: propext, Classical.choice, Quot.sound.

Over the code, `run_local_respect` and `run_outside_kept`
(`CapCoreLifeActorRefinement.lean`) are `local_respect` over a successful
`life::run`, whose refinement names the caller as the actor (`run_by`); the
other entries of the core are refined with no actor named.

`View D s t` (`View.lean`) is the relation the second half is stated in: `s`
and `t` are the same to `D`, slots compared up to the ghost `born`.
`view_out` (`ViewOut.lean`): a step outside a separated `D` that takes no free
pid of `D` keeps it, under `Owned` (every pid of `D` acts on the table of a
member) and `MapSep` (an address space a member holds maps only memory objects
no outsider holds). On `life::run`: `run_view_out`.

```lean
theorem step_consistent {P : Plat} {D : Pid → Prop} {s t s' t' : St} (B : Both P D s t)
    {st1 : Step P s s'} {st2 : Step P t t'} {l : Act} (d1 : Does st1 l) (d2 : Does st2 l)
    (hD : D (l.actor s)) : View D s' t'
theorem noninterference {P : Plat} {D : Pid → Prop} {s t s' t' : St} (hs : Reachable P s)
    (ht : Reachable P t) (Ss : Sep s D) (Ts : Sep t D) (Ms : MapSep s D) (Mt : MapSep t D)
    (Os : Owned s D) (Ot : Owned t D) (V : View D s t) (r : Paired P D s t s' t') :
    View D s' t'
```

Proved: `step_consistent` (`StepCons.lean`), the second unwinding condition.
`Act` (`Act.lean`) labels a call with what the caller passes and what the
kernel chooses for it; `Both` (`Seen.lean`) is `View` with the invariants and
`Sep` of both states. `noninterference` (`Noninterference.lean`): in `Paired`
runs outsiders take any steps that take no free pid of `D`, and members make
the same calls in the same order. Axioms: propext, Classical.choice,
Quot.sound.

Open: the allocation channel. Which fresh object, pid, slot and frame a call
is given is global; the theorem takes each member call as taken in both runs
and says nothing of a call that succeeds in one and fails in the other. Over
the code `run_refines` names the label of the five table calls of `life::run`
(`run_paired_both`); the other entries of the core are not labelled.
Outside the model: timing and scheduling channels, DMA (release row F-10) and
multicore (F-8).
