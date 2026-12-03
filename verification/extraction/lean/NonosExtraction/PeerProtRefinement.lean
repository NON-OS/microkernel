/-
  W^X for a supervisor's request on its guest's pages
  (src/process/foreign/peer_prot.rs), proved on the extracted code.

  `wx_refused prot` is true exactly when `prot` asks for both PROT_WRITE
  (bit 0) and PROT_EXEC (bit 1), whatever its other bits, LAZY and PROT_NONE
  among them. MkPeerMap and MkPeerProtect refuse with ERRNO_INVAL whenever it
  is true, before any state changes; that call is in the syscalls, outside
  this file, and kernel_proofs pins it there.
-/
import NonosExtraction.ModProcessForeignPeerProt.Funs
open Aeneas Aeneas.Std Result
open nonos_m_process_foreign_peer_prot
namespace NonosExtraction.PeerProtRefinement

private theorem shl0 : (1#u64 <<< 0#i32 : Result Std.U64) = ok 1#u64 := rfl
private theorem shl1 : (1#u64 <<< 1#i32 : Result Std.U64) = ok 2#u64 := rfl
private theorem shl2 : (1#u64 <<< 2#i32 : Result Std.U64) = ok 4#u64 := rfl

/-- The three protection bits are bits 0, 1 and 2. -/
theorem prot_bits :
    process.foreign.peer_prot.PROT_WRITE = ok 1#u64 ∧
    process.foreign.peer_prot.PROT_EXEC = ok 2#u64 ∧
    process.foreign.peer_prot.PROT_NONE = ok 4#u64 :=
  ⟨by unfold process.foreign.peer_prot.PROT_WRITE; exact shl0,
   by unfold process.foreign.peer_prot.PROT_EXEC; exact shl1,
   by unfold process.foreign.peer_prot.PROT_NONE; exact shl2⟩

/-- `wx_refused` never fails, and refuses exactly a request with both the
    write bit and the execute bit set, whatever its other bits. -/
theorem wx_refused_iff (prot : Std.U64) :
    process.foreign.peer_prot.wx_refused prot =
      ok (decide (prot &&& 1#u64 ≠ 0#u64 ∧ prot &&& 2#u64 ≠ 0#u64)) := by
  unfold process.foreign.peer_prot.wx_refused
  simp only [prot_bits.1, prot_bits.2.1, lift, bind_tc_ok]
  by_cases h1 : prot &&& 1#u64 = 0#u64 <;> by_cases h2 : prot &&& 2#u64 = 0#u64 <;> simp [h1, h2]

/-- In particular a request carrying both bits is refused, whatever else it
    carries. -/
theorem wx_always_refused (prot : Std.U64)
    (hw : prot &&& 1#u64 ≠ 0#u64) (hx : prot &&& 2#u64 ≠ 0#u64) :
    process.foreign.peer_prot.wx_refused prot = ok true := by
  rw [wx_refused_iff]; simp [hw, hx]

/-- And a request missing either bit is not. -/
theorem wx_only_refused (prot : Std.U64)
    (h : prot &&& 1#u64 = 0#u64 ∨ prot &&& 2#u64 = 0#u64) :
    process.foreign.peer_prot.wx_refused prot = ok false := by
  rw [wx_refused_iff]; rcases h with h | h <;> simp [h]

#print axioms prot_bits
#print axioms wx_refused_iff
#print axioms wx_always_refused
#print axioms wx_only_refused

end NonosExtraction.PeerProtRefinement
