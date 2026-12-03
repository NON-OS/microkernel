/-
  Raw network capabilities outside a lab build
  (src/kernel_core/process_spawn/capsule_spawn/runner/lab_net.rs), proved
  on the extracted code. profile_gate::caps applies `spawn_lab_mask` to
  every spawn's install and grant bound.

  - raw_net_bits: RAW_NET is exactly bits 46 (RawNetInject) and 47
    (RawNetCapture).
  - lab_keeps: in a lab build the mask is the identity.
  - off_clears_raw: outside a lab build, no spawned process can hold bit 46
    or 47, whatever it asked for.
  - off_keeps_rest: outside a lab build, every other bit is left as asked.
-/
import NonosExtraction.ModKernelCoreProcessSpawnCapsuleSpawnRunnerLabNet.Funs
open Aeneas Aeneas.Std Result
open nonos_m_kernel_core_process_spawn_capsule_spawn_runner_lab_net
namespace NonosExtraction.LabNetRefinement

private theorem shl46 : (1#u64 <<< 46#i32 : Result Std.U64) = ok 70368744177664#u64 := rfl
private theorem shl47 : (1#u64 <<< 47#i32 : Result Std.U64) = ok 140737488355328#u64 := rfl

theorem raw_net_bits :
    kernel_core.process_spawn.capsule_spawn.runner.lab_net.RAW_NET =
      ok (70368744177664#u64 ||| 140737488355328#u64) := by
  unfold kernel_core.process_spawn.capsule_spawn.runner.lab_net.RAW_NET
  simp only [shl46, shl47, bind_tc_ok]

theorem lab_keeps (r : Std.U64) :
    kernel_core.process_spawn.capsule_spawn.runner.lab_net.spawn_lab_mask r true = ok r := by
  simp [kernel_core.process_spawn.capsule_spawn.runner.lab_net.spawn_lab_mask]

theorem off_eq (r : Std.U64) :
    kernel_core.process_spawn.capsule_spawn.runner.lab_net.spawn_lab_mask r false =
      ok (r &&& ~~~(70368744177664#u64 ||| 140737488355328#u64)) := by
  simp [kernel_core.process_spawn.capsule_spawn.runner.lab_net.spawn_lab_mask, raw_net_bits, lift]

/-- The bit `i` of the mask's result, outside a lab build: as asked, except
    46 and 47, which are always clear. -/
theorem off_bit (r : Std.U64) (i : Nat) :
    ∃ m, kernel_core.process_spawn.capsule_spawn.runner.lab_net.spawn_lab_mask r false = ok m ∧
      m.bv.getLsbD i = (r.bv.getLsbD i && !(i == 46 || i == 47)) := by
  refine ⟨_, off_eq r, ?_⟩
  show (r.bv &&& ~~~((70368744177664#64) ||| (140737488355328#64))).getLsbD i = _
  have h46 : (70368744177664#64 : BitVec 64) = BitVec.twoPow 64 46 := by decide
  have h47 : (140737488355328#64 : BitVec 64) = BitVec.twoPow 64 47 := by decide
  rw [h46, h47]
  simp only [BitVec.getLsbD_and, BitVec.getLsbD_not, BitVec.getLsbD_or, BitVec.getLsbD_twoPow]
  by_cases hi : i < 64
  · by_cases a : i = 46 <;> by_cases b : i = 47 <;> simp_all
  · simp [hi, BitVec.getLsbD_of_ge r.bv i (by omega)]

/-- Outside a lab build no spawned process holds RawNetInject or
    RawNetCapture, whatever it asked for. -/
theorem off_clears_raw (r : Std.U64) :
    ∃ m, kernel_core.process_spawn.capsule_spawn.runner.lab_net.spawn_lab_mask r false = ok m ∧
      m.bv.getLsbD 46 = false ∧ m.bv.getLsbD 47 = false := by
  obtain ⟨m, h, h46⟩ := off_bit r 46
  obtain ⟨m', h', h47⟩ := off_bit r 47
  rw [h] at h'; cases h'
  refine ⟨m, h, ?_, ?_⟩
  · rw [h46]; cases r.bv.getLsbD 46 <;> rfl
  · rw [h47]; cases r.bv.getLsbD 47 <;> rfl

/-- And every other bit stays as asked. -/
theorem off_keeps_rest (r : Std.U64) (i : Nat) (h46 : i ≠ 46) (h47 : i ≠ 47) :
    ∃ m, kernel_core.process_spawn.capsule_spawn.runner.lab_net.spawn_lab_mask r false = ok m ∧
      m.bv.getLsbD i = r.bv.getLsbD i := by
  obtain ⟨m, h, hb⟩ := off_bit r i
  exact ⟨m, h, by simp [hb, h46, h47]⟩

#print axioms raw_net_bits
#print axioms lab_keeps
#print axioms off_eq
#print axioms off_bit
#print axioms off_clears_raw
#print axioms off_keeps_rest

end NonosExtraction.LabNetRefinement
