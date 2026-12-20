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

//! A codec that stopped answering, put right as a sleep is: the stream
//! stopped, the controller suspended and resumed (`setup::suspend`,
//! `setup::resume`), and a stream that was playing started again from the
//! top of its ring. Linux resets the link for the same reason when verbs
//! time out (`azx_rirb_get_response`, `bus->response_reset`).

use super::stream::Stream;
use crate::error::reason;
use crate::server::handlers::stream::{start, stop};
use crate::setup::{resume, suspend, Driver, Line};

pub(super) fn codec_reset(d: &mut Driver, st: &mut Stream) {
    let was = st.running;
    stop(d, &mut st.q, &mut st.running);
    let _ = suspend(d);
    let outcome = match resume(d) {
        Ok(()) if !was || start(d, &mut st.running) => "done",
        Ok(()) => "the stream did not start again",
        Err(e) => reason(e),
    };
    if st.running {
        st.rf.reset();
    } else if was {
        st.rf.report();
    }
    Line::new("[HDA] codec stopped answering; controller reset: ").s(outcome).emit();
}
