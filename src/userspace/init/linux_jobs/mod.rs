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

//! Work a capsule asks the Linux personality to do, performed by init: an
//! install once the market vouches for it, or a run of what was installed.

mod box_of;
mod detail;
mod direct;
mod evict;
mod install;
mod installed;
mod order;
mod queue;
mod run;
mod run_waiting;
mod served;
mod served_rule;
mod service;
mod setup_rule;
mod stage;
mod status;
mod vouched;
mod why;

pub(crate) use detail::{
    copying as install_copying, copying_now as install_copying_now, read as install_detail,
    tell as install_tell, MAX as INSTALL_DETAIL_MAX,
};
pub(crate) use queue::{
    has_pending, request_install, request_quiet_run, request_run, request_served_run,
    request_uninstall,
};
pub(crate) use run_waiting::run_waiting;
pub(crate) use served::Served;
pub(crate) use service::service;
pub(crate) use status::{ended as install_ended, get as install_stage, Stage};
