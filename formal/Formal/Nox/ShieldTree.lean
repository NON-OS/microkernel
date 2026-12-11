/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The note tree of the shielded pool as the pool kept it up to v2 (shield_tree.vy,
removed in v3, where each transfer proves its own insert): a frontier
holding one node per level, in the style of the Ethereum deposit contract.
`ins` is `insert` (one frontier write, carrying up through full levels) and
`cl` is `close` (the root folded up from the frontier and the zero
subtrees). A leaf here is one transfer 4-leaf subtree. The hash is any
function: the theorem needs nothing of it.

`close_root`: after inserting any list of fewer than `2^L` leaves into a
frontier of `L` levels, `close` returns the root of the full tree of depth
`L` over those leaves, padded with zero leaves.
-/

namespace Formal.Nox.ShieldTree

variable {α : Type} (h : α → α → α) (z : α)

/-- Node `k` at level `i` of the full tree over leaves `f`. -/
def R (f : Nat → α) : Nat → Nat → α
  | 0, k => f k
  | i + 1, k => h (R f i (2 * k)) (R f i (2 * k + 1))

/-- The zero subtree of each level (`ZEROS`). -/
def Zs : Nat → α
  | 0 => z
  | i + 1 => h (Zs i) (Zs i)

def upd (br : Nat → α) (i : Nat) (x : α) : Nat → α := fun j => if j = i then x else br j

/-- `insert` from level `i`, with `c` the count of level-`i` blocks (`n >> i`)
    and `node` the new block; `L` levels remain. -/
def ins (br : Nat → α) : Nat → Nat → α → Nat → Nat → α
  | i, _, node, 0 => upd br i node
  | i, c, node, L + 1 =>
    if c % 2 = 0 then upd br i node else ins br (i + 1) (c / 2) (h (br i) node) L

/-- `close` from level `i` with the running root `r`. -/
def cl (br : Nat → α) : Nat → Nat → α → Nat → α
  | _, _, r, 0 => r
  | i, c, r, L + 1 =>
    if c % 2 = 1 then cl br (i + 1) (c / 2) (h (br i) r) L
    else cl br (i + 1) (c / 2) (h r (Zs h z i)) L

/-- The frontier invariant: at each level whose bit of the count is set,
    the frontier holds the last full block. -/
def Good (f : Nat → α) (br : Nat → α) : Nat → Nat → Nat → Prop
  | _, _, 0 => True
  | i, c, L + 1 => (c % 2 = 1 → br i = R h f i (c - 1)) ∧ Good f br (i + 1) (c / 2) L

theorem div_succ (p i : Nat) : p / 2 ^ (i + 1) = p / 2 ^ i / 2 := by
  rw [Nat.div_div_eq_div_mul, Nat.pow_succ]

theorem R_congr (f g : Nat → α) : ∀ (i k : Nat), (∀ p, p / 2 ^ i = k → f p = g p) →
    R h f i k = R h g i k
  | 0, k, hfg => by simp only [R]; exact hfg k (by simp)
  | i + 1, k, hfg => by
    simp only [R]
    rw [R_congr f g i (2 * k) (fun p hp => hfg p (by rw [div_succ, hp]; omega)),
      R_congr f g i (2 * k + 1) (fun p hp => hfg p (by rw [div_succ, hp]; omega))]

theorem R_zero (f : Nat → α) : ∀ (i k : Nat), (∀ p, p / 2 ^ i = k → f p = z) →
    R h f i k = Zs h z i
  | 0, k, hz => by simp only [R, Zs]; exact hz k (by simp)
  | i + 1, k, hz => by
    simp only [R, Zs]
    rw [R_zero f i (2 * k) (fun p hp => hz p (by rw [div_succ, hp]; omega)),
      R_zero f i (2 * k + 1) (fun p hp => hz p (by rw [div_succ, hp]; omega))]

theorem good_congr (f g br : Nat → α) : ∀ (L i c : Nat), (∀ p, p / 2 ^ i < c → f p = g p) →
    Good h f br i c L → Good h g br i c L
  | 0, _, _, _, _ => trivial
  | L + 1, i, c, hfg, ⟨h1, h2⟩ =>
    ⟨fun hc => by rw [h1 hc]; exact R_congr h f g i (c - 1) (fun p hp => hfg p (by omega)),
      good_congr f g br L (i + 1) (c / 2) (fun p hp => hfg p (by rw [div_succ] at hp; omega)) h2⟩

theorem good_frame (f br br' : Nat → α) : ∀ (L i c : Nat), (∀ j, i ≤ j → br' j = br j) →
    Good h f br i c L → Good h f br' i c L
  | 0, _, _, _, _ => trivial
  | L + 1, i, c, hb, ⟨h1, h2⟩ =>
    ⟨fun hc => by rw [hb i (Nat.le_refl _)]; exact h1 hc,
      good_frame f br br' L (i + 1) (c / 2) (fun j hj => hb j (by omega)) h2⟩

theorem ins_frame (br : Nat → α) : ∀ (L i c : Nat) (node : α) (j : Nat), j < i →
    ins h br i c node L j = br j
  | 0, i, _, node, j, hj => by simp [ins, upd]; omega
  | L + 1, i, c, node, j, hj => by
    simp only [ins]
    split
    · simp [upd]; omega
    · exact ins_frame br L (i + 1) (c / 2) _ j (by omega)

/-- **`insert` keeps the frontier.** `f'` is `f` with the new block added:
    it agrees with `f` before block `c`, and `node` is block `c`. -/
theorem ins_good (f f' br : Nat → α) : ∀ (L i c : Nat) (node : α),
    Good h f br i c L → (∀ p, p / 2 ^ i < c → f' p = f p) → node = R h f' i c →
    Good h f' (ins h br i c node L) i (c + 1) L
  | 0, _, _, _, _, _, _ => trivial
  | L + 1, i, c, node, ⟨h1, h2⟩, hag, hn => by
    simp only [ins]
    split
    · rename_i hc
      refine ⟨fun _ => ?_, ?_⟩
      · simp [upd, hn]
      · have e : (c + 1) / 2 = c / 2 := by omega
        rw [e]
        apply good_frame h f' br _ L (i + 1) (c / 2) (fun j hj => by simp [upd]; omega)
        exact good_congr h f f' br L (i + 1) (c / 2)
          (fun p hp => (hag p (by rw [div_succ] at hp; omega)).symm) h2
    · rename_i hc
      have e : (c + 1) / 2 = c / 2 + 1 := by omega
      refine ⟨fun h3 => by omega, ?_⟩
      rw [e]
      apply ins_good f f' br L (i + 1) (c / 2) _ h2
        (fun p hp => hag p (by rw [div_succ] at hp; omega))
      simp only [R]
      have e1 : 2 * (c / 2) = c - 1 := by omega
      have e2 : c - 1 + 1 = c := by omega
      rw [e1, e2, hn, h1 (by omega)]
      rw [R_congr h f f' i (c - 1) (fun p hp => (hag p (by omega)).symm)]

/-- **`close` returns the root**: from the frontier at level `i` and the
    running root of block `c`, with every later block zero. -/
theorem cl_root (f br : Nat → α) : ∀ (L i c : Nat) (r : α), Good h f br i c L →
    r = R h f i c → (∀ p, c < p / 2 ^ i → f p = z) →
    cl h z br i c r L = R h f (i + L) (c / 2 ^ L)
  | 0, i, c, r, _, hr, _ => by simp [cl, hr]
  | L + 1, i, c, r, ⟨h1, h2⟩, hr, hz => by
    have hz' : ∀ p, c / 2 < p / 2 ^ (i + 1) → f p = z :=
      fun p hp => hz p (by rw [div_succ] at hp; omega)
    have e : c / 2 ^ (L + 1) = c / 2 / 2 ^ L := by
      rw [Nat.div_div_eq_div_mul, Nat.pow_succ, Nat.mul_comm]
    rw [e, show i + (L + 1) = i + 1 + L by omega]
    simp only [cl]
    split
    · rename_i hc
      apply cl_root f br L (i + 1) (c / 2) _ h2 _ hz'
      simp only [R]
      rw [show 2 * (c / 2) = c - 1 by omega, show c - 1 + 1 = c by omega, h1 hc, hr]
    · rename_i hc
      apply cl_root f br L (i + 1) (c / 2) _ h2 _ hz'
      simp only [R]
      rw [show 2 * (c / 2) = c by omega, hr]
      rw [R_zero h z f i (c + 1) (fun p hp => hz p (by omega))]

theorem good_empty (f br : Nat → α) : ∀ (L i : Nat), Good h f br i 0 L
  | 0, _ => trivial
  | L + 1, i => ⟨fun h0 => by simp at h0, good_empty f br L (i + 1)⟩

/-- The leaves inserted so far, padded with the zero leaf. -/
def leafFn (ls : List α) (p : Nat) : α := (ls[p]?).getD z

/-- The inserts of a batch, from count `n`. -/
def insList (L : Nat) : (Nat → α) → Nat → List α → (Nat → α) × Nat
  | br, n, [] => (br, n)
  | br, n, x :: xs => insList L (ins h br 0 n x L) (n + 1) xs

theorem insList_good (L : Nat) : ∀ (xs acc : List α) (br : Nat → α),
    Good h (leafFn z acc) br 0 acc.length L →
      (insList h L br acc.length xs).2 = (acc ++ xs).length ∧
      Good h (leafFn z (acc ++ xs)) (insList h L br acc.length xs).1 0 (acc ++ xs).length L
  | [], acc, br, G => by simpa [insList] using G
  | x :: xs, acc, br, G => by
    have G' : Good h (leafFn z (acc ++ [x])) (ins h br 0 acc.length x L) 0 (acc ++ [x]).length L := by
      rw [List.length_append, List.length_singleton]
      apply ins_good h (leafFn z acc) _ br L 0 acc.length x G
      · intro p hp
        simp only [Nat.pow_zero, Nat.div_one] at hp
        simp [leafFn, List.getElem?_append_left hp]
      · simp [R, leafFn]
    have := insList_good L xs (acc ++ [x]) _ G'
    simp only [List.append_assoc, List.singleton_append, List.length_append,
      List.length_singleton] at this
    simp only [insList, List.length_append, List.length_cons] at this ⊢
    exact this

/-- **The frontier root.** Inserting the leaves `xs`, fewer than `2^L`, into
    any frontier at count 0 and closing gives the root of the full tree of
    depth `L` over `xs` padded with zero leaves. -/
theorem close_root (L : Nat) (xs : List α) (hx : xs.length < 2 ^ L) (br : Nat → α) :
    cl h z (insList h L br 0 xs).1 0 (insList h L br 0 xs).2 z L = R h (leafFn z xs) L 0 := by
  have := insList_good h z L xs [] br (good_empty h _ br L 0)
  simp only [List.nil_append, List.length_nil] at this
  obtain ⟨e, G⟩ := this
  rw [e, cl_root h z _ _ L 0 xs.length z G, Nat.zero_add, Nat.div_eq_of_lt hx]
  · simp [R, leafFn, List.getElem?_eq_none (Nat.le_refl xs.length)]
  · intro p hp
    simp only [Nat.pow_zero, Nat.div_one] at hp
    simp [leafFn, List.getElem?_eq_none (by omega : xs.length ≤ p)]

/-- The insert that fills the tree writes its root at level `L`. -/
theorem ins_full (f f' br : Nat → α) : ∀ (L i c : Nat) (node : α), c + 1 = 2 ^ L →
    Good h f br i c L → (∀ p, p / 2 ^ i < c → f' p = f p) → node = R h f' i c →
    ins h br i c node L (i + L) = R h f' (i + L) 0
  | 0, i, c, node, hc, _, _, hn => by
    simp at hc; subst hc; simp [ins, upd, hn]
  | L + 1, i, c, node, hc, ⟨h1, h2⟩, hag, hn => by
    have hp := Nat.two_pow_pos L
    have hodd : c % 2 = 1 := by rw [Nat.pow_succ] at hc; omega
    simp only [ins, if_neg (by omega : ¬c % 2 = 0)]
    rw [show i + (L + 1) = i + 1 + L by omega]
    apply ins_full f f' br L (i + 1) (c / 2) _ (by rw [Nat.pow_succ] at hc; omega) h2
      (fun p hp => hag p (by rw [div_succ] at hp; omega))
    simp only [R]
    rw [show 2 * (c / 2) = c - 1 by omega, show c - 1 + 1 = c by omega, hn, h1 hodd]
    rw [R_congr h f f' i (c - 1) (fun p hp => (hag p (by omega)).symm)]

theorem insList_append (L : Nat) : ∀ (ys zs : List α) (br : Nat → α) (n : Nat),
    insList h L br n (ys ++ zs) =
      insList h L (insList h L br n ys).1 (insList h L br n ys).2 zs
  | [], _, _, _ => rfl
  | _ :: ys, zs, _, _ => insList_append L ys zs _ _

/-- **The full tree.** Inserting exactly `2^L` leaves leaves the full tree
    root at frontier level `L`, which `close` returns at capacity. -/
theorem close_full (L : Nat) (xs : List α) (hx : xs.length = 2 ^ L) (br : Nat → α) :
    (insList h L br 0 xs).1 L = R h (leafFn z xs) L 0 := by
  have hp := Nat.two_pow_pos L
  obtain ⟨ys, x, rfl⟩ : ∃ ys x, xs = ys ++ [x] := by
    cases hxs : xs.reverse with
    | nil => rw [List.reverse_eq_nil_iff] at hxs; subst hxs; simp at hx; omega
    | cons x ys => exact ⟨ys.reverse, x, by rw [← List.reverse_reverse xs, hxs]; simp⟩
  have := insList_good h z L ys [] br (good_empty h _ br L 0)
  simp only [List.nil_append, List.length_nil] at this
  obtain ⟨e, G⟩ := this
  rw [insList_append]
  simp only [insList]
  rw [e]
  simp only [List.length_append, List.length_singleton] at hx
  have := ins_full h (leafFn z ys) (leafFn z (ys ++ [x])) _ L 0 ys.length x (by omega) G
    (fun p hp => by
      simp only [Nat.pow_zero, Nat.div_one] at hp
      simp [leafFn, List.getElem?_append_left hp])
    (by simp [R, leafFn])
  simpa using this

end Formal.Nox.ShieldTree
