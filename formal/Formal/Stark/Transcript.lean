/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Part (a) of `docs/security/stark-transcripts.md`, for the kernel attestation
the two transcripts of profile (`stark-attest/crates/stark-core/src/transcript.rs`,
`air/verify_ext.rs`).

One hash `H`, keccak256 in the code, is a parameter over three kinds of
input: the label of a transcript (`Transcript::new`), the bytes of a context (the
digest `verify_ext` absorbs), and a mix of a tag, the state and data
(`Transcript::mix`, which every absorb and squeeze performs). A `Collision`
is two different inputs with one output; collision-freedom is a hypothesis
where a theorem needs it, never an axiom.

- `chain_collision`: two different step lists from one label that end in
  one state give a collision, whatever their lengths.
- `context_bound`: the STARK transcript absorbs the digest of the context first
  when the context is non-empty, then the trace root, then squeezes the
  composition coefficients. Two different contexts whose transcripts reach
  one state, the state that fixes the coefficients, `z`, the DEEP
  coefficients and with them the DEEP codeword, give a collision; an empty
  context against a non-empty one included.
- `context_bound_cf`: with `H` collision-free, one state means one context.
- `fri_root_bound`: the FRI transcript is seeded by its label and the DEEP
  the root of codeword alone; two FRI runs with different roots that reach one
  state give a collision. Its states take no context: `fri` has none.

Not modelled: a challenge is the first 8 bytes of a state, so different
states can give one challenge by chance. That is the random-oracle event
part (b) soundness bound counts, not a collision.
-/

namespace Formal.Stark.Transcript

/-- What the hash is applied to. -/
inductive Msg (D : Type) where
  | init (label : List Nat)
  | raw (bytes : List Nat)
  | mix (tag : Nat) (s : D) (data : List D)
  deriving DecidableEq

variable {D : Type}

/-- `H` has a collision: two different inputs with one output. -/
def Collision (H : Msg D → D) : Prop := ∃ a b : Msg D, a ≠ b ∧ H a = H b

def CollisionFree (H : Msg D → D) : Prop := ¬ Collision H

/-- The state after a label and the steps, newest first. -/
def runR (H : Msg D → D) (label : List Nat) : List (Nat × List D) → D
  | [] => H (.init label)
  | (t, d) :: rest => H (.mix t (runR H label rest) d)

/-- The state after a label and the steps, in the order they are mixed. -/
def run (H : Msg D → D) (label : List Nat) (steps : List (Nat × List D)) : D :=
  runR H label steps.reverse

theorem collision_of_ne {H : Msg D → D} {a b : Msg D} (hne : a ≠ b) (he : H a = H b) :
    Collision H := ⟨a, b, hne, he⟩

theorem chainR_collision (H : Msg D → D) (label : List Nat) :
    ∀ xs ys : List (Nat × List D), xs ≠ ys → runR H label xs = runR H label ys → Collision H
  | [], [], hne, _ => absurd rfl hne
  | [], (t, d) :: _, _, he => collision_of_ne (by simp) he
  | (t, d) :: _, [], _, he => collision_of_ne (by simp) he
  | (t1, d1) :: xs, (t2, d2) :: ys, hne, he => by
    simp only [runR] at he
    by_cases hm : (Msg.mix t1 (runR H label xs) d1 : Msg D) = .mix t2 (runR H label ys) d2
    · simp only [Msg.mix.injEq] at hm
      obtain ⟨rfl, hs, rfl⟩ := hm
      apply chainR_collision H label xs ys _ hs
      intro e; apply hne; rw [e]
    · exact collision_of_ne hm he

/-- **Two different step lists from one label that end in one state give a
    collision**, whatever their lengths. -/
theorem chain_collision (H : Msg D → D) (label : List Nat) (xs ys : List (Nat × List D))
    (hne : xs ≠ ys) (he : run H label xs = run H label ys) : Collision H := by
  apply chainR_collision H label xs.reverse ys.reverse _ he
  intro e; apply hne; simpa using congrArg List.reverse e

/-- `absorb_digest` tag, and the first squeeze of `challenge_fp2`. -/
def DIGEST : Nat := 1
def FP2 : Nat := 6

/-- The steps of the STARK transcript (`verify_ext.rs`): the context digest
    when the context is non-empty, the trace root, the first squeeze of the
    composition coefficients, then the rest. -/
def stark (H : Msg D → D) (ctx : List Nat) (tr : D) (rest : List (Nat × List D)) :
    List (Nat × List D) :=
  (if ctx = [] then [] else [(DIGEST, [H (.raw ctx)])]) ++ (DIGEST, [tr]) :: (FP2, []) :: rest

/-- **The context binds the STARK transcript.** Two different contexts
    whose transcripts, from the one label, reach one state give a
    collision. -/
theorem context_bound (H : Msg D → D) (label ctx1 ctx2 : List Nat) (tr1 tr2 : D)
    (rest1 rest2 : List (Nat × List D)) (hctx : ctx1 ≠ ctx2)
    (he : run H label (stark H ctx1 tr1 rest1) = run H label (stark H ctx2 tr2 rest2)) :
    Collision H := by
  by_cases hd : (ctx1 = [] ∨ ctx2 = []) ∨ H (.raw ctx1) ≠ H (.raw ctx2)
  · apply chain_collision H label _ _ _ he
    intro e
    unfold stark at e
    rcases hd with (h1 | h2) | hh
    · subst h1
      have h2 : ctx2 ≠ [] := fun h => hctx h.symm
      simp [h2, DIGEST, FP2] at e
    · subst h2
      simp [hctx, DIGEST, FP2] at e
    · by_cases h1 : ctx1 = []
      · subst h1
        have h2 : ctx2 ≠ [] := fun h => hctx h.symm
        simp [h2, DIGEST, FP2] at e
      · by_cases h2 : ctx2 = []
        · subst h2; simp [h1, DIGEST, FP2] at e
        · simp [h1, h2] at e; exact hh e.1
  · simp only [not_or, Classical.not_not] at hd
    exact collision_of_ne (by simpa using hctx) hd.2

/-- **With a collision-free hash, one state means one context.** -/
theorem context_bound_cf (H : Msg D → D) (hcf : CollisionFree H) (label ctx1 ctx2 : List Nat)
    (tr1 tr2 : D) (rest1 rest2 : List (Nat × List D))
    (he : run H label (stark H ctx1 tr1 rest1) = run H label (stark H ctx2 tr2 rest2)) :
    ctx1 = ctx2 :=
  Classical.byContradiction fun h => hcf (context_bound H label ctx1 ctx2 tr1 tr2 rest1 rest2 h he)

/-- The state of the FRI transcript: its label, the root of the DEEP codeword, then
    the later layer roots, the final layer and the proof-of-work, as steps.
    No step is the context. -/
def fri (H : Msg D → D) (label : List Nat) (root : D) (later : List (Nat × List D)) : D :=
  run H label ((DIGEST, [root]) :: later)

/-- **The codeword root binds the FRI transcript.** -/
theorem fri_root_bound (H : Msg D → D) (label : List Nat) (r1 r2 : D)
    (l1 l2 : List (Nat × List D)) (hr : r1 ≠ r2) (he : fri H label r1 l1 = fri H label r2 l2) :
    Collision H := by
  apply chain_collision H label _ _ _ he
  intro e; simp only [List.cons.injEq, Prod.mk.injEq] at e; exact hr (by simpa using e.1.2)

end Formal.Stark.Transcript
