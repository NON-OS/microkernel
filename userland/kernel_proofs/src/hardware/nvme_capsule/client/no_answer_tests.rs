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

//! A driver that stops answering part way through a request: the transport
//! waits a bounded time for its reply (services/lifecycle reply_wait, a
//! budget of seconds) and gives the request up. The driver's client says so
//! once in plain words and hands the caller a transport failure, which the
//! block layer keeps and a store caller is told as ETIMEDOUT, so the caller
//! is never left waiting.

use super::super::error::DriverNvmeError as E;
use super::transport_err::map_err;
use crate::services::lifecycle::transport::TransportError as T;

#[test]
fn a_driver_that_gave_no_answer_is_a_transport_failure() {
    assert_eq!(map_err(T::TransportFailure), E::TransportFailure);
    assert_eq!(map_err(T::TransportFailure), E::TransportFailure, "said once, the same each time");
}

#[test]
fn the_other_transport_errors_keep_their_meaning() {
    assert_eq!(map_err(T::Dead), E::Dead);
    assert_eq!(map_err(T::Stale), E::Stale);
    assert_eq!(map_err(T::ProtocolMismatch), E::ProtocolMismatch);
}

#[test]
fn the_line_is_plain_words_said_once() {
    let src = include_str!("../../../../../../src/hardware/nvme_capsule/client/transport_err.rs");
    assert!(src.contains("b\"[NVME] the driver gave no answer in time; the request was given up\""));
    assert!(src.contains("if !SAID.swap(true, Ordering::Relaxed)"), "said once a boot");
}

#[test]
fn the_round_trip_maps_through_it_and_its_wait_is_bounded() {
    let trip = include_str!("../../../../../../src/hardware/nvme_capsule/client/transport.rs");
    assert!(trip.contains(".map_err(map_err)?;"));
    assert!(!trip.contains("fn map_err"), "one mapping, not two");
    let wait = include_str!("../../../../../../src/services/lifecycle/transport/round_trip.rs");
    assert!(wait.contains("for round in 0..RECV_YIELDS {"), "a bounded loop");
    assert!(
        wait.contains("if !super::super::reply_wait::pause(round, started_ms, started_ns, mark) {")
    );
    let pause = include_str!("../../../../../../src/services/lifecycle/reply_wait.rs");
    assert!(pause.contains("const SLOW_BUDGET_MS: u64 ="), "a time budget");
}

#[test]
fn a_transport_failure_reaches_a_store_caller_as_a_timeout() {
    let map = include_str!("../../../../../../src/hardware/block_device/map_nvme.rs");
    assert!(map.contains("DriverNvmeError::TransportFailure => BlockDeviceError::TransportFailure"));
    let store = include_str!("../../../../../../src/syscall/microkernel/store_errno.rs");
    assert!(store.contains("B::Stale | B::TransportFailure | B::NotReady => ERRNO_TIMEDOUT"));
}
