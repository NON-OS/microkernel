/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The local-build tier's rules (src/security/local_build/rules.rs, on
proc-spawn/local-builds), over normalized paths as lists of components.

- taken_within: a local-build child gets exactly what was asked, and that
  is inside LOCAL_CEILING and inside its parent's caps; the parent holds
  ProcessSpawn. Without this machine's tag nothing is admitted.
- ceiling_excludes: no admitted child holds Network, Debug, ProcessSpawn
  or LocalSign, so it can neither fetch, start nor mint.
- narrow_inside, never_widens: a child's root lies inside its parent's, so
  down any line of spawns every root lies inside the first one.
- rooted_no_whole_store: a rooted caller never runs a whole-store op.
- read_root_only: only the process itself or the file service learns a
  process's root, and never pid 0.

The string level (that `inside_root` on normalized strings is the prefix
relation on components, so `/ws/a` holds `/ws/a/b` and not `/ws/ab`) is
kernel_proofs's local_build_rules, not this file's.
-/

namespace Formal.Cap.FileRoot

def CORE_EXEC : Nat := 2 ^ 0
def NETWORK : Nat := 2 ^ 2
def IPC : Nat := 2 ^ 3
def MEMORY : Nat := 2 ^ 4
def FILE_SYSTEM : Nat := 2 ^ 6
def DEBUG : Nat := 2 ^ 8
def LOCAL_SIGN : Nat := 2 ^ 33
def PROCESS_SPAWN : Nat := 2 ^ 44

def LOCAL_CEILING : Nat := CORE_EXEC ||| IPC ||| MEMORY ||| FILE_SYSTEM

/-- `requested & !mask == 0` on u64: every bit of `requested` is in `mask`. -/
def within (requested mask : Nat) : Prop := ∀ i, requested.testBit i → mask.testBit i

instance (r m : Nat) : Decidable (within r m) := by
  unfold within
  exact decidable_of_iff (∀ i < r.log2 + 1, r.testBit i → m.testBit i) (by
    constructor
    · intro h i hi
      by_cases hl : i < r.log2 + 1
      · exact h i hl hi
      · exfalso
        have : r < 2 ^ i := by
          rcases Nat.eq_zero_or_pos r with h0 | h0
          · subst h0; exact Nat.pos_pow_of_pos _ (by decide)
          · exact Nat.lt_of_lt_of_le (Nat.lt_log2_self) (Nat.pow_le_pow_right (by decide) (by omega))
        rw [Nat.testBit_lt_two_pow this] at hi; cases hi
    · intro h i _ hi; exact h i hi)

/-- `local_admit`: the caps, or none when refused. -/
def localAdmit (localBuild : Bool) (requested callerCaps : Nat) : Option Nat :=
  if localBuild ∧ callerCaps.testBit 44 ∧ within requested LOCAL_CEILING ∧ within requested callerCaps
  then some requested else none

theorem taken_within (lb : Bool) (req caller caps : Nat) (h : localAdmit lb req caller = some caps) :
    lb = true ∧ caller.testBit 44 = true ∧ caps = req ∧
      within caps LOCAL_CEILING ∧ within caps caller := by
  unfold localAdmit at h
  split at h
  · rename_i hc; cases h; exact ⟨hc.1, hc.2.1, rfl, hc.2.2.1, hc.2.2.2⟩
  · cases h

theorem not_local_refused (req caller : Nat) : localAdmit false req caller = none := by
  simp [localAdmit]

theorem ceiling_excludes (lb : Bool) (req caller caps : Nat) (h : localAdmit lb req caller = some caps) :
    caps.testBit 2 = false ∧ caps.testBit 8 = false ∧ caps.testBit 33 = false ∧
      caps.testBit 44 = false := by
  have hw := (taken_within lb req caller caps h).2.2.2.1
  have hc : ∀ i, i ≠ 0 → i ≠ 3 → i ≠ 4 → i ≠ 6 → LOCAL_CEILING.testBit i = false := by
    intro i h0 h3 h4 h6
    simp only [LOCAL_CEILING, CORE_EXEC, IPC, MEMORY, FILE_SYSTEM, Nat.testBit_or,
      Nat.testBit_two_pow]
    simp [Ne.symm h0, Ne.symm h3, Ne.symm h4, Ne.symm h6]
  refine ⟨?_, ?_, ?_, ?_⟩ <;>
  · cases hb : caps.testBit _
    · rfl
    · have := hw _ hb; rw [hc _ (by decide) (by decide) (by decide) (by decide)] at this; cases this

/-- A normalized path, as its components. `/` is `[]`. -/
abbrev Path := List String

/-- `inside_root` on normalized paths: `root` is a prefix of `path`. -/
def inside (root path : Path) : Prop := root <+: path

/-- `narrow_root`: the asked root when it lies inside the parent's; any root
    when the parent has the whole store. -/
def narrow (parent : Option Path) (asked : Path) : Option Path :=
  match parent with
  | none => some asked
  | some r => if r <+: asked then some asked else none

theorem narrow_inside (r asked c : Path) (h : narrow (some r) asked = some c) : inside r c := by
  simp only [narrow] at h
  by_cases hp : r <+: asked
  · rw [if_pos hp] at h; cases h; exact hp
  · rw [if_neg hp] at h; cases h

/-- Down a line of spawns, each child narrowing its parent's root, every root
    lies inside the first. -/
theorem never_widens (r₀ : Path) (asks : List Path) :
    ∀ (r : Path), r₀ <+: r →
      ∀ c, asks.foldlM (fun cur a => narrow (some cur) a) r = some c → r₀ <+: c := by
  induction asks with
  | nil => intro r hr c h; simp at h; subst h; exact hr
  | cons a as ih =>
    intro r hr c h
    simp only [List.foldlM] at h
    cases hn : narrow (some r) a with
    | none => rw [hn] at h; cases h
    | some r' =>
      rw [hn] at h
      exact ih r' (List.IsPrefix.trans hr (narrow_inside r a r' hn)) c h

/-- `op_allowed`. -/
def opAllowed (rooted wholeStore : Bool) : Bool := !(rooted && wholeStore)

theorem rooted_no_whole_store : opAllowed true true = false := rfl

/-- `may_read_root`. -/
def mayReadRoot (caller target : Nat) (fileService : Option Nat) : Bool :=
  caller != 0 && (caller == target || fileService == some caller)

theorem read_root_only (caller target : Nat) (fs : Option Nat)
    (h : mayReadRoot caller target fs = true) :
    caller ≠ 0 ∧ (caller = target ∨ fs = some caller) := by
  simp [mayReadRoot] at h
  exact ⟨h.1, h.2⟩

end Formal.Cap.FileRoot
