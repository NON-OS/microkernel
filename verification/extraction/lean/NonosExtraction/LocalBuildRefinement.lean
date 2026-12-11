/-
  What a capsule built on this machine may hold, and what a manifest
  installs, proved on the extracted kernel code: the local-build admission
  rule (src/security/local_build/rules_admit.rs), the installed-capabilities
  rule (src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound_rule.rs)
  and the admission kind (src/security/capsule_measure/kind.rs).

  - installed_spec: `installed_bits required optional granted` never fails
    and is `required ||| (optional &&& granted)`.
  - installed_within_ceiling: whatever is granted, what is installed lies
    within any ceiling that holds the manifest required and optional
    bits.
  - local_admit_within_ceiling: `local_admit` never fails, and a start it
    admits is a local build whose capabilities lie within LOCAL_CEILING
    (execution, IPC, memory and files: no network, spawn, debug, hardware
    or graphics bit) and within those of the caller.
  - local_kind: a trailer taken by the local-build tag is kind LOCAL_BUILD
    (4), whatever root took it, and never VENDOR (1).
-/
import NonosExtraction.ModSecurityLocalBuildRulesAdmit.Funs
import NonosExtraction.ModKernelCoreProcessSpawnCapsuleSpawnFromVfsLoadBoundRule.Funs
import NonosExtraction.ModSecurityCapsuleMeasureKind.Funs
open Aeneas Aeneas.Std Result
namespace NonosExtraction.LocalBuildRefinement

open nonos_m_kernel_core_process_spawn_capsule_spawn_from_vfs_load_bound_rule in
theorem installed_spec (required optional granted : Std.U64) :
    kernel_core.process_spawn.capsule_spawn.from_vfs.load.bound_rule.installed_bits
      required optional granted = ok (required ||| (optional &&& granted)) := by
  simp [kernel_core.process_spawn.capsule_spawn.from_vfs.load.bound_rule.installed_bits, lift]

/-- The ceiling rule on bit-vectors: within a ceiling, so is any part. -/
theorem bv_within (r o g c : BitVec 64) (h : (r ||| o) &&& ~~~c = 0#64) :
    (r ||| (o &&& g)) &&& ~~~c = 0#64 := by
  ext i hi
  have := congrArg (fun x : BitVec 64 => x.getLsbD i) h
  simp only [BitVec.getLsbD_and, BitVec.getLsbD_or, BitVec.getLsbD_not, BitVec.getLsbD_zero] at this
  simp only [BitVec.getElem_and, BitVec.getElem_or, BitVec.getElem_not, BitVec.getElem_zero]
  simp_all
  cases hr : r[i] <;> cases ho : o[i] <;> cases hc : c[i] <;> simp_all

open nonos_m_kernel_core_process_spawn_capsule_spawn_from_vfs_load_bound_rule in
theorem installed_within_ceiling (required optional granted ceiling : Std.U64)
    (hman : ((required ||| optional) &&& ~~~ceiling).bv = 0#64) :
    ∃ x, kernel_core.process_spawn.capsule_spawn.from_vfs.load.bound_rule.installed_bits
        required optional granted = ok x ∧ (x &&& ~~~ceiling).bv = 0#64 := by
  refine ⟨_, installed_spec required optional granted, ?_⟩
  have h := bv_within required.bv optional.bv granted.bv ceiling.bv (by simpa using hman)
  simpa using h

-- The capability bits as the extracted constants compute them.
theorem sh0 : (1#u64 <<< 0#i32 : Result Std.U64) = ok 1#u64 := by rfl
theorem sh3 : (1#u64 <<< 3#i32 : Result Std.U64) = ok 8#u64 := by rfl
theorem sh4 : (1#u64 <<< 4#i32 : Result Std.U64) = ok 16#u64 := by rfl
theorem sh6 : (1#u64 <<< 6#i32 : Result Std.U64) = ok 64#u64 := by rfl
theorem sh44 : (1#u64 <<< 44#i32 : Result Std.U64) = ok 17592186044416#u64 := by rfl

open nonos_m_security_local_build_rules_admit in
theorem local_admit_within_ceiling (local_build : Bool) (requested caller : Std.U64) :
    ∃ r, security.local_build.rules_admit.local_admit local_build requested caller = ok r ∧
      ∀ c, r = core.result.Result.Ok c →
        local_build = true ∧ c = requested ∧ (c.bv &&& ~~~0x59#64) = 0#64 ∧
          (c.bv &&& ~~~caller.bv) = 0#64 := by
  unfold security.local_build.rules_admit.local_admit
  simp only [global_simps, lift, sh0, sh3, sh4, sh6, sh44, bind_tc_ok]
  by_cases hl : local_build <;> simp only [hl, ↓reduceIte, Bool.false_eq_true]
  · by_cases hs : caller &&& 17592186044416#u64 = 0#u64 <;> simp only [hs, ↓reduceIte]
    · exact ⟨_, rfl, by simp⟩
    · by_cases hc : (requested &&& ~~~(1#u64 ||| 8#u64 ||| 16#u64 ||| 64#u64) != 0#u64) = true <;>
        simp only [hc, ↓reduceIte]
      · exact ⟨_, rfl, by simp⟩
      · by_cases hk : (requested &&& ~~~caller != 0#u64) = true <;> simp only [hk, ↓reduceIte]
        · exact ⟨_, rfl, by simp⟩
        · refine ⟨_, rfl, ?_⟩
          intro c hc'
          simp only [core.result.Result.Ok.injEq] at hc'
          subst hc'
          simp only [bne_iff_ne, ne_eq, Decidable.not_not] at hc hk
          refine ⟨by simp_all, rfl, ?_, ?_⟩
          · have := congrArg UScalar.bv hc; simpa using this
          · have := congrArg UScalar.bv hk; simpa using this
  · exact ⟨_, rfl, by simp⟩

open nonos_m_security_capsule_measure_kind in
theorem local_kind (vendor : Bool) :
    security.capsule_measure.kind.kind false true vendor = ok 4#u8 ∧
      security.capsule_measure.kind.kind false true vendor ≠ ok 1#u8 := by
  simp [security.capsule_measure.kind.kind, global_simps]

#print axioms NonosExtraction.LocalBuildRefinement.installed_spec
#print axioms NonosExtraction.LocalBuildRefinement.bv_within
#print axioms NonosExtraction.LocalBuildRefinement.installed_within_ceiling
#print axioms NonosExtraction.LocalBuildRefinement.local_admit_within_ceiling
#print axioms NonosExtraction.LocalBuildRefinement.local_kind
end NonosExtraction.LocalBuildRefinement
