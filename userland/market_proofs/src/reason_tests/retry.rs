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

//! What the system lacks offers no Retry; a partial package, an unknown stop and a refusal do.

use nonos_market_proto::reason;
use nonos_market_proto::reason::*;

use crate::store::progress::Progress;

#[test]
fn what_the_system_lacks_offers_no_retry() {
    for code in [
        WHY_BOOT_OFFLINE,
        WHY_TOO_LARGE,
        WHY_NO_MIRROR,
        WHY_NO_KEYRING,
        WHY_MODEL_UNKNOWN,
        WHY_MODEL_UNKEPT,
        WHY_MODEL_TOO_LARGE,
        WHY_NOT_RUN,
        WHY_REFUSED,
        WHY_NOT_ON_MIRROR,
    ] {
        assert!(!reason(code).retry, "code {code}");
        assert_eq!(Progress::Failed(code).button(true), b"Details", "code {code}");
    }
}

#[test]
fn a_file_the_mirror_lacks_is_no_fault_of_the_machine() {
    let said = reason(WHY_NOT_ON_MIRROR);
    assert!(!said.retry, "no Retry loop: asking again at once finds it missing again");
    assert!(said.line.starts_with("The NØNOS mirror does not have this app yet"));
    assert!(said.line.contains("Nothing is wrong with this machine"));
    assert_ne!(said.line, reason(WHY_PACKAGE).line);
}

/// python3, cc, cargo and go on a machine whose stick did not carry them
/// and with no network: once said as a download that broke.
#[test]
fn a_program_not_here_yet_says_it_needs_the_network_once() {
    let said = reason(WHY_NOT_HERE_YET);
    assert!(said.retry, "once connected, asking again can work");
    assert!(said.line.starts_with("It is not on this machine yet"));
    assert!(said.line.contains("comes over the network once"));
    assert_ne!(said.line, reason(WHY_PACKAGE).line);
    assert_eq!(Progress::Failed(WHY_NOT_HERE_YET).button(true), b"Retry");
}

#[test]
fn a_package_that_did_not_land_whole_is_a_failure_with_a_retry() {
    let p = Progress::Failed(WHY_PARTIAL);
    assert!(p != Progress::Installed && p.retryable());
    assert!(reason(WHY_PARTIAL).line.contains("none of it was kept"));
}

#[test]
fn an_unknown_stop_and_a_refusal_may_be_retried() {
    assert!(reason(0).retry && reason(200).retry);
    assert!(Progress::Refused.retryable());
    assert_eq!(Progress::Refused.button(false), b"Retry");
}
