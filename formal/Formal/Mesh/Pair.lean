/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The two pairing machines of the Mesh: the one that shows the code
(userland/tide_mesh/src/shows.rs) and the one it is typed on (types.rs).
`showsTurn` and `typesTurn` take the steps of `turn` there, message by
message; `hear` puts the door of Door.lean in front and ends the attempt
on any wrong message, as `hear` does. The cryptography is a parameter:
`mine` and `nonce` stand for the commitment and the nonce a side makes in
a round (commit.rs), and `proved` for the check that an opening opens a
commitment to a digit. The key exchange is not modelled: a hello and a
reply carry nothing here, and `other` stands for any message `read` in
wire.rs refuses in every turn (no kind, or a body of the wrong length).
formal/scripts/pair_diff.sh runs both machines of tide_mesh against the
model on the same messages.

Proven, for both machines and whatever `proved` is: a pair comes only
from messages that prove all eight digits of the code, each against a
commitment of its round (`shows_pairs_on_every_digit`,
`types_pairs_on_every_digit`); the machine the code is typed on opens a
round only once the other side proved the digit of that round
(`types_opens_proved`), and the one that shows the code opens a round only
in answer to the commitment of that round (`shows_opens_on_commit`); any
wrong message ends the attempt and nothing is taken after it
(`wrong_ends`, `over_takes_nothing`); and a packet the door refuses
changes nothing (`refused_changes_nothing`).
-/
import Formal.Mesh.Door

namespace Formal.Mesh

def DIGITS : Nat := 8

inductive Side where
  | shows
  | types

inductive Msg (C N : Type) where
  | hello
  | reply
  | commit (round : Nat) (c : C)
  | opening (round : Nat) (n : N)
  | other

inductive Waits (C : Type) where
  | first
  | commit
  | opening (given : C)
  | over

structure Machine (C : Type) where
  waits : Waits C
  round : Nat

/-- What a turn sends, and whether it made the pair. -/
structure Step (C N : Type) where
  say : Option (Msg C N)
  pair : Bool

variable {C N : Type}

/-- The cryptography of one attempt, as seen by one side. -/
structure Crypto (C N : Type) where
  code : Nat → Nat
  mine : Nat → C
  nonce : Nat → N
  proved : Side → Nat → Nat → N → C → Bool

def init : Machine C := ⟨.first, 0⟩

/-- The commitment to the digit of this round. -/
def showsCommits (k : Crypto C N) (round : Nat) : Except Refusal (Machine C × Step C N) :=
  .ok (⟨.commit, round⟩, ⟨some (.commit round (k.mine round)), false⟩)

def showsTurn (k : Crypto C N) (m : Machine C) (msg : Msg C N) :
    Except Refusal (Machine C × Step C N) :=
  match m.waits, msg with
  | .first, .reply => showsCommits k m.round
  | .commit, .commit r c =>
    if r = m.round then .ok (⟨.opening c, m.round⟩, ⟨some (.opening m.round (k.nonce m.round)), false⟩)
    else .error .order
  | .opening given, .opening r n =>
    if r ≠ m.round then .error .order
    else if k.proved .types m.round (k.code m.round) n given = false then .error .code
    else if m.round + 1 < DIGITS then showsCommits k (m.round + 1)
    else .ok (⟨.over, m.round + 1⟩, ⟨none, true⟩)
  | .over, _ => .error .order
  | _, _ => .error .order

def typesTurn (k : Crypto C N) (m : Machine C) (msg : Msg C N) :
    Except Refusal (Machine C × Step C N) :=
  match m.waits, msg with
  | .first, .hello => .ok (⟨.commit, m.round⟩, ⟨some .reply, false⟩)
  | .commit, .commit r c =>
    if r = m.round then .ok (⟨.opening c, m.round⟩, ⟨some (.commit m.round (k.mine m.round)), false⟩)
    else .error .order
  | .opening given, .opening r n =>
    if r ≠ m.round then .error .order
    else if k.proved .shows m.round (k.code m.round) n given = false then .error .code
    else
      let say := some (.opening m.round (k.nonce m.round))
      if m.round + 1 < DIGITS then .ok (⟨.commit, m.round + 1⟩, ⟨say, false⟩)
      else .ok (⟨.over, m.round + 1⟩, ⟨say, true⟩)
  | .over, _ => .error .order
  | _, _ => .error .order

/-- A turn, and the end of the attempt when it refuses. -/
def step (turn : Machine C → Msg C N → Except Refusal (Machine C × Step C N))
    (m : Machine C) (msg : Msg C N) : Machine C × Except Refusal (Step C N) :=
  match turn m msg with
  | .ok (m', st) => (m', .ok st)
  | .error e => (⟨.over, m.round⟩, .error e)

/-- The machine after `msgs`. -/
def reach (turn : Machine C → Msg C N → Except Refusal (Machine C × Step C N))
    (m : Machine C) (msgs : List (Msg C N)) : Machine C :=
  msgs.foldl (fun m msg => (step turn m msg).1) m

/-- A machine with its door: `hear` of shows.rs and types.rs. -/
def hear (turn : Machine C → Msg C N → Except Refusal (Machine C × Step C N))
    (p : Door × Machine C) (seen : Seen) (msg : Msg C N) :
    (Door × Machine C) × Except Refusal (Step C N) :=
  match admits p.1 seen with
  | .error e => (p, .error e)
  | .ok door => let (m, r) := step turn p.2 msg; ((door, m), r)

/-- `seen` holds a commitment of round `r` and an opening of it to the
digit of the code that `side` checks. -/
def Proved (k : Crypto C N) (side : Side) (seen : List (Msg C N)) (r : Nat) : Prop :=
  ∃ c n, .commit r c ∈ seen ∧ .opening r n ∈ seen ∧ k.proved side r (k.code r) n c = true

theorem shows_ok {k : Crypto C N} {m m' : Machine C} {msg : Msg C N} {st : Step C N}
    (h : showsTurn k m msg = .ok (m', st)) :
    (m.waits = .first ∧ msg = .reply ∧ m' = ⟨.commit, m.round⟩ ∧
      st = ⟨some (.commit m.round (k.mine m.round)), false⟩) ∨
    (∃ c, m.waits = .commit ∧ msg = .commit m.round c ∧ m' = ⟨.opening c, m.round⟩ ∧
      st = ⟨some (.opening m.round (k.nonce m.round)), false⟩) ∨
    (∃ g n, m.waits = .opening g ∧ msg = .opening m.round n ∧
      k.proved .types m.round (k.code m.round) n g = true ∧ m'.round = m.round + 1 ∧
      (∀ g', m'.waits ≠ .opening g') ∧ (st.pair = true → DIGITS ≤ m'.round) ∧
      ∀ r n', st.say ≠ some (.opening r n')) := by
  rcases m with ⟨w, rd⟩
  cases w <;> cases msg <;> simp only [showsTurn, showsCommits] at h <;> try contradiction
  · cases h; exact .inl ⟨rfl, rfl, rfl, rfl⟩
  · rename_i r c
    by_cases hr : r = rd <;> simp [hr] at h
    obtain ⟨rfl, rfl⟩ := h
    exact .inr (.inl ⟨c, rfl, by rw [hr], rfl, rfl⟩)
  · rename_i g r n
    by_cases hr : r = rd <;> simp [hr] at h
    by_cases hp : k.proved .types rd (k.code rd) n g = true <;> simp [hp] at h
    refine .inr (.inr ⟨g, n, rfl, by rw [hr], hp, ?_⟩)
    by_cases hd : rd + 1 < DIGITS <;> simp [hd] at h <;> obtain ⟨rfl, rfl⟩ := h <;>
      simp <;> omega

theorem types_ok {k : Crypto C N} {m m' : Machine C} {msg : Msg C N} {st : Step C N}
    (h : typesTurn k m msg = .ok (m', st)) :
    (m.waits = .first ∧ msg = .hello ∧ m' = ⟨.commit, m.round⟩ ∧ st = ⟨some .reply, false⟩) ∨
    (∃ c, m.waits = .commit ∧ msg = .commit m.round c ∧ m' = ⟨.opening c, m.round⟩ ∧
      st = ⟨some (.commit m.round (k.mine m.round)), false⟩) ∨
    (∃ g n, m.waits = .opening g ∧ msg = .opening m.round n ∧
      k.proved .shows m.round (k.code m.round) n g = true ∧ m'.round = m.round + 1 ∧
      (∀ g', m'.waits ≠ .opening g') ∧ (st.pair = true → DIGITS ≤ m'.round) ∧
      st.say = some (.opening m.round (k.nonce m.round))) := by
  rcases m with ⟨w, rd⟩
  cases w <;> cases msg <;> simp only [typesTurn] at h <;> try contradiction
  · cases h; exact .inl ⟨rfl, rfl, rfl, rfl⟩
  · rename_i r c
    by_cases hr : r = rd <;> simp [hr] at h
    obtain ⟨rfl, rfl⟩ := h
    exact .inr (.inl ⟨c, rfl, by rw [hr], rfl, rfl⟩)
  · rename_i g r n
    by_cases hr : r = rd <;> simp [hr] at h
    by_cases hp : k.proved .shows rd (k.code rd) n g = true <;> simp [hp] at h
    refine .inr (.inr ⟨g, n, rfl, by rw [hr], hp, ?_⟩)
    by_cases hd : rd + 1 < DIGITS <;> simp [hd] at h <;> obtain ⟨rfl, rfl⟩ := h <;>
      simp <;> omega

/-- What holds of a machine after `seen`: every round it passed was proved,
and the commitment it waits to see opened came in its round. -/
def Inv (k : Crypto C N) (side : Side) (seen : List (Msg C N)) (m : Machine C) : Prop :=
  (∀ r < m.round, Proved k side seen r) ∧ ∀ g, m.waits = .opening g → .commit m.round g ∈ seen

theorem proved_more {k : Crypto C N} {side : Side} {seen : List (Msg C N)} {r : Nat}
    (more : List (Msg C N)) (h : Proved k side seen r) : Proved k side (seen ++ more) r :=
  let ⟨c, n, hc, hn, hp⟩ := h
  ⟨c, n, List.mem_append_left _ hc, List.mem_append_left _ hn, hp⟩

/-- The shape both turns share, which is all `Inv` needs of a turn. -/
def Turns (side : Side) (k : Crypto C N)
    (turn : Machine C → Msg C N → Except Refusal (Machine C × Step C N)) : Prop :=
  ∀ m msg m' st, turn m msg = .ok (m', st) →
    (m'.round = m.round ∧ (∀ g, m'.waits = .opening g → msg = .commit m.round g)) ∨
    (∃ g n, m.waits = .opening g ∧ msg = .opening m.round n ∧
      k.proved side m.round (k.code m.round) n g = true ∧ m'.round = m.round + 1 ∧
      ∀ g', m'.waits ≠ .opening g')

theorem shows_turns (k : Crypto C N) : Turns .types k (showsTurn k) := by
  intro m msg m' st h
  rcases shows_ok h with ⟨_, _, rfl, _⟩ | ⟨c, _, rfl, rfl, _⟩ | ⟨g, n, hw, hm, hp, hr, ho, _⟩
  · exact .inl ⟨rfl, fun _ h => by cases h⟩
  · exact .inl ⟨rfl, fun _ h => by cases h; rfl⟩
  · exact .inr ⟨g, n, hw, hm, hp, hr, ho⟩

theorem types_turns (k : Crypto C N) : Turns .shows k (typesTurn k) := by
  intro m msg m' st h
  rcases types_ok h with ⟨_, _, rfl, _⟩ | ⟨c, _, rfl, rfl, _⟩ | ⟨g, n, hw, hm, hp, hr, ho, _⟩
  · exact .inl ⟨rfl, fun _ h => by cases h⟩
  · exact .inl ⟨rfl, fun _ h => by cases h; rfl⟩
  · exact .inr ⟨g, n, hw, hm, hp, hr, ho⟩

theorem inv_step {side : Side} {k : Crypto C N}
    {turn : Machine C → Msg C N → Except Refusal (Machine C × Step C N)}
    (ht : Turns side k turn) {seen : List (Msg C N)} {m : Machine C} (msg : Msg C N)
    (h : Inv k side seen m) : Inv k side (seen ++ [msg]) (step turn m msg).1 := by
  obtain ⟨hp, ho⟩ := h
  unfold step
  split
  · rename_i m' st heq
    rcases ht m msg m' st heq with ⟨hr, hw⟩ | ⟨g, n, hw, hm, hpr, hr, hno⟩
    · refine ⟨fun r hlt => proved_more _ (hp r (hr ▸ hlt)), fun g hg => ?_⟩
      rw [hw g hg, hr]
      exact List.mem_append_right _ (List.mem_singleton_self _)
    · refine ⟨fun r hlt => ?_, fun g' hg' => absurd hg' (hno g')⟩
      rw [hr] at hlt
      by_cases hlr : r < m.round
      · exact proved_more _ (hp r hlr)
      · have : r = m.round := by omega
        subst this
        exact ⟨g, n, List.mem_append_left _ (ho g hw),
          hm ▸ List.mem_append_right _ (List.mem_singleton_self _), hpr⟩
  · exact ⟨fun r hlt => proved_more _ (hp r hlt), fun _ h => by cases h⟩

theorem inv_reach {side : Side} {k : Crypto C N}
    {turn : Machine C → Msg C N → Except Refusal (Machine C × Step C N)}
    (ht : Turns side k turn) (msgs : List (Msg C N)) :
    ∀ (seen : List (Msg C N)) (m : Machine C), Inv k side seen m →
      Inv k side (seen ++ msgs) (reach turn m msgs) := by
  induction msgs with
  | nil => intro seen m h; simpa [reach] using h
  | cons x xs ih =>
    intro seen m h
    have := ih (seen ++ [x]) _ (inv_step ht x h)
    simpa [reach, List.foldl] using this

theorem inv_init (k : Crypto C N) (side : Side) : Inv k side [] (init : Machine C) :=
  ⟨fun _ h => absurd h (Nat.not_lt_zero _), fun _ h => by cases h⟩

theorem shows_pairs_on_every_digit (k : Crypto C N) (msgs : List (Msg C N)) (msg : Msg C N)
    {st : Step C N} (h : (step (showsTurn k) (reach (showsTurn k) init msgs) msg).2 = .ok st)
    (hp : st.pair = true) : ∀ r < DIGITS, Proved k .types (msgs ++ [msg]) r := by
  have hi := inv_step (shows_turns k) msg (by simpa using inv_reach (shows_turns k) msgs [] _ (inv_init k .types))
  unfold step at h hi
  split at h
  · rename_i m' st' heq
    cases h
    rcases shows_ok heq with ⟨_, _, _, rfl⟩ | ⟨_, _, _, _, _, rfl⟩ | ⟨_, _, _, _, _, _, _, hd, _⟩
    · cases hp
    · cases hp
    · simp only [heq] at hi
      exact fun r hr => hi.1 r (Nat.lt_of_lt_of_le hr (hd hp))
  · cases h

theorem types_pairs_on_every_digit (k : Crypto C N) (msgs : List (Msg C N)) (msg : Msg C N)
    {st : Step C N} (h : (step (typesTurn k) (reach (typesTurn k) init msgs) msg).2 = .ok st)
    (hp : st.pair = true) : ∀ r < DIGITS, Proved k .shows (msgs ++ [msg]) r := by
  have hi := inv_step (types_turns k) msg (by simpa using inv_reach (types_turns k) msgs [] _ (inv_init k .shows))
  unfold step at h hi
  split at h
  · rename_i m' st' heq
    cases h
    rcases types_ok heq with ⟨_, _, _, rfl⟩ | ⟨_, _, _, _, _, rfl⟩ | ⟨_, _, _, _, _, _, _, hd, _⟩
    · cases hp
    · cases hp
    · simp only [heq] at hi
      exact fun r hr => hi.1 r (Nat.lt_of_lt_of_le hr (hd hp))
  · cases h

theorem types_opens_proved (k : Crypto C N) (msgs : List (Msg C N)) (msg : Msg C N)
    {st : Step C N} {r : Nat} {n : N}
    (h : (step (typesTurn k) (reach (typesTurn k) init msgs) msg).2 = .ok st)
    (hs : st.say = some (.opening r n)) : Proved k .shows (msgs ++ [msg]) r := by
  have hi := inv_step (types_turns k) msg (by simpa using inv_reach (types_turns k) msgs [] _ (inv_init k .shows))
  unfold step at h hi
  split at h
  · rename_i m' st' heq
    cases h
    rcases types_ok heq with ⟨_, _, _, rfl⟩ | ⟨_, _, _, _, _, rfl⟩ | ⟨_, _, _, _, _, hr, _, _, hsay⟩
    · cases hs
    · cases hs
    · simp only [heq] at hi
      rw [hsay] at hs
      cases hs
      exact hi.1 _ (by omega)
  · cases h

theorem shows_opens_on_commit (k : Crypto C N) (m : Machine C) (msg : Msg C N)
    {st : Step C N} {r : Nat} {n : N} (h : (step (showsTurn k) m msg).2 = .ok st)
    (hs : st.say = some (.opening r n)) : ∃ c, msg = .commit r c := by
  unfold step at h
  split at h
  · rename_i m' st' heq
    cases h
    rcases shows_ok heq with ⟨_, _, _, rfl⟩ | ⟨c, _, hm, _, rfl⟩ | ⟨_, _, _, _, _, _, _, _, hno⟩
    · cases hs
    · cases hs
      exact ⟨c, hm⟩
    · exact absurd hs (hno r n)
  · cases h

theorem wrong_ends {turn : Machine C → Msg C N → Except Refusal (Machine C × Step C N)}
    (m : Machine C) (msg : Msg C N) {e : Refusal} (h : (step turn m msg).2 = .error e) :
    (step turn m msg).1.waits = .over := by
  unfold step at h ⊢
  split at h <;> simp_all

theorem over_takes_nothing (k : Crypto C N) {m : Machine C} (hm : m.waits = .over)
    (msg : Msg C N) :
    step (showsTurn k) m msg = (⟨.over, m.round⟩, .error .order) ∧
      step (typesTurn k) m msg = (⟨.over, m.round⟩, .error .order) := by
  rcases m with ⟨w, rd⟩
  simp only at hm
  subst hm
  cases msg <;> simp [step, showsTurn, typesTurn]

theorem refused_changes_nothing
    {turn : Machine C → Msg C N → Except Refusal (Machine C × Step C N)}
    (p : Door × Machine C) (seen : Seen) (msg : Msg C N) {e : Refusal}
    (h : admits p.1 seen = .error e) : hear turn p seen msg = (p, .error e) := by
  simp [hear, h]

end Formal.Mesh
