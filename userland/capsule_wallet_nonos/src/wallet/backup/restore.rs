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
//! Restoring a wallet from its backup file: which file, its password, and
//! whether the wallet in it is the one to restore. Pure, so the proofs
//! drive it; the calls are in `restore_calls`.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_backup::format::Header;
use nonos_backup::job::{Done, Offer};
use zeroize::Zeroize;

use super::flow::type_into;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum At {
    #[default]
    Pick,
    Password,
    /// The keyring opens the file.
    Opening,
    /// It opened, and holds this wallet: asked once.
    Confirm(Offer),
    /// Left or locked while it was opened: the answer is fetched and what
    /// it offers put away.
    Dropped,
}

#[derive(Default)]
pub struct Restore {
    pub at: At,
    /// The backup files the wallet can read, by path.
    pub files: Vec<String>,
    pub picked: usize,
    /// The file picked, read whole, and what stands in its clear part.
    pub file: Vec<u8>,
    pub head: Option<Header>,
    pub password: String,
    pub said: Option<&'static str>,
    pub since_ms: i64,
}

/// What restoring a wallet would do on this machine.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Standing {
    /// No wallet is here: it is restored and kept.
    Free,
    /// It is the wallet open now.
    Same,
    /// Another wallet is open.
    Another,
    /// Whether one is stored here is not read yet.
    Unread,
    /// One is stored here that this boot cannot open: it stays as it is and
    /// the restored one lives in memory only.
    Beside,
}

/// `address` against the accounts `open` here; `read` is the vault read to
/// an answer, `waited` the store silent past its patience, `present` a
/// stored wallet this boot could not open. A stored wallet is never written
/// over from a file.
pub fn standing(
    address: &[u8; 20],
    open: &[[u8; 20]],
    (read, waited, present): (bool, bool, bool),
) -> Standing {
    if open.contains(address) {
        return Standing::Same;
    }
    if !open.is_empty() {
        return Standing::Another;
    }
    match (read, waited) {
        (true, _) if !present => Standing::Free,
        (true, _) | (false, true) => Standing::Beside,
        (false, false) => Standing::Unread,
    }
}

impl Restore {
    pub fn busy(&self) -> bool {
        matches!(self.at, At::Opening | At::Dropped)
    }

    pub fn typed(&mut self, ch: char) {
        type_into(&mut self.password, ch);
        self.said = None;
    }

    /// Put away: no password and no file stays. True when the keyring may
    /// hold words nobody will ask for, and must be told.
    pub fn close(&mut self) -> bool {
        self.password.zeroize();
        self.file.clear();
        (self.head, self.said) = (None, None);
        let offered = matches!(self.at, At::Confirm(_));
        self.at = if self.busy() { At::Dropped } else { At::Pick };
        offered
    }

    /// The file at `i` was read: its clear part is looked at before a
    /// password is asked for.
    pub fn picked(&mut self, i: usize, read: Result<Vec<u8>, &'static str>) {
        let head = read.and_then(|f| match Header::parse(&f) {
            Ok(h) => Ok((f, h)),
            Err(r) => Err(r.said()),
        });
        match head {
            Ok((file, head)) => {
                (self.picked, self.file, self.head) = (i, file, Some(head));
                (self.at, self.said) = (At::Password, None);
            }
            Err(why) => self.said = Some(why),
        }
    }

    /// It did not come to a wallet. The password goes, the file stays: typed
    /// anew, tried again. Nobody waits for one that was left.
    pub fn failed(&mut self, why: &'static str) {
        self.password.zeroize();
        if self.at == At::Dropped {
            self.at = At::Pick;
        } else {
            (self.at, self.said) = (At::Password, Some(why));
        }
    }

    /// The keyring's answer. True when it offers a wallet nobody waits for.
    pub fn answered(&mut self, done: Done) -> bool {
        match (self.at, done) {
            (At::Dropped, d) => {
                self.at = At::Pick;
                return matches!(d, Done::Offer(_));
            }
            (At::Opening, Done::Offer(o)) => {
                self.password.zeroize();
                self.at = At::Confirm(o);
            }
            (At::Opening, d) => self.failed(match d {
                Done::Refused(r) => r.said(),
                _ => NOT_OPENED,
            }),
            _ => {}
        }
        false
    }
}

pub const NOT_OPENED: &str = "The keyring could not open the file just now. Try again.";

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The date of `day`, counted from 1 January 1970; 0 is a clock not set.
pub fn date(day: u32) -> String {
    if day == 0 {
        return String::from("not known: that computer's clock was not set");
    }
    /* Whole 400-year turns of 146,097 days, the year begun in March. */
    let z = u64::from(day) + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let month = (mp + 2) % 12;
    let year = yoe + era * 400 + u64::from(month < 2);
    alloc::format!("{d} {} {year}", MONTHS[month as usize])
}
