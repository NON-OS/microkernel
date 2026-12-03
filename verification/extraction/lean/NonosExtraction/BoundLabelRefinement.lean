/-
  Machine keys bound to the capsule that asks
  (src/security/tpm/machine_key/bound_label.rs), proved on the extracted
  code. `bound_label` decides what label the TPM derives a key over for a
  caller.

  (1) held_listed_gets_label: a held label (the vault root, the saved
      networks) is derived, byte for byte as before, for a namespace listed
      for it (may_use_eq, allowed).
  (2) held_others_refused: for every other caller, and for none, it is
      refused with EPERM.
  (3) unbound_unchanged: an unbound label nobody holds passes unchanged.
  (4) bound_no_namespace, bound_too_long, bound_appends: a bound label is
      refused without a namespace, refused with EINVAL past
      BOUND_LABEL_MAX (32), and otherwise is the label followed by the
      caller's 32-byte namespace hash.
  held_eq: held answers 1 exactly for `nonos.vault.root.v1`, 2 exactly for
  `wifi/saved-networks`, and 0 for every other label.
-/
import NonosExtraction.ModSecurityTpmMachineKeyBoundLabel.Funs
open Aeneas Aeneas.Std Result
open nonos_m_security_tpm_machine_key_bound_label
namespace NonosExtraction.BoundLabelRefinement

/-- `listEq` on bytes is equality. -/
theorem listEq_u8 : ∀ (xs ys : List Std.U8),
    NonosExtraction.Std.listEq core.cmp.PartialEqU8 xs ys = ok (decide (xs = ys))
  | [], [] => rfl
  | [], _ :: _ => rfl
  | _ :: _, [] => rfl
  | x :: xs, y :: ys => by
      simp only [NonosExtraction.Std.listEq, core.cmp.PartialEqU8, liftFun2, bind_tc_ok]
      by_cases h : x = y
      · subst h; simp [listEq_u8 xs ys]
      · simp [h]

theorem slice_eq_array (s : Slice Std.U8) {N : Std.Usize} (a : Array Std.U8 N) :
    Slice.Insts.CoreCmpPartialEqArray.eq core.cmp.PartialEqU8 s a = ok (decide (s.val = a.val)) := by
  unfold Slice.Insts.CoreCmpPartialEqArray.eq
  split
  · rw [listEq_u8]
  · rename_i h; simp only [ok.injEq]; simp; intro e; exact h (by rw [e])

theorem allM_ne_u8 : ∀ (xs ys : List Std.U8), xs.length = ys.length →
    List.allM (fun (p : Std.U8 × Std.U8) => do
        let b ← core.cmp.PartialEqU8.ne p.1 p.2; ok (decide ¬ b = true)) (List.zip xs ys)
      = ok (decide (xs = ys))
  | [], [], _ => rfl
  | x :: xs, y :: ys, h => by
      have ih := allM_ne_u8 xs ys (by simpa using h)
      have hhead : (do let b ← core.cmp.PartialEqU8.ne x y; ok (decide ¬ b = true) : Result Bool)
          = ok (decide (x = y)) := by
        simp [core.cmp.PartialEqU8, liftFun2]
        exact ⟨fun h => by scalar_tac, fun h => h ▸ rfl⟩
      rw [List.zip_cons_cons, List.allM_cons]
      show (do let a ← (do let b ← core.cmp.PartialEqU8.ne (x, y).1 (x, y).2; ok (decide ¬ b = true)); _) = _
      rw [hhead]
      by_cases hxy : x = y
      · subst hxy; simp at ih; simp [ih]
      · simp [hxy]; rfl

theorem array_eq_array {N : Std.Usize} (a b : Array Std.U8 N) :
    core.array.equality.PartialEqArray.eq core.cmp.PartialEqU8 a b = ok (decide (a.val = b.val)) := by
  unfold core.array.equality.PartialEqArray.eq
  have hl : a.length = b.length := by simp
  simp only [hl, if_true]
  have := allM_ne_u8 a.val b.val (by simp)
  simpa using this

/-- `nonos.vault.root.v1` and `wifi/saved-networks`, as the code spells them. -/
def VAULT : List Std.U8 := [110#u8, 111#u8, 110#u8, 111#u8, 115#u8, 46#u8, 118#u8, 97#u8, 117#u8, 108#u8, 116#u8, 46#u8, 114#u8, 111#u8, 111#u8, 116#u8, 46#u8, 118#u8, 49#u8]
def WIFI : List Std.U8 := [119#u8, 105#u8, 102#u8, 105#u8, 47#u8, 115#u8, 97#u8, 118#u8, 101#u8, 100#u8, 45#u8, 110#u8, 101#u8, 116#u8, 119#u8, 111#u8, 114#u8, 107#u8, 115#u8]

/-- `held` is 1 for the vault root, 2 for the saved networks, 0 otherwise. -/
theorem held_eq (label : Slice Std.U8) :
    security.tpm.machine_key.bound_label.held label =
      ok (if label.val = VAULT then 1#u8 else if label.val = WIFI then 2#u8 else 0#u8) := by
  have hvw : VAULT ≠ WIFI := by decide
  unfold security.tpm.machine_key.bound_label.held
  simp only [slice_eq_array, bind_tc_ok]
  have ha : ∀ {n : Std.Usize} (l : List Std.U8) (h : l.length = n.val), (Array.make n l h).val = l := fun _ _ => rfl
  rw [ha, ha]
  change (if decide (label.val = VAULT) = true then _ else _) = _
  by_cases h1 : label.val = VAULT
  · simp [h1]
  · by_cases h2 : label.val = WIFI
    · simp only [h1, decide_false]; simp [show label.val = WIFI from h2, WIFI]
    · simp only [h1, decide_false]; have h2' := h2; simp only [WIFI] at h2'; simp [h2', WIFI]

private theorem lit1 : (1#8#uscalar : Std.U8) = 1#u8 := rfl
private theorem lit2 : (2#8#uscalar : Std.U8) = 2#u8 := rfl
private theorem one_ne_two : (1#u8 : Std.U8) ≠ 2#u8 := by decide

/-- The namespaces each held label is for. -/
def allowed (which : Std.U8) (n : Array Std.U8 32#usize) : Bool :=
  if which = 1#u8 then decide (n.val = security.tpm.machine_key.bound_label.KEYRING_NAMESPACE.val) || decide (n.val = security.tpm.machine_key.bound_label.SHIELD_NAMESPACE.val)
  else if which = 2#u8 then decide (n.val = security.tpm.machine_key.bound_label.NET_CORE_NAMESPACE.val) ||
    decide (n.val = security.tpm.machine_key.bound_label.SETTINGS_NAMESPACE.val) || decide (n.val = security.tpm.machine_key.bound_label.SETUP_WIZARD_NAMESPACE.val)
  else false

theorem may_use_eq (which : Std.U8) (n : Array Std.U8 32#usize) :
    security.tpm.machine_key.bound_label.may_use which n = ok (allowed which n) := by
  unfold security.tpm.machine_key.bound_label.may_use allowed
  split
  · simp only [array_eq_array, bind_tc_ok]; by_cases h : n.val = security.tpm.machine_key.bound_label.KEYRING_NAMESPACE.val <;> simp [h, lit1]
  · simp only [array_eq_array, bind_tc_ok]
    by_cases h : n.val = security.tpm.machine_key.bound_label.NET_CORE_NAMESPACE.val <;> by_cases h' : n.val = security.tpm.machine_key.bound_label.SETTINGS_NAMESPACE.val <;> simp [h, h', lit2, one_ne_two.symm]
  · rename_i h1 h2; simp only [ok.injEq]
    have a1 : which ≠ 1#u8 := by intro e; exact h1 (by rw [e]; rfl)
    have a2 : which ≠ 2#u8 := by intro e; exact h2 (by rw [e]; rfl)
    simp [a1, a2]

theorem to_vec_eq (l : Slice Std.U8) :
    ∃ v, alloc.slice.Slice.to_vec core.clone.CloneU8 l = ok v ∧ v.val = l.val := by
  have h := alloc.slice.Slice.to_vec_spec core.clone.CloneU8 l (by intro x _; rfl)
  obtain ⟨v, hv, he⟩ := WP.spec_imp_exists h
  exact ⟨v, hv, by rw [← he]⟩

theorem ne_prefix (o : Option Std.U8) :
    core.option.Option.Insts.CoreCmpPartialEqOption.ne
      (core.cmp.PartialEqShared core.cmp.PartialEqU8) o (some security.tpm.machine_key.bound_label.BOUND_PREFIX) =
      ok (decide (o ≠ some security.tpm.machine_key.bound_label.BOUND_PREFIX)) := by
  unfold core.option.Option.Insts.CoreCmpPartialEqOption.ne core.option.Option.Insts.CoreCmpPartialEqOption.eq
  rcases o with _ | x <;> simp [core.cmp.PartialEqU8, liftFun2]
  exact ⟨fun h => h ▸ rfl, fun h => by scalar_tac⟩

/-- (1) A held label is derived, byte for byte, only for a namespace listed
    for it. -/
theorem held_listed_gets_label (label : Slice Std.U8) (n : Array Std.U8 32#usize) (w : Std.U8)
    (hw : security.tpm.machine_key.bound_label.held label = ok w) (h0 : w ≠ 0#u8) (ha : allowed w n = true) :
    ∃ v, security.tpm.machine_key.bound_label.bound_label label (some n) = ok (.Ok v) ∧ v.val = label.val := by
  obtain ⟨v, hv, hvv⟩ := to_vec_eq label
  refine ⟨v, ?_, hvv⟩
  unfold security.tpm.machine_key.bound_label.bound_label
  simp only [hw, may_use_eq, ha, hv, bind_tc_ok]
  simp [h0]

/-- (2) A held label for any other caller, or for none, is refused. -/
theorem held_others_refused (label : Slice Std.U8) (ns : Option (Array Std.U8 32#usize)) (w : Std.U8)
    (hw : security.tpm.machine_key.bound_label.held label = ok w) (h0 : w ≠ 0#u8)
    (hn : ∀ n, ns = some n → allowed w n = false) :
    security.tpm.machine_key.bound_label.bound_label label ns = ok (.Err security.tpm.machine_key.bound_label.EPERM) := by
  unfold security.tpm.machine_key.bound_label.bound_label
  simp only [hw, bind_tc_ok]
  rcases ns with _ | n
  · simp [h0]
  · simp [h0, may_use_eq, hn n rfl]

/-- (3) An unbound label nobody holds passes unchanged. -/
theorem unbound_unchanged (label : Slice Std.U8) (ns : Option (Array Std.U8 32#usize))
    (hw : security.tpm.machine_key.bound_label.held label = ok 0#u8) (hp : label.val.head? ≠ some security.tpm.machine_key.bound_label.BOUND_PREFIX) :
    ∃ v, security.tpm.machine_key.bound_label.bound_label label ns = ok (.Ok v) ∧ v.val = label.val := by
  obtain ⟨v, hv, hvv⟩ := to_vec_eq label
  refine ⟨v, ?_, hvv⟩
  unfold security.tpm.machine_key.bound_label.bound_label
  simp only [hw, bind_tc_ok, core.slice.Slice.first, ne_prefix, hv]
  simp [hp]

/-- (4) A bound label: refused without a namespace, refused when longer
    than BOUND_LABEL_MAX, and otherwise the label followed by the caller's
    namespace hash. -/
theorem bound_no_namespace (label : Slice Std.U8)
    (hw : security.tpm.machine_key.bound_label.held label = ok 0#u8) (hp : label.val.head? = some security.tpm.machine_key.bound_label.BOUND_PREFIX) :
    security.tpm.machine_key.bound_label.bound_label label none = ok (.Err security.tpm.machine_key.bound_label.EPERM) := by
  unfold security.tpm.machine_key.bound_label.bound_label
  simp [hw, core.slice.Slice.first, ne_prefix, hp]

theorem extend_eq (v : alloc.vec.Vec Std.U8) (sl : Slice Std.U8) (h : v.length + sl.length ≤ Usize.max) :
    ∃ w, alloc.vec.Vec.extend_from_slice core.clone.CloneU8 v sl = ok w ∧ w.val = v.val ++ sl.val := by
  obtain ⟨s', hs', he⟩ := WP.spec_imp_exists (@Slice.clone_spec _ core.clone.CloneU8.clone sl (by intro x _; rfl))
  unfold alloc.vec.Vec.extend_from_slice
  rw [dif_pos h]
  split
  · rename_i s2 h2; rw [hs'] at h2; cases h2; exact ⟨_, rfl, by simp [he]⟩
  · rename_i e h2; rw [hs'] at h2; cases h2
  · rename_i h2; rw [hs'] at h2; cases h2

theorem bound_max : security.tpm.machine_key.bound_label.BOUND_LABEL_MAX = ok 32#usize := by
  unfold security.tpm.machine_key.bound_label.BOUND_LABEL_MAX security.tpm.machine_key.bound_label.LABEL_MAX
  have := @Usize.sub_spec 64#usize 32#usize (by simp)
  obtain ⟨z, hz, hv⟩ := WP.spec_imp_exists this
  rw [hz]; congr 1; scalar_tac

theorem bound_too_long (label : Slice Std.U8) (n : Array Std.U8 32#usize)
    (hw : security.tpm.machine_key.bound_label.held label = ok 0#u8) (hp : label.val.head? = some security.tpm.machine_key.bound_label.BOUND_PREFIX)
    (hl : 32 < label.length) :
    security.tpm.machine_key.bound_label.bound_label label (some n) = ok (.Err security.tpm.machine_key.bound_label.EINVAL) := by
  unfold security.tpm.machine_key.bound_label.bound_label
  simp only [hw, bind_tc_ok, core.slice.Slice.first, ne_prefix, hp, bound_max]
  have : (Slice.len label) > 32#usize := by scalar_tac
  simp [this]

theorem bound_appends (label : Slice Std.U8) (n : Array Std.U8 32#usize)
    (hw : security.tpm.machine_key.bound_label.held label = ok 0#u8) (hp : label.val.head? = some security.tpm.machine_key.bound_label.BOUND_PREFIX)
    (hl : label.length ≤ 32) :
    ∃ v, security.tpm.machine_key.bound_label.bound_label label (some n) = ok (.Ok v) ∧ v.val = label.val ++ n.val := by
  obtain ⟨v, hv, hvv⟩ := to_vec_eq label
  unfold security.tpm.machine_key.bound_label.bound_label
  simp only [hw, bind_tc_ok, core.slice.Slice.first, ne_prefix, hp, bound_max, hv]
  have hnot : ¬ (Slice.len label) > 32#usize := by scalar_tac
  simp only [hnot, if_false, lift]
  have hz : (0#u8 != 0#u8) = false := by decide
  obtain ⟨w, hw', hwv⟩ := extend_eq v n.to_slice (by have := v.property; have := hvv; scalar_tac)
  refine ⟨w, ?_, ?_⟩
  · simp only [hz, Bool.false_eq_true, if_false, bind_tc_ok, hw']; simp
  · rw [hwv, hvv]; rfl

#print axioms listEq_u8
#print axioms slice_eq_array
#print axioms allM_ne_u8
#print axioms array_eq_array
#print axioms held_eq
#print axioms may_use_eq
#print axioms to_vec_eq
#print axioms ne_prefix
#print axioms held_listed_gets_label
#print axioms held_others_refused
#print axioms unbound_unchanged
#print axioms bound_no_namespace
#print axioms extend_eq
#print axioms bound_max
#print axioms bound_too_long
#print axioms bound_appends

end NonosExtraction.BoundLabelRefinement
