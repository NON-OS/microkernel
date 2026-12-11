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

extern crate alloc;

pub mod admission_cache;
pub mod attest_doc;
pub mod attest_policy;
pub mod attest_registry;
pub mod boot;
pub mod boot_session;
pub mod capsule_attest;
pub mod capsule_manifest;
pub mod capsule_measure;
pub(crate) mod consent_throttle;
pub mod crypto;
pub mod crypto_capsule;
pub mod dev_grants;
pub mod dev_roots;
pub mod entropy_capsule;
pub mod hardening;
pub mod image_ceiling;
pub mod kernel_attest;
pub mod keyring_capsule;
pub mod local_build;
pub mod market_capsule;
pub mod module_db;
pub mod monitoring;
pub mod nonos_id_cert;
pub mod nonos_trust_anchor;
pub mod observability;
mod periodic;
pub mod policy;
pub mod quantum;
pub mod send_consent;
pub mod tpm;
pub mod workbench;
pub(crate) mod zerostate;

pub use hardening::secure_zero;
pub use monitoring::{audit, log_security_event, AuditSeverity};
pub use observability::is_production_mode;
pub use periodic::run_periodic_checks;
pub use policy::advanced::*;
pub use quantum::pqc::*;
