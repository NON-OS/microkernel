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

//! A battery the firmware would not let be read, in words a person reads:
//! its _STA did not answer, or it is there and neither _BIX nor _BIF gave
//! what it holds, or its _BST gave no charge. Each is said once while it
//! lasts, since a battery that cannot be read is read again soon
//! (`retry`) and would otherwise be a line at every try; once every cause
//! has cleared, one line says the battery reads again. Pure: the host
//! proofs mount this file as it is.

pub(crate) const STA: u8 = 1 << 0;
pub(crate) const INFO: u8 = 1 << 1;
pub(crate) const STATUS: u8 = 1 << 2;
pub(crate) const ALL: [u8; 3] = [STA, INFO, STATUS];

/// What cannot be read now, as bits. A battery whose _STA faulted is not
/// asked for anything else this time: what it last said stands.
pub(crate) fn unread(sta_faulted: bool, present: bool, info: bool, status: bool) -> u8 {
    match (sta_faulted, present) {
        (true, _) => STA,
        (false, true) => (u8::from(!info) * INFO) | (u8::from(!status) * STATUS),
        (false, false) => 0,
    }
}

/// What to say now, and what is held as said: each cause once while it
/// lasts, one that cleared forgotten so it is said again if it comes back;
/// `again` once every cause said has cleared.
pub(crate) fn due(now: u8, said: u8) -> (u8, bool, u8) {
    (now & !said, said != 0 && now == 0, now)
}

pub(crate) fn words(bit: u8) -> &'static [u8] {
    match bit {
        STA => {
            b"Battery: the firmware did not answer whether a battery is there (_STA); it is shown as there with its charge unknown, and asked again soon"
        }
        INFO => {
            b"Battery: the firmware did not say how much the battery holds (_BIX or _BIF), so its charge in percent is unknown until it does"
        }
        STATUS => {
            b"Battery: the firmware did not give the battery's charge (_BST), so its charge and the time left are unknown until it does"
        }
        _ => b"",
    }
}

pub(crate) const AGAIN: &[u8] =
    b"Battery: the firmware answers again; its charge is read as before";
