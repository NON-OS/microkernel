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

//! Security monitoring: the audit log, re-exporting its entry points and
//! types.

// Capability/security audit ring is on the trusted path: syscall
// namespace enforcement, seccomp logging, process isolation events.
// Stays unconditional.
pub mod audit;

pub use audit::{
    audit_event, clear_audit_log, get_audit_log, init as audit_init, log_security_event,
    log_security_violation, AuditEvent, AuditSeverity, SecurityAuditEvent,
};
