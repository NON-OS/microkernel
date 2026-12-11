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

//! A stand-in for `started` in capsule_payment/src/handlers/channel_ops.rs.
//! On the device it starts the job in the job table and answers its id; here
//! the job is kept in the stand-in table, numbered from 1, and the reply is
//! framed the same way: the job id, or the refusal as the status.

use alloc::vec::Vec;

use nonos_nox_meter::flow::Work as Job;
use nonos_payment_proto::job_id;

use crate::jobs::Work;
use crate::meter::Meter;
use crate::server::Call;

pub(super) fn started(
    work: &mut Work,
    _meter: &mut Meter,
    job: Result<Job, i32>,
    req: &Call<'_>,
) -> Vec<u8> {
    let r = job.map(|j| {
        work.started.push((req.sender, j));
        u32::try_from(work.started.len()).unwrap_or(u32::MAX)
    });
    req.result(r.map(|id| job_id(id).to_vec()))
}
