// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The wallet's save, run whole against a store that keeps a file only for
//! the program that made it, as vfs does.

#[path = "../../../../capsule_wallet_nonos/src/wallet/vault/answer.rs"]
mod answer;
#[path = "../../../../capsule_wallet_nonos/src/wallet/vault/path.rs"]
mod path;
#[path = "../../../../capsule_wallet_nonos/src/wallet/vault/persist.rs"]
mod persist;
#[path = "../../../../capsule_wallet_nonos/src/wallet/vault/save.rs"]
mod save;
#[path = "../../../../capsule_wallet_nonos/src/wallet/vault/save_ops.rs"]
mod save_ops;
mod tests;
#[path = "../../../../capsule_wallet_nonos/src/wallet/vault/unsealed.rs"]
mod unsealed;
mod vfs;
