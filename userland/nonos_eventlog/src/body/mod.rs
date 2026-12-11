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
//! The typed body of each record kind.

mod agent;
mod byte_enum;
mod engine;
mod engine_agent;
mod flag;
mod kernel;
mod log;
mod machine;
mod owner;
mod peer;
mod receipt;
mod wallet;
mod work;

pub use agent::{Edit, Outcome, Role, TaskClose, TaskOpen};
pub use engine::{EngineReplay, EngineStats, EngineWave};
pub use engine_agent::EngineAgent;
pub use kernel::{CapsuleExit, CapsuleStart, Refusal};
pub use log::Fork;
pub use machine::{BoxRun, ComputeLoad, BOX_KINDS, BOX_KIND_NAMES};
pub use owner::{Command, CommandOp, Permission, SealedApproval};
pub use peer::{Message, PeerVisit};
pub use receipt::{Admission, Receipt};
pub use wallet::{Wallet, WalletOp};
pub use work::{BuildDone, TestRun, TestSealed};
