/-
  MkJob's decision (src/syscall/microkernel/job_decide.rs), proved on the
  extracted code.

  `authorize` is equal, on every input, to the table in the file's header:
  the caller is a process, the target is the caller's own child, outside the
  caller's thread group and not a foreign guest's thread; an ended child is
  answered with nothing done. So a stop or continue is returned only to the
  target's parent, and only for the target's own thread group. `decode`
  refuses a pid wider than 32 bits and any op but 1 and 2, before anything
  else is looked at.

  These are the code-side half of Formal.Cap.Job's `mayJob`: that model's
  `job_authorized` says a stop flag changes only by a step `mayJob` admits,
  and `authorize_stop_continue` below says the code admits one only when the
  same three facts hold (parent, not a guest, another group).
-/
import NonosExtraction.ModSyscallMicrokernelJobDecide.Refinement
open Aeneas Aeneas.Std Result
set_option linter.unnecessarySeqFocus false
open nonos_m_syscall_microkernel_job_decide
namespace NonosExtraction.JobDecideRefinement

open syscall.microkernel.job_decide in
/-- The table of `job_decide.rs`, written out. -/
def spec (caller : U32) (op : Op) (f : Facts) : core.result.Result Act I64 :=
  if caller = 0#u32 then .Err syscall.microkernel.errnos.ERRNO_PERM
  else if f.parent ≠ some caller then .Err syscall.microkernel.errnos.ERRNO_PERM
  else if f.target_tgid = 0#u32 then .Err syscall.microkernel.errnos.ERRNO_PERM
  else if f.target_tgid = f.caller_tgid then .Err syscall.microkernel.errnos.ERRNO_PERM
  else if f.foreign then .Err syscall.microkernel.errnos.ERRNO_PERM
  else if f.ended then .Ok .Nothing
  else match op with
    | .Stop => .Ok (.Stop f.target_tgid)
    | .Continue => .Ok (.Continue f.target_tgid)

theorem option_ne_u32 (a b : Option U32) :
    core.option.Option.Insts.CoreCmpPartialEqOption.ne core.cmp.PartialEqU32 a b = ok (decide (a ≠ b)) := by
  unfold core.option.Option.Insts.CoreCmpPartialEqOption.ne
    core.option.Option.Insts.CoreCmpPartialEqOption.eq
  rcases a with _ | x <;> rcases b with _ | y <;> simp [liftFun2]
  exact ⟨fun h => h ▸ rfl, fun h => by scalar_tac⟩

/-- `authorize` is the table, on every input. -/
theorem authorize_eq (caller : U32) (op : syscall.microkernel.job_decide.Op)
    (f : syscall.microkernel.job_decide.Facts) :
    syscall.microkernel.job_decide.authorize caller op f = ok (spec caller op f) := by
  unfold syscall.microkernel.job_decide.authorize spec
  simp only [option_ne_u32, bind_tc_ok]
  split_ifs <;> first | rfl | (cases op <;> rfl) | simp_all

/-- Only the target's parent is ever told to stop or continue it, and only for
    a native thread outside the parent's own thread group; the group acted on
    is the target's. -/
theorem authorize_stop_continue (caller : U32) (op : syscall.microkernel.job_decide.Op)
    (f : syscall.microkernel.job_decide.Facts) (a : syscall.microkernel.job_decide.Act)
    (h : syscall.microkernel.job_decide.authorize caller op f = ok (.Ok a))
    (ha : a ≠ .Nothing) :
    caller ≠ 0#u32 ∧ f.parent = some caller ∧ f.foreign = false ∧
      f.target_tgid ≠ f.caller_tgid ∧ f.target_tgid ≠ 0#u32 ∧ f.ended = false ∧
      (a = .Stop f.target_tgid ∨ a = .Continue f.target_tgid) ∧
      (a = .Stop f.target_tgid ↔ op = .Stop) := by
  rw [authorize_eq] at h
  simp only [ok.injEq, spec] at h
  split_ifs at h <;> (try cases op) <;> simp_all
  subst h; simp

/-- Every pid that is not the caller's child gets the same answer, so the
    call says nothing about which pids exist or whose they are. -/
theorem authorize_not_child (caller : U32) (op : syscall.microkernel.job_decide.Op)
    (f : syscall.microkernel.job_decide.Facts) (h : f.parent ≠ some caller) :
    syscall.microkernel.job_decide.authorize caller op f =
      ok (.Err syscall.microkernel.errnos.ERRNO_PERM) := by
  rw [authorize_eq]; unfold spec
  by_cases h0 : caller = 0#u32 <;> simp [h0, h]

theorem lit1_val : ((1#64#uscalar : UScalar .U64)).val = 1 := by rfl
theorem lit2_val : ((2#64#uscalar : UScalar .U64)).val = 2 := by rfl

/-- The arithmetic left once `decode`'s branches are taken. -/
macro "closeDecode" : tactic => `(tactic| first
  | (constructor <;> (try simp [UScalar.cast_val_eq, U32.max] at *) <;> first | rfl | scalar_tac | omega)
  | (simp only [UScalar.val] at *; omega)
  | scalar_tac
  | (constructor <;> scalar_tac)
  | (constructor <;> intro h <;> simp_all [lit1_val, lit2_val]))

/-- `decode` never fails; it accepts a pid that fits 32 bits, unchanged, with
    op 1 (stop) or 2 (continue), and answers everything else `ERRNO_INVAL`. -/
theorem decode_spec (pid op : U64) :
    ∃ r, syscall.microkernel.job_decide.decode pid op = ok r ∧
      (∀ p o, r = .Ok (p, o) → p.val = pid.val ∧
        ((op = 1#u64 ∧ o = .Stop) ∨ (op = 2#u64 ∧ o = .Continue))) ∧
      (∀ e, r = .Err e → e = syscall.microkernel.errnos.ERRNO_INVAL) ∧
      (pid.val ≤ U32.max → (op = 1#u64 ∨ op = 2#u64) → ∃ p o, r = .Ok (p, o)) := by
  unfold syscall.microkernel.job_decide.decode U32.Insts.CoreConvertTryFromU64TryFromIntError.try_from
    core.num.tryFromUScalar
  split_ifs with hp
  · simp only [bind_tc_ok, core.result.Result.map_err, core.result.Result.Insts.CoreOpsTry.branch]
    split <;> rename_i heq
    · refine ⟨_, rfl, ?_, ?_, ?_⟩ <;> simp_all <;> closeDecode
    · refine ⟨_, rfl, ?_, ?_, ?_⟩ <;> simp_all <;> closeDecode
    · refine ⟨_, rfl, ?_, ?_, ?_⟩ <;> simp_all <;> closeDecode
  · simp [core.result.Result.map_err, core.result.Result.Insts.CoreOpsTry.branch,
      syscall.microkernel.job_decide.decode.closure.Insts.CoreOpsFunctionFnOnceTupleTryFromIntErrorI64.call_once,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual]
    intro h; exact absurd h (by simpa [U32.max] using hp)

#print axioms authorize_eq
#print axioms authorize_stop_continue
#print axioms authorize_not_child
#print axioms decode_spec

end NonosExtraction.JobDecideRefinement
