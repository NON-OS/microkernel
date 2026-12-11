/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The header decoder of the NEVL log, on the code extracted from
userland/nonos_eventlog (abi/event_log.md §1): the same files the City reads
every log with, mounted by path into verification/extraction/nevl.
-/

import NonosExtraction.Nevl

open Aeneas Aeneas.Std Result
open nonos_nevl

set_option linter.hashCommand false
set_option maxRecDepth 100000

namespace NonosExtraction.Nevl

/-! ### The forwarding function adds nothing -/

theorem the_header_decode_wrapper_is_its_method (input : Slice Std.U8) :
    header_decode input = header.LogHeader.decode input := rfl

/-! ### A log too short for its header is refused as truncated -/

/-- Fewer than the 32 bytes of the header: the decoder refuses the log as
    `Truncated`, and reads nothing past the end. -/
theorem a_log_shorter_than_its_header_is_truncated (input : Slice Std.U8)
    (h : input.length < 32) :
    header_decode input = ok (core.result.Result.Err error.LogError.Truncated) := by
  unfold header_decode header.LogHeader.decode
  simp only [core.slice.Slice.get,
    core.slice.index.SliceIndexRangeToUsizeSlice.get, header.HEADER_LEN]
  have : ¬ (32 ≤ input.val.length) := by
    have := h; simp only [Slice.length] at this; omega
  simp [this]

/-! ### Axiom profile -/

#print axioms NonosExtraction.Nevl.the_header_decode_wrapper_is_its_method
#print axioms NonosExtraction.Nevl.a_log_shorter_than_its_header_is_truncated

end NonosExtraction.Nevl
