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

//! What the OS sends to the NOX work contracts (abi/NOX_WORK_V1.md), built
//! once and shared by the wallet, app.store and the agents: the ids, the
//! words of a Listing, a Registration and a Statement (the last signed
//! through the keyring typed-data entry 4), the calldata of the calls a
//! machine and a buyer make, the sealed-tests calls and the Sealed log a
//! juror reads, and the NEVL wallet record of each. Pure and no_std; hashes are injected.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod abi;
pub mod bond_calls;
pub mod bond_reattest;
pub mod calls;
pub mod files;
pub mod jury_calls;
pub mod jury_duty;
pub mod jury_judge;
pub mod jury_plan;
pub mod jury_step;
pub mod jury_view;
pub mod jury_vote;
pub mod listing;
pub mod machine;
pub mod nevl;
pub mod quoted;
pub mod registration;
pub mod sealed;
pub mod statement;
pub mod v12_calls;
pub mod v12_ids;
pub mod vault;

pub use bond_calls::{bond_register, BondPosture, BondRegistration};
pub use bond_reattest::{bond_reattest, BondReattest};
pub use calls::{buy, buy_escrowed, claim_bounty, list, register, register_bound};
pub use jury_duty::{duty_allows, Duty, Tx};
pub use jury_judge::{judge, Bounty, Claim, Judged, Runner, Seal, SEAL_FAILED};
pub use jury_plan::{audit_seed, draw_seed, Seed};
pub use jury_step::{step, step_call, Step};
pub use jury_view::{decision_read, panel_read, Decision, Panel};
pub use jury_vote::{claims_vote, vote_salt};
pub use listing::Listing;
pub use machine::{machine_id_at, machine_id_read, quote_nonce, verdicts_behind, MACHINE_ID_OF};
pub use nevl::{wallet_body, WalletOp};
pub use quoted::{signature_rs, DocFields, Quoted};
pub use registration::{Posture, Registration};
pub use sealed::{seal, set_seal_key, Sealed, SEALED_TOPIC};
pub use statement::Statement;
pub use v12_ids::{anchor_id, proof_bounty_id, proof_commit};
pub use vault::{open_vault, seal_vault, vault_commit, Vault, VaultWrong};
