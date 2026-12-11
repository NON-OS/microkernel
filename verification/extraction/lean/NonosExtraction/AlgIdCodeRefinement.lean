/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The signature-algorithm byte, on the extracted code of
`src/crypto/asymmetric/alg_id/types.rs`.

A signed object names its algorithm in one byte. The theorems:

- `from_u8` reads back what `as_u8` wrote, for every algorithm;
- `from_u8` accepts exactly the bytes 1 to 4 and refuses every other byte as
  `Unknown` with that byte, so no unlisted algorithm is ever chosen.
Neither fails.
-/

import NonosExtraction.ModCryptoAsymmetricAlgIdTypes.Funs

open Aeneas Aeneas.Std Result
open nonos_m_crypto_asymmetric_alg_id_types

set_option linter.hashCommand false

namespace NonosExtraction.AlgIdCode

/-- **The byte round-trips.** -/
theorem from_u8_reads_as_u8 (a : crypto.asymmetric.alg_id.types.AlgId) :
    ∃ b, crypto.asymmetric.alg_id.types.AlgId.as_u8 a = ok b ∧
      crypto.asymmetric.alg_id.types.AlgId.from_u8 b = ok (.Ok a) := by
  cases a <;> exact ⟨_, rfl, rfl⟩

/-- **Only bytes 1 to 4 name an algorithm.** -/
theorem from_u8_accepts_one_to_four (b : Std.U8) :
    (1 ≤ b.val ∧ b.val ≤ 4 → ∃ a, crypto.asymmetric.alg_id.types.AlgId.from_u8 b = ok (.Ok a)) ∧
    (¬ (1 ≤ b.val ∧ b.val ≤ 4) →
      crypto.asymmetric.alg_id.types.AlgId.from_u8 b = ok (.Err (.Unknown b))) := by
  unfold crypto.asymmetric.alg_id.types.AlgId.from_u8
  split
  · exact ⟨fun _ => ⟨_, rfl⟩, fun hn => absurd (by decide) hn⟩
  · exact ⟨fun _ => ⟨_, rfl⟩, fun hn => absurd (by decide) hn⟩
  · exact ⟨fun _ => ⟨_, rfl⟩, fun hn => absurd (by decide) hn⟩
  · exact ⟨fun _ => ⟨_, rfl⟩, fun hn => absurd (by decide) hn⟩
  · rename_i n1 n2 n3 n4
    have v1 : b.val ≠ 1 := fun e => n1 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    have v2 : b.val ≠ 2 := fun e => n2 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    have v3 : b.val ≠ 3 := fun e => n3 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    have v4 : b.val ≠ 4 := fun e => n4 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    exact ⟨fun h => absurd h (by omega), fun _ => rfl⟩

#print axioms NonosExtraction.AlgIdCode.from_u8_reads_as_u8
#print axioms NonosExtraction.AlgIdCode.from_u8_accepts_one_to_four

end NonosExtraction.AlgIdCode
