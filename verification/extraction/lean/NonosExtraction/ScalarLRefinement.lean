/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


The group order L of src/crypto/asymmetric/ed25519/scalar/constants.rs, on
the extracted code: its bytes are `Lbytes` of
formal/Formal/Crypto/Ed25519Verify/Scalar.lean, so the number they read as is
L (`l_is_l`). `ScGeRefinement.lean` takes these bytes as the premise of
`sc_ge_below_l`.
-/

import NonosExtraction.ModCryptoAsymmetricEd25519ScalarConstants.Funs
import Formal.Crypto.Ed25519Verify.Scalar

open Aeneas Aeneas.Std
open nonos_m_crypto_asymmetric_ed25519_scalar_constants

set_option linter.hashCommand false

namespace NonosExtraction.ScalarL

open Formal.Crypto.Ed25519Verify

theorem l_bytes :
    crypto.asymmetric.ed25519.scalar.constants.L.val.map (·.val) = Lbytes := by
  simp [crypto.asymmetric.ed25519.scalar.constants.L, Lbytes, Array.make]

theorem l_is_l :
    le (crypto.asymmetric.ed25519.scalar.constants.L.val.map (·.val)) = L := by
  rw [l_bytes, le_Lbytes]

#print axioms l_bytes
#print axioms l_is_l

end NonosExtraction.ScalarL
