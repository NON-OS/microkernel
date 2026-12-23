// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

mod approvals;
mod authorize;
mod consts;
mod define;
mod floor;
mod floor_cmd;
mod floor_seq;
mod increment;
mod name_check;
mod old_pair;
mod pair;
mod pair_cmd;
mod pair_read;
mod pair_state;
mod pcr4;
mod pcr4_note;
mod policy_cmd;
mod policy_digest;
mod policy_key;
mod read;
mod selftest;
mod settings;
mod settings_lock;
mod settings_mac;
mod settings_mark;
pub(super) mod submit;
mod wire;

pub use approvals::Approvals;
pub use authorize::Policy;
pub use consts::RC_NO_TPM;
pub use floor::{commit_floor, read_floor, read_pcr4, start_drive_floors, BaseDeleted};
pub use pair_state::PairState;
pub use pcr4_note::pcr4_note;
pub use policy_key::release_policy;
pub use selftest::tpm_counter_selftest;
pub use settings::{
    begin_saves, close_settings, count_save, floor_kept, floor_state, mark_saved, save_counter,
    saved_mark, seal_settings,
};
pub use settings_lock::Lock;
pub use settings_mark::Mark;
