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

mod allowance_callers;
mod callers;
mod decode;
mod distinct;
mod encode;
mod errno;
mod gated;
mod gitcred_callers;
mod lock_callers;
mod ops;
mod retired;
mod roots_callers;
mod types;
mod types_guard;

pub use allowance_callers::allowance_may_ask;
pub use callers::{may_ask, CREATORS};
pub use decode::decode_request;

pub use encode::encode_response;
pub use errno::{EACCES, EBUSY, EINPROGRESS, EINVAL, ENODEV, ENOENT, ENOSPC, ESTALE};
pub use gated::wallet_only;
pub use gitcred_callers::gitcred_may_ask;
pub use lock_callers::lock_may_ask;
pub use retired::retired;
pub use roots_callers::roots_may_ask;
pub use types::{
    Request, KERNEL_REPLY_ENDPOINT, OP_BACKUP_CHECK, OP_BACKUP_OPEN, OP_BACKUP_POLL,
    OP_BACKUP_SEAL, OP_BACKUP_TAKE, OP_COUNT, OP_DELETE, OP_HISTORY_KEY, OP_LIST,
    OP_LIST_WALLET_RAILS, OP_LOCK, OP_METADATA, OP_RETRIEVE, OP_SHIELD_MATERIAL, OP_SHIELD_OPEN,
    OP_SHIELD_SEAL, OP_SIGN_NOX_STAKE, OP_SIGN_NOX_STAKE_APPROVE, OP_SIGN_NOX_STAKE_LOCKED,
    OP_SIGN_NOX_UNSTAKE, OP_SIGN_TX, OP_SIGN_TYPED_DATA, OP_STORE, OP_UNLOCK, OP_VAULT_OPEN,
    OP_VAULT_SEAL, OP_WALLET_ADDRESS, OP_WALLET_ADDRESSES, OP_WALLET_DERIVE, OP_WALLET_EXPORT,
    OP_WALLET_GENERATE, OP_WALLET_GENERATE_HD, OP_WALLET_IMPORT, OP_WALLET_RECOVER,
};
