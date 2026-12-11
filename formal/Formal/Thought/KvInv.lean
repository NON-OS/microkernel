/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The invariant of the page rule (Kv.lean) holds from `init` and is kept by
every call: the share count of a page is how many times the thoughts name
it, the free list is exactly the pages of the pool no thought names, each
once, no thought names a page twice, every page named is in the pool, and
no count passes `MAX_SHARE` (so the u16 never wraps). A refused call
returns the state unchanged by construction.

- init_inv, spawn_inv, fork_inv: KvInv/Base.lean;
- write_inv: KvInv/Write.lean;
- append_inv: KvInv/Append.lean.
-/
import Formal.Thought.KvInv.Base
import Formal.Thought.KvInv.Write
import Formal.Thought.KvInv.Append
