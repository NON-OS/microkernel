/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The developer workbench: a confined tier for code built on this machine.

DRAFT FOR REVIEW. The Rust this models does not exist yet. Each definition
below names the pure function it will be extracted from; until extraction lands,
these are the statements the code must be written to satisfy, not proofs about
code. The refinement lemmas that tie them to the extracted functions come with
the code.

The layer is kept beside the whole-system state rather than inside it, so the
constructors of `Formal.Op` and the proofs that case on them are untouched.
What it adds per process: a workbench label set at spawn and never shed, the
role a capsule was spawned as, a capability word, whether it may run, and the
sockets and broker handles it holds. Per workbench: its grants, its key
epoch, and whether it was revoked.
-/

import Formal.State
import Formal.Data.CapBits

namespace Formal.Workbench

open Formal

abbrev WbId := Nat
abbrev Pid := Nat

/-- `Capability::Workbench`: the kernel's own bit, read from `Data.CapBits`,
    which `gen_tables.py` writes from the kernel's capability table. No number
    is written here, so a renumbering there is a renumbering here. -/
def capWorkbench : Nat := Data.capWorkbench

/-- `1 << i`. -/
def bit (i : Nat) : Caps := 1 <<< i

theorem has_bit (i j : Nat) : has (bit i) j = decide (i = j) := by
  unfold has bit
  rw [Nat.one_shiftLeft, Nat.testBit_two_pow]

/-- The role a Linux personality capsule was spawned as
    (`userspace::capsule_linux::roles`). `other` stands for every role and
    every capsule that is not the workbench's personality. -/
inductive Role where
  | appLinuxWorkbench
  /-- The desktop shell that draws the trusted band, the sole caller of
      `MkWorkbenchGrant` and `MkWorkbenchLaunch`. Only the kernel spawns it. -/
  | shell
  | other
  deriving DecidableEq, Repr

/-- The workbench role's capabilities (`role_caps(APP_LINUX_WORKBENCH)`):
    CoreExec, IPC, Memory, ForeignExec and Workbench, nothing else. -/
def wbRoleCaps : Caps :=
  bit Data.capCoreExec ||| bit Data.capIPC ||| bit Data.capMemory |||
    bit Data.capForeignExec ||| bit capWorkbench

/-- The most any member of a workbench holds before grants (`WB_CEILING`).
    It equals the role's own word: a native tool launched in gets no more than
    the personality does. -/
def wbCeiling : Caps := wbRoleCaps

/-- The bits a grant may carry (`GRANTABLE`). Network is a grant record that
    `net.sockets` checks, not a capability bit, so no capability bit is
    grantable today. Kept as a definition so widening it is one visible edit
    and every theorem below re-checks it. -/
def grantable : Caps := 0

/-- `member_caps(requested, ceiling, grants)`: the pure cut applied at spawn
    and on every grant change. -/
def memberCaps (requested ceiling grants : Caps) : Caps :=
  requested &&& (ceiling ||| grants)

/-- Which roles a process of role `parent` may spawn (`role_spawn`): anything
    ordinary; the workbench personality only from the shell; the shell never. -/
def rolePermitted (parent child : Role) : Bool :=
  match child with
  | .other => true
  | .appLinuxWorkbench => parent == .shell
  | .shell => false

/-- `child_label(parent, launch, by_shell)`: a labelled parent's label is the
    child's, whatever is asked; only the trusted-band shell may place an
    unlabelled child into a workbench. -/
def childLabel (parent : Option WbId) (launch : Option WbId) (byShell : Bool) :
    Option WbId :=
  match parent with
  | some b => some b
  | none => if byShell then launch else none

/-- The label of a spawn made by `caller` on behalf of `behalf`: the union of
    the two. Two different workbenches in one spawn are refused (`none`). -/
def unionLabel (a b : Option WbId) : Option (Option WbId) :=
  match a, b with
  | some x, some y => if x = y then some (some x) else none
  | some x, none => some (some x)
  | none, some y => some (some y)
  | none, none => some none

/-- `spawn_label(caller_wb, behalf_wb, launch, by_shell)`: the union of the
    caller's and the beneficiary's labels; only when both are unlabelled may
    the shell launch into a workbench. `none` is a refusal. -/
def spawnLabel (caller behalf : Option WbId) (launch : Option WbId) (byShell : Bool) :
    Option (Option WbId) :=
  match unionLabel caller behalf with
  | none => none
  | some (some b) => some (some b)
  | some none => some (childLabel none launch byShell)

/-- `may_send(sender_wb, receiver_wb, receiver, allowlist)`: a member reaches
    only its own workbench and the endpoints the person allowed it. -/
def maySend (senderWb receiverWb : Option WbId) (receiver : Pid) (allow : WbId → List Pid) :
    Bool :=
  match senderWb with
  | none => true
  | some b => receiverWb == some b || (allow b).contains receiver

/-- `needs_mark(owner_wb)`: the compositor marks a layer exactly when its
    owner carries a label. -/
def needsMark (ownerWb : Option WbId) : Bool := ownerWb.isSome

/-- How an image was admitted to run in a process. -/
inductive Admit where
  /-- A production gate: vendor, enrolled root, publisher or local install. -/
  | prod
  /-- `MkWorkbenchAdmit`, under the workbench named. -/
  | workbench (b : WbId)
  deriving DecidableEq, Repr

inductive Kind where
  | native
  | foreignGuest
  deriving DecidableEq, Repr

/-- Where an image's bytes came from, as the install path sees them. -/
inductive Origin where
  | mirror
  | market
  | workspace
  deriving DecidableEq, Repr

structure WState where
  /-- `None` for a pid not alive. -/
  caps : Pid → Option Caps
  wbOf : Pid → Option WbId
  role : Pid → Role
  kind : Pid → Kind
  admission : Pid → Option Admit
  runnable : Pid → Bool
  sockets : Pid → List Nat
  brokerHandles : Pid → List Nat
  grants : WbId → Caps
  epoch : WbId → Nat
  revoked : WbId → Bool
  /-- The endpoints (as their serving pids) a workbench's members may reach. -/
  allow : WbId → List Pid
  /-- Ghost: every message sent, sender then receiver. -/
  sent : List (Pid × Pid)
  /-- The word each process asked for at spawn; grants re-cut from it, so a
      later, wider grant restores what a narrower one removed. -/
  requested : Pid → Caps
  /-- Tags minted by `MkWorkbenchSeal`: the workbench and the epoch each was
      made under. -/
  tagWb : Nat → Option WbId
  tagEpoch : Nat → Nat

def WState.init : WState where
  caps := fun _ => none
  wbOf := fun _ => none
  role := fun _ => .other
  kind := fun _ => .native
  admission := fun _ => none
  runnable := fun _ => false
  sockets := fun _ => []
  brokerHandles := fun _ => []
  grants := fun _ => 0
  epoch := fun _ => 0
  revoked := fun _ => false
  allow := fun _ => []
  sent := []
  requested := fun _ => 0
  tagWb := fun _ => none
  tagEpoch := fun _ => 0

def WState.alive (s : WState) (p : Pid) : Prop := s.caps p ≠ none

/-- `MkWorkbenchAdmit`'s tag check, less the keyed hash: the tag was made for
    `b`, under its current epoch, and `b` is not revoked. -/
def WState.tagValid (s : WState) (b : WbId) (t : Nat) : Prop :=
  s.revoked b = false ∧ s.tagWb t = some b ∧ s.tagEpoch t = s.epoch b

/-- The workbench bit is struck from every role but the workbench's own
    (`role_caps`), before the member cut. -/
def roleWord (r : Role) (requested : Caps) : Caps :=
  match r with
  | .appLinuxWorkbench => wbRoleCaps
  | .shell => excess requested (bit capWorkbench)
  | .other => excess requested (bit capWorkbench)

/-- The word a new process is installed with. -/
def spawnWord (s : WState) (lbl : Option WbId) (r : Role) (requested : Caps) : Caps :=
  match lbl with
  | some b => memberCaps (roleWord r requested) wbCeiling (s.grants b)
  | none => roleWord r requested

inductive WOp where
  /-- The kernel's own spawn at boot or from its role table, with no parent:
      never labelled. -/
  | boot (child : Pid) (role : Role) (requested : Caps)
  /-- A spawn of `child` by `parent`, as `role`, asking for `requested`;
      `launch` is `MkWorkbenchLaunch`'s, honoured only from the shell. -/
  | spawn (parent child : Pid) (behalf : Option Pid) (role : Role) (kind : Kind)
      (requested : Caps) (launch : Option WbId)
  /-- A new thread of `leader`'s group (`spawn_thread_in`). -/
  | thread (leader child : Pid)
  /-- An IPC send from `p` to `q`. -/
  | send (p q : Pid)
  /-- The shell allows workbench `b` to reach endpoint `ep`. -/
  | allowEndpoint (caller : Pid) (b : WbId) (ep : Pid)
  /-- `MkWorkbenchAdmit` or a production gate admits an image in `p`. -/
  | exec (p : Pid) (a : Admit)
  /-- `MkWorkbenchGrant` by `caller`; the kernel serves it only to the shell. -/
  | grant (caller : Pid) (b : WbId) (g : Caps)
  /-- `MkWorkbenchRevoke` by `caller`: stop for good, and retire the key epoch.
      Shell-only: a member cannot revoke its own or another workbench. -/
  | revoke (caller : Pid) (b : WbId)
  /-- The band's Stop: members stop running and drop what they hold; the epoch
      and the grants are kept, so a resumed workbench's tags still verify. -/
  | pause (caller : Pid) (b : WbId)
  | resume (caller : Pid) (b : WbId)
  /-- `MkWorkbenchSeal` by `p`: tag `t` minted under `p`'s workbench and its
      current epoch. -/
  | sealTag (p : Pid) (t : Nat)
  /-- `p` opens a socket or a broker handle. -/
  | openSocket (p : Pid) (sock : Nat)
  | openHandle (p : Pid) (h : Nat)
  /-- `MkLocalSign` over an image whose bytes came from `o`. -/
  | localSign (signer : Pid) (o : Origin)
  | teardown (p : Pid)

/-- Strike every member of `b` from running and close what it holds. -/
def WState.stop (s : WState) (b : WbId) : WState :=
  { s with
    runnable := fun p => if s.wbOf p = some b then false else s.runnable p
    sockets := fun p => if s.wbOf p = some b then [] else s.sockets p
    brokerHandles := fun p => if s.wbOf p = some b then [] else s.brokerHandles p }

inductive WStep : WState → WOp → WState → Prop
  | boot {s : WState} {child : Pid} {r : Role} {req : Caps} :
      s.caps child = none → r ≠ .appLinuxWorkbench →
      WStep s (.boot child r req)
        { s with
          requested := upd s.requested child req
          caps := upd s.caps child (some (roleWord r req))
          wbOf := upd s.wbOf child none
          role := upd s.role child r
          kind := upd s.kind child .native
          admission := upd s.admission child none
          runnable := upd s.runnable child true
          sockets := upd s.sockets child []
          brokerHandles := upd s.brokerHandles child [] }
  /-- `by_shell` is not the caller's word: it is whether the parent's role,
      fixed at the parent's own spawn, is the shell's. -/
  | spawn {s : WState} {parent child : Pid} {behalf : Option Pid} {r : Role} {k : Kind}
      {req : Caps} {launch : Option WbId} {lbl : Option WbId} :
      s.alive parent → s.caps child = none → s.runnable parent = true →
      rolePermitted (s.role parent) r = true →
      spawnLabel (s.wbOf parent) (behalf.bind s.wbOf) launch (s.role parent == .shell) =
        some lbl →
      (r = .appLinuxWorkbench → lbl.isSome = true) →
      (∀ b, lbl = some b → s.revoked b = false) →
      WStep s (.spawn parent child behalf r k req launch)
        { s with
          requested := upd s.requested child req
          caps := upd s.caps child (some (spawnWord s lbl r req))
          wbOf := upd s.wbOf child lbl
          role := upd s.role child r
          kind := upd s.kind child k
          admission := upd s.admission child none
          runnable := upd s.runnable child true
          sockets := upd s.sockets child []
          brokerHandles := upd s.brokerHandles child [] }
  /-- A thread shares its group leader's label, word, role and kind. -/
  | thread {s : WState} {leader child : Pid} {c : Caps} :
      s.caps leader = some c → s.runnable leader = true → s.caps child = none →
      WStep s (.thread leader child)
        { s with
          requested := upd s.requested child (s.requested leader)
          caps := upd s.caps child (some c)
          wbOf := upd s.wbOf child (s.wbOf leader)
          role := upd s.role child (s.role leader)
          kind := upd s.kind child (s.kind leader)
          admission := upd s.admission child none
          runnable := upd s.runnable child true
          sockets := upd s.sockets child []
          brokerHandles := upd s.brokerHandles child [] }
  /-- The kernel send path: a member's message goes only where `may_send`
      allows, and nothing is delivered to a member of a revoked workbench.
      A paused member's mail queues for its resume; that is intended. -/
  | send {s : WState} {p q : Pid} :
      s.alive p → s.runnable p = true → s.alive q →
      maySend (s.wbOf p) (s.wbOf q) q s.allow = true →
      (∀ b, s.wbOf q = some b → s.revoked b = false) →
      WStep s (.send p q) { s with sent := (p, q) :: s.sent }
  | allowEndpoint {s : WState} {q : Pid} {b : WbId} {ep : Pid} :
      s.alive q → s.runnable q = true → s.role q = .shell → s.revoked b = false →
      (∀ b', s.wbOf ep = some b' → s.revoked b' = false) →
      WStep s (.allowEndpoint q b ep) { s with allow := upd s.allow b (ep :: s.allow b) }
  /-- A production admission is open to any live process, members included:
      a workbench runs the Alpine tools the install role tagged, and that is
      intended. A workbench admission is open only to a foreign guest carrying
      that label, in a live workbench. -/
  | execProd {s : WState} {p : Pid} :
      s.alive p → s.runnable p = true →
      WStep s (.exec p .prod) { s with admission := upd s.admission p (some .prod) }
  | execWb {s : WState} {p : Pid} {b : WbId} :
      s.alive p → s.runnable p = true → s.kind p = .foreignGuest → s.wbOf p = some b →
      s.revoked b = false →
      WStep s (.exec p (.workbench b)) { s with admission := upd s.admission p (some (.workbench b)) }
  /-- Grants change only from the shell, carry only grantable bits, and recut
      every member at once. -/
  | grant {s : WState} {q : Pid} {b : WbId} {g : Caps} :
      s.alive q → s.runnable q = true → s.role q = .shell →
      Within g grantable → s.revoked b = false →
      WStep s (.grant q b g)
        { s with
          grants := upd s.grants b g
          caps := fun p => if s.wbOf p = some b
            then (s.caps p).map
              (fun _ => memberCaps (roleWord (s.role p) (s.requested p)) wbCeiling g)
            else s.caps p }
  /-- Revoke clears the workbench's own allowlist and strikes its members from
      every other workbench's list. -/
  | revoke {s : WState} {q : Pid} {b : WbId} :
      s.alive q → s.runnable q = true → s.role q = .shell →
      WStep s (.revoke q b)
        { s.stop b with
          revoked := upd s.revoked b true
          epoch := upd s.epoch b (s.epoch b + 1)
          grants := upd s.grants b 0
          allow := fun b' => if b' = b then []
            else (s.allow b').filter (fun ep => s.wbOf ep != some b) }
  | pause {s : WState} {q : Pid} {b : WbId} :
      s.alive q → s.runnable q = true → s.role q = .shell →
      WStep s (.pause q b) (s.stop b)
  | resume {s : WState} {q : Pid} {b : WbId} :
      s.alive q → s.runnable q = true → s.role q = .shell → s.revoked b = false →
      WStep s (.resume q b)
        { s with runnable := fun p =>
            if s.wbOf p = some b ∧ s.caps p ≠ none then true else s.runnable p }
  | sealTag {s : WState} {p : Pid} {t : Nat} {b : WbId} :
      s.alive p → s.runnable p = true → s.role p = .appLinuxWorkbench →
      s.wbOf p = some b → s.revoked b = false →
      WStep s (.sealTag p t)
        { s with tagWb := upd s.tagWb t (some b), tagEpoch := upd s.tagEpoch t (s.epoch b) }
  | openSocket {s : WState} {p : Pid} {k : Nat} :
      s.alive p → s.runnable p = true →
      WStep s (.openSocket p k) { s with sockets := upd s.sockets p (k :: s.sockets p) }
  | openHandle {s : WState} {p : Pid} {h : Nat} :
      s.alive p → s.runnable p = true →
      WStep s (.openHandle p h)
        { s with brokerHandles := upd s.brokerHandles p (h :: s.brokerHandles p) }
  /-- The install role reads only what it fetched from the pinned mirror or
      the market. This is the code property I-K4 asks the install path to
      keep; the model records it as the step's precondition, so the theorem
      below is only as strong as the test that pins the install path. -/
  | localSign {s : WState} {q : Pid} {o : Origin} :
      o = .mirror ∨ o = .market →
      WStep s (.localSign q o) s
  | teardown {s : WState} {p : Pid} :
      WStep s (.teardown p)
        { s with caps := upd s.caps p none, runnable := upd s.runnable p false,
                 sockets := upd s.sockets p [], brokerHandles := upd s.brokerHandles p [] }

inductive WReachable : WState → Prop
  | init : WReachable WState.init
  | step {s s' : WState} {e : WOp} : WReachable s → WStep s e s' → WReachable s'

/-! ### The pure functions -/

/-- `Within (member_caps r c g) (c ||| g)`. -/
theorem memberCaps_within (r c g : Caps) : Within (memberCaps r c g) (c ||| g) :=
  within_and_right r (c ||| g)

/-- A labelled parent's child carries the same label, whatever it asks. -/
theorem childLabel_inherits (b : WbId) (launch : Option WbId) (byShell : Bool) :
    childLabel (some b) launch byShell = some b := rfl

/-- Only the shell places an unlabelled child into a workbench. -/
theorem childLabel_needs_shell (launch : Option WbId) :
    childLabel none launch false = none := rfl

/-- I-V1, the decision. -/
theorem needsMark_iff (o : Option WbId) : needsMark o = true ↔ o.isSome = true := Iff.rfl

theorem grantable_no_workbench : has grantable capWorkbench = false := by decide

theorem wbRoleCaps_has_workbench : has wbRoleCaps capWorkbench = true := by decide

/-! ### The invariant -/

/-- Everything the workbench theorems need, held at every reachable state. -/
structure Inv (s : WState) : Prop where
  /-- I-L2: a member's word lies under the ceiling and its grants. -/
  ceiling : ∀ p b c, s.wbOf p = some b → s.caps p = some c →
    Within c (wbCeiling ||| s.grants b)
  /-- Grants carry only grantable bits. -/
  grants : ∀ b, Within (s.grants b) grantable
  /-- I-E4 (state): the workbench bit only in the workbench role. -/
  wbBit : ∀ p c, s.caps p = some c → has c capWorkbench = true →
    s.role p = .appLinuxWorkbench
  /-- The workbench personality is always a member of some workbench. -/
  wbRoleLabelled : ∀ p, s.alive p → s.role p = .appLinuxWorkbench → (s.wbOf p).isSome = true
  /-- I-E1: a workbench admission only in a foreign guest carrying its label. -/
  admitted : ∀ p b, s.admission p = some (.workbench b) →
    s.kind p = .foreignGuest ∧ s.wbOf p = some b
  /-- I-I1: a revoked workbench has nothing running and nothing held. -/
  revoked : ∀ b p, s.revoked b = true → s.wbOf p = some b →
    s.runnable p = false ∧ s.sockets p = [] ∧ s.brokerHandles p = []

theorem has_roleWord_ne (r : Role) (hr : r ≠ .appLinuxWorkbench) (req : Caps) :
    has (roleWord r req) capWorkbench = false := by
  cases r with
  | appLinuxWorkbench => exact absurd rfl hr
  | shell => simp only [roleWord]; rw [has_excess, has_bit]; simp
  | other => simp only [roleWord]; rw [has_excess, has_bit]; simp

theorem has_memberCaps (r c g : Caps) (i : Nat) :
    has (memberCaps r c g) i = (has r i && (has c i || has g i)) := by
  unfold memberCaps
  rw [has_and, has_or]

theorem spawnWord_wb_bit (s : WState) (lbl : Option WbId) (r : Role) (req : Caps)
    (h : has (spawnWord s lbl r req) capWorkbench = true) : r = .appLinuxWorkbench := by
  by_cases hr : r = .appLinuxWorkbench
  · exact hr
  · exfalso
    cases lbl with
    | none =>
        simp only [spawnWord] at h
        rw [has_roleWord_ne r hr] at h
        exact Bool.false_ne_true h
    | some b =>
        simp only [spawnWord] at h
        rw [has_memberCaps, has_roleWord_ne r hr] at h
        simp at h

theorem memberCaps_roleWord_wb (r : Role) (req c g : Caps)
    (h : has (memberCaps (roleWord r req) c g) capWorkbench = true) : r = .appLinuxWorkbench := by
  by_cases hr : r = .appLinuxWorkbench
  · exact hr
  · exfalso
    rw [has_memberCaps, has_roleWord_ne r hr] at h
    simp at h

theorem inv_init : Inv WState.init where
  ceiling := by intro p b c h; simp [WState.init] at h
  grants := by intro b; exact within_zero _
  wbBit := by intro p c h; simp [WState.init] at h
  wbRoleLabelled := by intro p h; exact absurd rfl h
  admitted := by intro p b h; simp [WState.init] at h
  revoked := by intro b p h; simp [WState.init] at h

theorem inv_step {s s' : WState} {e : WOp} (hi : Inv s) (hs : WStep s e s') : Inv s' := by
  cases hs with
  | @boot child r req hfree hr =>
      refine ⟨?_, hi.grants, ?_, ?_, ?_, ?_⟩
      · intro p b c hl hc
        by_cases hp : p = child
        · subst hp; simp at hl
        · simp only [upd_other _ _ hp] at hl hc
          exact hi.ceiling p b c hl hc
      · intro p c hc hb
        by_cases hp : p = child
        · subst hp
          simp only [upd_same, Option.some.injEq] at hc
          subst hc
          rw [has_roleWord_ne r hr] at hb
          exact absurd hb (by decide)
        · simp only [upd_other _ _ hp] at hc ⊢
          exact hi.wbBit p c hc hb
      · intro p hal hrole
        by_cases hp : p = child
        · subst hp; simp only [upd_same] at hrole; exact absurd hrole hr
        · have hal' : s.alive p := by
            intro h; apply hal; show upd s.caps child _ p = none; rw [upd_other _ _ hp]; exact h
          simp only [upd_other _ _ hp] at hrole ⊢
          exact hi.wbRoleLabelled p hal' hrole
      · intro p b ha
        by_cases hp : p = child
        · subst hp; simp at ha
        · simp only [upd_other _ _ hp] at ha ⊢
          exact hi.admitted p b ha
      · intro b p hrv hl
        by_cases hp : p = child
        · subst hp; simp at hl
        · simp only [upd_other _ _ hp] at hl ⊢
          exact hi.revoked b p hrv hl
  | @spawn parent child behalf r k req launch lbl hpal hfree hrun hperm hlbl hwbl hlive =>
      refine ⟨?_, hi.grants, ?_, ?_, ?_, ?_⟩
      · intro p b c hl hc
        by_cases hp : p = child
        · subst hp
          simp only [upd_same] at hl hc
          cases hc
          simp only [spawnWord, hl]
          exact memberCaps_within _ _ _
        · simp only [upd_other _ _ hp] at hl hc
          exact hi.ceiling p b c hl hc
      · intro p c hc hb
        by_cases hp : p = child
        · subst hp
          simp only [upd_same] at hc ⊢
          cases hc
          exact spawnWord_wb_bit s _ r req hb
        · simp only [upd_other _ _ hp] at hc ⊢
          exact hi.wbBit p c hc hb
      · intro p hal hrole
        by_cases hp : p = child
        · subst hp
          simp only [upd_same] at hrole ⊢
          exact hwbl hrole
        · have hal' : s.alive p := by
            intro h; apply hal; show upd s.caps child _ p = none; rw [upd_other _ _ hp]; exact h
          simp only [upd_other _ _ hp] at hrole ⊢
          exact hi.wbRoleLabelled p hal' hrole
      · intro p b ha
        by_cases hp : p = child
        · subst hp; simp at ha
        · simp only [upd_other _ _ hp] at ha ⊢
          exact hi.admitted p b ha
      · intro b p hrv hl
        by_cases hp : p = child
        · subst hp
          simp only [upd_same] at hl
          have := hlive b hl
          rw [this] at hrv
          exact absurd hrv (by decide)
        · simp only [upd_other _ _ hp] at hl ⊢
          exact hi.revoked b p hrv hl
  | @thread leader child c hc hrun hfree =>
      refine ⟨?_, hi.grants, ?_, ?_, ?_, ?_⟩
      · intro p b c' hl hc'
        by_cases hp : p = child
        · subst hp
          simp only [upd_same, Option.some.injEq] at hl hc'
          subst hc'
          exact hi.ceiling leader b c hl hc
        · simp only [upd_other _ _ hp] at hl hc'
          exact hi.ceiling p b c' hl hc'
      · intro p c' hc' hb
        by_cases hp : p = child
        · subst hp
          simp only [upd_same, Option.some.injEq] at hc' ⊢
          subst hc'
          exact hi.wbBit leader c hc hb
        · simp only [upd_other _ _ hp] at hc' ⊢
          exact hi.wbBit p c' hc' hb
      · intro p hal hrole
        by_cases hp : p = child
        · subst hp
          simp only [upd_same] at hrole ⊢
          exact hi.wbRoleLabelled leader (by intro h; rw [hc] at h; cases h) hrole
        · have hal' : s.alive p := by
            intro h; apply hal; show upd s.caps child _ p = none; rw [upd_other _ _ hp]; exact h
          simp only [upd_other _ _ hp] at hrole ⊢
          exact hi.wbRoleLabelled p hal' hrole
      · intro p b ha
        by_cases hp : p = child
        · subst hp; simp at ha
        · simp only [upd_other _ _ hp] at ha ⊢
          exact hi.admitted p b ha
      · intro b p hrv hl
        by_cases hp : p = child
        · subst hp
          simp only [upd_same] at hl
          have := (hi.revoked b leader hrv hl).1
          rw [this] at hrun; exact absurd hrun (by decide)
        · simp only [upd_other _ _ hp] at hl ⊢
          exact hi.revoked b p hrv hl
  | send _ _ _ _ _ => exact ⟨hi.ceiling, hi.grants, hi.wbBit, hi.wbRoleLabelled, hi.admitted, hi.revoked⟩
  | allowEndpoint _ _ _ _ _ =>
      exact ⟨hi.ceiling, hi.grants, hi.wbBit, hi.wbRoleLabelled, hi.admitted, hi.revoked⟩
  | @execProd p halive hrun =>
      refine ⟨hi.ceiling, hi.grants, hi.wbBit, hi.wbRoleLabelled, ?_, hi.revoked⟩
      intro q b ha
      by_cases hq : q = p
      · subst hq; simp at ha
      · simp only [upd_other _ _ hq] at ha
        exact hi.admitted q b ha
  | @execWb p b halive hrun hk hl hrv =>
      refine ⟨hi.ceiling, hi.grants, hi.wbBit, hi.wbRoleLabelled, ?_, hi.revoked⟩
      intro q b' ha
      by_cases hq : q = p
      · subst hq
        simp only [upd_same, Option.some.injEq, Admit.workbench.injEq] at ha
        subst ha
        exact ⟨hk, hl⟩
      · simp only [upd_other _ _ hq] at ha
        exact hi.admitted q b' ha
  | @grant q b g hqal hqrun hqshell hg hrv =>
      refine ⟨?_, ?_, ?_, ?_, hi.admitted, hi.revoked⟩
      · intro p b' c hl hc
        have hl' : s.wbOf p = some b' := hl
        have hc' : (if s.wbOf p = some b then (s.caps p).map
            (fun _ => memberCaps (roleWord (s.role p) (s.requested p)) wbCeiling g)
            else s.caps p) = some c := hc
        show Within c (wbCeiling ||| upd s.grants b g b')
        by_cases hb : b' = b
        · subst hb
          have hc := hc'
          rw [if_pos hl'] at hc
          rw [option_map_eq_some] at hc
          obtain ⟨c0, _, hc0⟩ := hc
          subst hc0
          rw [upd_same]
          exact memberCaps_within _ _ _
        · have hne : ¬ s.wbOf p = some b := by
            rw [hl']; intro h; exact hb (Option.some.inj h)
          have hc := hc'
          rw [if_neg hne] at hc
          rw [upd_other _ _ hb]
          exact hi.ceiling p b' c hl' hc
      · intro b'
        by_cases hb : b' = b
        · subst hb; simp only [upd_same]; exact hg
        · simp only [upd_other _ _ hb]; exact hi.grants b'
      · intro p c hc hbit
        simp only at hc
        split at hc
        · rw [option_map_eq_some] at hc
          obtain ⟨_, _, hceq⟩ := hc
          subst hceq
          exact memberCaps_roleWord_wb _ _ _ _ hbit
        · exact hi.wbBit p c hc hbit
      · intro p hal hrole
        have hal' : s.alive p := by
          intro h; apply hal
          show (if s.wbOf p = some b then (s.caps p).map
            (fun _ => memberCaps (roleWord (s.role p) (s.requested p)) wbCeiling g)
            else s.caps p) = none
          split <;> simp [h]
        exact hi.wbRoleLabelled p hal' hrole
  | @revoke q b _ _ _ =>
      refine ⟨?_, ?_, hi.wbBit, hi.wbRoleLabelled, hi.admitted, ?_⟩
      · intro p b' c hl hc
        by_cases hb : b' = b
        · subst hb
          simp only [upd_same]
          simp only [WState.stop] at hc
          have := hi.ceiling p b' c hl hc
          exact within_trans this (by
            have hz : Within (s.grants b') 0 := within_trans (hi.grants b') (within_refl 0)
            exact within_or (within_or_left _ _) (within_trans hz (within_zero _)))
        · simp only [upd_other _ _ hb]
          exact hi.ceiling p b' c hl hc
      · intro b'
        by_cases hb : b' = b
        · subst hb; simp only [upd_same]; exact within_refl 0
        · simp only [upd_other _ _ hb]; exact hi.grants b'
      · intro b' p hrv hl
        simp only [WState.stop] at hl ⊢
        by_cases hb : b' = b
        · subst hb
          simp [hl]
        · simp only [upd_other _ _ hb] at hrv
          have := hi.revoked b' p hrv hl
          by_cases hpb : s.wbOf p = some b
          · simp [hpb]
          · simp [hpb, this]
  | @pause q b _ _ _ =>
      refine ⟨hi.ceiling, hi.grants, hi.wbBit, hi.wbRoleLabelled, hi.admitted, ?_⟩
      intro b' p hrv hl
      simp only [WState.stop] at hl hrv ⊢
      have := hi.revoked b' p hrv hl
      by_cases hpb : s.wbOf p = some b
      · simp [hpb]
      · simp [hpb, this]
  | @resume q b _ _ _ hnr =>
      refine ⟨hi.ceiling, hi.grants, hi.wbBit, hi.wbRoleLabelled, hi.admitted, ?_⟩
      intro b' p hrv hl
      have := hi.revoked b' p hrv hl
      have hpb : ¬ (s.wbOf p = some b ∧ s.caps p ≠ none) := by
        intro ⟨h1, _⟩
        rw [hl] at h1
        cases h1
        rw [hnr] at hrv
        exact absurd hrv (by decide)
      simp only [hpb, if_false]
      exact this
  | sealTag _ _ _ _ _ =>
      exact ⟨hi.ceiling, hi.grants, hi.wbBit, hi.wbRoleLabelled, hi.admitted, hi.revoked⟩
  | @openSocket p k halive hrun =>
      refine ⟨hi.ceiling, hi.grants, hi.wbBit, hi.wbRoleLabelled, hi.admitted, ?_⟩
      intro b q hrv hl
      by_cases hq : q = p
      · subst hq
        have := (hi.revoked b q hrv hl).1
        rw [this] at hrun; exact absurd hrun (by decide)
      · simp only [upd_other _ _ hq]
        exact hi.revoked b q hrv hl
  | @openHandle p h halive hrun =>
      refine ⟨hi.ceiling, hi.grants, hi.wbBit, hi.wbRoleLabelled, hi.admitted, ?_⟩
      intro b q hrv hl
      by_cases hq : q = p
      · subst hq
        have := (hi.revoked b q hrv hl).1
        rw [this] at hrun; exact absurd hrun (by decide)
      · simp only [upd_other _ _ hq]
        exact hi.revoked b q hrv hl
  | localSign _ => exact hi
  | @teardown p =>
      refine ⟨?_, hi.grants, ?_, ?_, hi.admitted, ?_⟩
      · intro q b c hl hc
        by_cases hq : q = p
        · subst hq; simp at hc
        · simp only [upd_other _ _ hq] at hc
          exact hi.ceiling q b c hl hc
      · intro q c hc hb
        by_cases hq : q = p
        · subst hq; simp at hc
        · simp only [upd_other _ _ hq] at hc
          exact hi.wbBit q c hc hb
      · intro q hal hrole
        by_cases hq : q = p
        · subst hq; exact absurd (by show upd s.caps q none q = none; simp) hal
        · have hal' : s.alive q := by
            intro h; apply hal; show upd s.caps p none q = none; rw [upd_other _ _ hq]; exact h
          exact hi.wbRoleLabelled q hal' hrole
      · intro b q hrv hl
        by_cases hq : q = p
        · subst hq; simp
        · simp only [upd_other _ _ hq]
          exact hi.revoked b q hrv hl

theorem inv_reachable {s : WState} (h : WReachable s) : Inv s := by
  induction h with
  | init => exact inv_init
  | step _ hs ih => exact inv_step ih hs

/-! ### The statements, as the design names them -/

/-- I-L2. -/
theorem member_within_ceiling {s : WState} (h : WReachable s) {p : Pid} {b : WbId} {c : Caps}
    (hl : s.wbOf p = some b) (hc : s.caps p = some c) : Within c (wbCeiling ||| s.grants b) :=
  (inv_reachable h).ceiling p b c hl hc

/-- I-E4, state half. -/
theorem workbench_bit_only_in_role {s : WState} (h : WReachable s) {p : Pid} {c : Caps}
    (hc : s.caps p = some c) (hb : has c capWorkbench = true) :
    s.role p = .appLinuxWorkbench :=
  (inv_reachable h).wbBit p c hc hb

/-- The workbench personality never runs outside a workbench. -/
theorem workbench_role_is_member {s : WState} (h : WReachable s) {p : Pid}
    (hal : s.alive p) (hr : s.role p = .appLinuxWorkbench) : (s.wbOf p).isSome = true :=
  (inv_reachable h).wbRoleLabelled p hal hr

/-- I-E1. -/
theorem workbench_admit_only_in_guest {s : WState} (h : WReachable s) {p : Pid} {b : WbId}
    (ha : s.admission p = some (.workbench b)) :
    s.kind p = .foreignGuest ∧ s.wbOf p = some b :=
  (inv_reachable h).admitted p b ha

/-- I-I1. -/
theorem revoked_holds_nothing {s : WState} (h : WReachable s) {b : WbId} {p : Pid}
    (hrv : s.revoked b = true) (hl : s.wbOf p = some b) :
    s.runnable p = false ∧ s.sockets p = [] ∧ s.brokerHandles p = [] :=
  (inv_reachable h).revoked b p hrv hl

/-- I-L1: a live process's label never changes. -/
theorem label_never_shed {s s' : WState} {e : WOp} (hs : WStep s e s') {p : Pid}
    (halive : s.alive p) : s'.wbOf p = s.wbOf p := by
  cases hs with
  | @boot child _ _ hfree _ =>
      have hp : p ≠ child := by intro h; subst h; exact halive hfree
      simp only [upd_other _ _ hp]
  | @spawn parent child _ _ _ _ _ _ _ hfree _ _ _ _ _ =>
      have hp : p ≠ child := by intro h; subst h; exact halive hfree
      simp only [upd_other _ _ hp]
  | @thread leader child _ _ _ hfree =>
      have hp : p ≠ child := by intro h; subst h; exact halive hfree
      simp only [upd_other _ _ hp]
  | send _ _ _ _ _ => rfl
  | allowEndpoint _ _ _ _ _ => rfl
  | execProd _ _ => rfl
  | execWb _ _ _ _ _ => rfl
  | grant _ _ _ _ _ => rfl
  | revoke _ _ _ => rfl
  | pause _ _ _ => rfl
  | resume _ _ _ _ => rfl
  | sealTag _ _ _ _ _ => rfl
  | openSocket _ _ => rfl
  | openHandle _ _ => rfl
  | localSign _ => rfl
  | teardown => rfl

/-- I-L1, the inheritance rule as a step lemma tied to `spawn_label`: the
    child carries the union of its caller's and beneficiary's labels, with
    `by_shell` read from the caller's role. -/
theorem spawn_label {s s' : WState} {parent child : Pid} {behalf : Option Pid} {r : Role}
    {k : Kind} {req : Caps} {launch : Option WbId}
    (hs : WStep s (.spawn parent child behalf r k req launch) s') :
    spawnLabel (s.wbOf parent) (behalf.bind s.wbOf) launch (s.role parent == .shell) =
      some (s'.wbOf child) := by
  cases hs with
  | spawn _ _ _ _ hl _ _ => simp only [upd_same]; exact hl

theorem spawnLabel_member {x y launch : Option WbId} {sh : Bool} {l : Option WbId}
    (hb : x.isSome = true ∨ y.isSome = true) (h : spawnLabel x y launch sh = some l) :
    l.isSome = true := by
  cases x with
  | none =>
      cases y with
      | none => simp at hb
      | some c => simp only [spawnLabel, unionLabel, Option.some.injEq] at h; subst h; rfl
  | some a =>
      cases y with
      | none => simp only [spawnLabel, unionLabel, Option.some.injEq] at h; subst h; rfl
      | some c =>
          unfold spawnLabel unionLabel at h
          by_cases hac : a = c
          · simp only [hac, if_true, Option.some.injEq] at h; subst h; rfl
          · simp [hac] at h

/-- A labelled caller or beneficiary always yields a labelled child: a member
    asking a broker gets a member child, and a member broker spawning for
    anyone gets a member child. -/
theorem spawn_keeps_member {s s' : WState} {parent child : Pid} {behalf : Option Pid}
    {r : Role} {k : Kind} {req : Caps} {launch : Option WbId}
    (hs : WStep s (.spawn parent child behalf r k req launch) s')
    (hb : (s.wbOf parent).isSome = true ∨ (behalf.bind s.wbOf).isSome = true) :
    (s'.wbOf child).isSome = true :=
  spawnLabel_member hb (spawn_label hs)

/-- Only the shell places an unlabelled process into a workbench: a spawn by
    any other unlabelled caller, for an unlabelled beneficiary, yields an
    unlabelled child, whatever it asks. -/
theorem launch_needs_shell {s s' : WState} {parent child : Pid} {behalf : Option Pid}
    {r : Role} {k : Kind} {req : Caps} {launch : Option WbId}
    (hs : WStep s (.spawn parent child behalf r k req launch) s')
    (hnl : s.wbOf parent = none) (hnb : behalf.bind s.wbOf = none)
    (hns : s.role parent ≠ .shell) : s'.wbOf child = none := by
  have h := spawn_label hs
  rw [hnl, hnb] at h
  have : (s.role parent == .shell) = false := by
    cases hr : s.role parent <;> simp_all
  rw [this] at h
  simp [spawnLabel, unionLabel, childLabel] at h
  exact h.symm

/-- I-L3: the kernel's own spawns (boot, init, init's restarts) are never
    members. -/
theorem boot_unlabelled {s s' : WState} {child : Pid} {r : Role} {req : Caps}
    (hs : WStep s (.boot child r req) s') : s'.wbOf child = none := by
  cases hs; simp only [upd_same]

/-- I-P1: a member's message reaches only its own workbench or an endpoint
    the shell allowed. -/
theorem member_send_confined {s s' : WState} {p q : Pid} (hs : WStep s (.send p q) s')
    {b : WbId} (hb : s.wbOf p = some b) :
    s.wbOf q = some b ∨ q ∈ s.allow b := by
  cases hs with
  | send _ _ _ hm _ =>
      simp only [maySend, hb, Bool.or_eq_true, beq_iff_eq, List.contains_iff_mem] at hm
      exact hm

/-- A revoked workbench's members receive nothing. -/
theorem revoked_receives_nothing {s s' : WState} {p q : Pid} (hs : WStep s (.send p q) s')
    {b : WbId} (hq : s.wbOf q = some b) : s.revoked b = false := by
  cases hs with
  | send _ _ _ _ hr => exact hr b hq

/-- Allowlists change only by the shell, or by revocation. -/
theorem allow_change_only_by_shell {s s' : WState} {e : WOp} (hs : WStep s e s') {b : WbId}
    (hch : s'.allow b ≠ s.allow b) :
    (∃ q ep, e = .allowEndpoint q b ep ∧ s.role q = .shell) ∨
      (∃ q b', e = .revoke q b' ∧ s.role q = .shell) := by
  cases hs with
  | @allowEndpoint q b' ep _ _ hsh _ _ =>
      by_cases hb : b = b'
      · subst hb; exact Or.inl ⟨q, ep, rfl, hsh⟩
      · exact absurd (by simp only [upd_other _ _ hb]) hch
  | @revoke q b' _ _ hsh => exact Or.inr ⟨q, b', rfl, hsh⟩
  | boot _ _ => exact absurd rfl hch
  | spawn _ _ _ _ _ _ _ => exact absurd rfl hch
  | thread _ _ _ => exact absurd rfl hch
  | send _ _ _ _ _ => exact absurd rfl hch
  | grant _ _ _ _ _ => exact absurd rfl hch
  | pause _ _ _ => exact absurd rfl hch
  | resume _ _ _ _ => exact absurd rfl hch
  | sealTag _ _ _ _ _ => exact absurd rfl hch
  | execProd _ _ => exact absurd rfl hch
  | execWb _ _ _ _ _ => exact absurd rfl hch
  | openSocket _ _ => exact absurd rfl hch
  | openHandle _ _ => exact absurd rfl hch
  | localSign _ => exact absurd rfl hch
  | teardown => exact absurd rfl hch

/-- I-C1, as a frame property: a workbench's grants change only by the
    shell's grant or by revocation. -/
theorem grants_change_only_by_shell {s s' : WState} {e : WOp} (hs : WStep s e s') {b : WbId}
    (hch : s'.grants b ≠ s.grants b) :
    (∃ q g, e = .grant q b g ∧ s.role q = .shell) ∨
      (∃ q, e = .revoke q b ∧ s.role q = .shell) := by
  cases hs with
  | @grant q b' g _ _ hsh _ _ =>
      by_cases hb : b = b'
      · subst hb; exact Or.inl ⟨q, g, rfl, hsh⟩
      · exact absurd (by simp only [upd_other _ _ hb]) hch
  | @revoke q b' _ _ hsh =>
      by_cases hb : b = b'
      · subst hb; exact Or.inr ⟨q, rfl, hsh⟩
      · exact absurd (by simp only [upd_other _ _ hb]) hch
  | boot _ _ => exact absurd rfl hch
  | spawn _ _ _ _ _ _ _ => exact absurd rfl hch
  | thread _ _ _ => exact absurd rfl hch
  | send _ _ _ _ _ => exact absurd rfl hch
  | allowEndpoint _ _ _ _ _ => exact absurd rfl hch
  | pause _ _ _ => exact absurd rfl hch
  | resume _ _ _ _ => exact absurd rfl hch
  | sealTag _ _ _ _ _ => exact absurd rfl hch
  | execProd _ _ => exact absurd rfl hch
  | execWb _ _ _ _ _ => exact absurd rfl hch
  | openSocket _ _ => exact absurd rfl hch
  | openHandle _ _ => exact absurd rfl hch
  | localSign _ => exact absurd rfl hch
  | teardown => exact absurd rfl hch

/-- I-K4 is an ASSUMPTION, not a theorem: this restates the `localSign`
    step's precondition, which stands for the install path reading only what
    it fetched from the mirror or market. Its force is the install-path test
    that pins it, listed beside I-K3 on the scoreboard. -/
theorem localSign_origin_assumed {s s' : WState} {q : Pid} {o : Origin}
    (hs : WStep s (.localSign q o) s') : o = .mirror ∨ o = .market := by
  cases hs with
  | localSign h => exact h

/-- Revocation and the key epoch change only by the shell's revoke. -/
theorem revoked_changes_only_by_shell {s s' : WState} {e : WOp} (hs : WStep s e s')
    {b : WbId} (hch : s'.revoked b ≠ s.revoked b ∨ s'.epoch b ≠ s.epoch b) :
    ∃ q, e = .revoke q b ∧ s.role q = .shell := by
  cases hs with
  | @revoke q b' _ _ hsh =>
      by_cases hb : b = b'
      · subst hb; exact ⟨q, rfl, hsh⟩
      · exfalso
        rcases hch with h | h
        · exact h (by simp only [WState.stop, upd_other _ _ hb])
        · exact h (by simp only [WState.stop, upd_other _ _ hb])
  | boot _ _ | spawn _ _ _ _ _ _ _ | thread _ _ _ | send _ _ _ _ _ | allowEndpoint _ _ _ _ _
  | grant _ _ _ _ _ | resume _ _ _ _ | sealTag _ _ _ _ _ | execProd _ _ | execWb _ _ _ _ _
  | openSocket _ _ | openHandle _ _ | localSign _ | teardown =>
      exfalso; rcases hch with h | h <;> exact h rfl
  | pause _ _ _ =>
      exfalso; rcases hch with h | h <;> exact h (by simp [WState.stop])

/-- A grant sets every live member's word to exactly the re-cut of what it
    asked for: a wider grant restores what a narrower one removed. -/
theorem grant_restores {s s' : WState} {q : Pid} {b : WbId} {g : Caps}
    (hs : WStep s (.grant q b g) s') {p : Pid} {c : Caps} (hl : s.wbOf p = some b)
    (hc : s.caps p = some c) :
    s'.caps p = some (memberCaps (roleWord (s.role p) (s.requested p)) wbCeiling g) := by
  cases hs
  show (if s.wbOf p = some b then (s.caps p).map
      (fun _ => memberCaps (roleWord (s.role p) (s.requested p)) wbCeiling g)
      else s.caps p) = _
  rw [if_pos hl, hc]
  rfl

/-- Pause and resume keep the key epoch, so a resumed workbench's tags still
    verify. -/
theorem pause_keeps_epoch {s s' : WState} {q : Pid} {b : WbId}
    (hs : WStep s (.pause q b) s') : s'.epoch = s.epoch ∧ s'.revoked = s.revoked := by
  cases hs; exact ⟨rfl, rfl⟩

theorem resume_keeps_epoch {s s' : WState} {q : Pid} {b : WbId}
    (hs : WStep s (.resume q b) s') : s'.epoch = s.epoch ∧ s'.revoked = s.revoked := by
  cases hs; exact ⟨rfl, rfl⟩

theorem pause_resume_keeps_tags {s s1 s2 : WState} {q q' : Pid} {b : WbId} {t : Nat}
    (h1 : WStep s (.pause q b) s1) (h2 : WStep s1 (.resume q' b) s2)
    (hv : s.tagValid b t) : s2.tagValid b t := by
  cases h1; cases h2; exact hv

/-- After a revoke, no tag is valid for that workbench, whatever epoch it
    carries. -/
theorem revoke_kills_tags {s s' : WState} {q : Pid} {b : WbId}
    (hs : WStep s (.revoke q b) s') (t : Nat) : ¬ s'.tagValid b t := by
  cases hs
  intro ⟨hrv, _, _⟩
  simp [WState.stop] at hrv

/-- A tag minted before a revoke carries an epoch the workbench no longer
    has. -/
theorem revoke_retires_epoch {s s' : WState} {q : Pid} {b : WbId}
    (hs : WStep s (.revoke q b) s') : s'.epoch b ≠ s.epoch b := by
  cases hs; simp [WState.stop]

/-- Revoke strikes the revoked workbench's members from every allowlist. -/
theorem revoke_strikes_allow {s s' : WState} {q : Pid} {b : WbId}
    (hs : WStep s (.revoke q b) s') (b' : WbId) (ep : Pid) (hin : ep ∈ s'.allow b') :
    s.wbOf ep ≠ some b := by
  cases hs
  simp only [WState.stop] at hin
  by_cases hb : b' = b
  · simp [hb] at hin
  · simp only [hb, if_false, List.mem_filter, bne_iff_ne, ne_eq, decide_eq_true_eq] at hin
    exact hin.2

/-- An exec, into any image, keeps the label: exec changes what runs, never
    who it runs as. -/
theorem exec_keeps_label {s s' : WState} {p : Pid} {a : Admit}
    (hs : WStep s (.exec p a) s') : s'.wbOf = s.wbOf := by
  cases hs <;> rfl

/-! ### The model is not vacuous

A run the theorems above range over: the kernel boots the shell (pid 2), the
shell launches the workbench personality (pid 3) into workbench 7, the
personality spawns a foreign guest (pid 4), which inherits the label and has
an image admitted under it. -/

/-- The state a spawn step leaves, as a function, so the trace can name it. -/
def afterSpawn (s : WState) (child : Pid) (lbl : Option WbId) (r : Role) (k : Kind)
    (req : Caps) : WState :=
  { s with
    requested := upd s.requested child req
    caps := upd s.caps child (some (spawnWord s lbl r req))
    wbOf := upd s.wbOf child lbl
    role := upd s.role child r
    kind := upd s.kind child k
    admission := upd s.admission child none
    runnable := upd s.runnable child true
    sockets := upd s.sockets child []
    brokerHandles := upd s.brokerHandles child [] }

def s1 : WState := { WState.init with
  requested := upd WState.init.requested 2 0
  caps := upd WState.init.caps 2 (some (roleWord .shell 0))
  wbOf := upd WState.init.wbOf 2 none
  role := upd WState.init.role 2 .shell
  kind := upd WState.init.kind 2 .native
  admission := upd WState.init.admission 2 none
  runnable := upd WState.init.runnable 2 true
  sockets := upd WState.init.sockets 2 []
  brokerHandles := upd WState.init.brokerHandles 2 [] }

def s2 : WState := afterSpawn s1 3 (some 7) .appLinuxWorkbench .native 0
def s3 : WState := afterSpawn s2 4 (some 7) .other .foreignGuest 0
def s4 : WState := { s3 with admission := upd s3.admission 4 (some (.workbench 7)) }

theorem trace_nonvacuous :
    ∃ s, WReachable s ∧ s.admission 4 = some (.workbench 7) ∧ s.wbOf 3 = some 7 ∧
      s.role 3 = .appLinuxWorkbench := by
  have r1 : WReachable s1 :=
    WReachable.step WReachable.init (WStep.boot (child := 2) (r := .shell) (req := 0)
      (by simp [WState.init]) (by decide))
  have r2 : WReachable s2 :=
    WReachable.step r1 (WStep.spawn (s := s1) (parent := 2) (child := 3) (behalf := none)
      (r := .appLinuxWorkbench) (k := .native) (req := 0) (launch := some 7) (lbl := some 7)
      (by simp [WState.alive, s1]) (by simp [s1, WState.init]) (by simp [s1])
      (by simp [s1, rolePermitted])
      (by simp [s1, WState.init, spawnLabel, unionLabel, childLabel])
      (by intro _; rfl)
      (by intro b hb; cases hb; simp [s1, WState.init]))
  have r3 : WReachable s3 :=
    WReachable.step r2 (WStep.spawn (s := s2) (parent := 3) (child := 4) (behalf := none)
      (r := .other) (k := .foreignGuest) (req := 0) (launch := none) (lbl := some 7)
      (by simp [WState.alive, s2, afterSpawn]) (by simp [s2, afterSpawn, s1, WState.init])
      (by simp [s2, afterSpawn]) (by simp [rolePermitted])
      (by simp [s2, afterSpawn, spawnLabel, unionLabel])
      (by intro h; cases h)
      (by intro b hb; cases hb; simp [s2, afterSpawn, s1, WState.init]))
  have r4 : WReachable s4 :=
    WReachable.step r3 (WStep.execWb (s := s3) (p := 4) (b := 7)
      (by simp [WState.alive, s3, afterSpawn]) (by simp [s3, afterSpawn])
      (by simp [s3, afterSpawn]) (by simp [s3, afterSpawn])
      (by simp [s3, afterSpawn, s2, s1, WState.init]))
  refine ⟨s4, r4, by simp [s4], ?_, ?_⟩
  · simp [s4, s3, s2, afterSpawn]
  · simp [s4, s3, afterSpawn, s2]

end Formal.Workbench
