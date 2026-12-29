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

//! The data volume as the keep role feeds it (mk_data_feed_*). The volume
//! links a file under its name only when every byte came and its SHA-256 is
//! the one named; a stream put down unlinked is taken away with its name.

use alloc::vec::Vec;

use nonos_libc::data::{
    mk_data_feed, mk_data_feed_begin, mk_data_feed_end, mk_data_read, mk_data_remove,
};

use super::rule::{Fault, Volume};

const ENOENT: i64 = -2;

#[derive(Default)]
pub struct DataVolume {
    /// The name of the stream being fed.
    feeding: Option<Vec<u8>>,
}

impl Volume for DataVolume {
    fn begin(&mut self, name: &[u8], sha: &[u8; 32], total: u64) -> Result<(), Fault> {
        let mut at = mk_data_feed_begin(name, sha, total, false);
        if at > 0 {
            // A stream of this name left part fed: never taken up, since its
            // bytes are not known to be these.
            let _ = mk_data_feed_end(true);
            let _ = mk_data_remove(name);
            at = mk_data_feed_begin(name, sha, total, false);
        }
        if at != 0 {
            return Err(Fault);
        }
        self.feeding = Some(name.to_vec());
        Ok(())
    }

    fn feed(&mut self, chunk: &[u8]) -> Result<(), Fault> {
        if mk_data_feed(chunk) < 0 {
            return Err(Fault);
        }
        Ok(())
    }

    fn end(&mut self, keep: bool) -> Result<(), Fault> {
        let name = self.feeding.take().ok_or(Fault)?;
        if keep {
            return if mk_data_feed_end(false) < 0 { Err(Fault) } else { Ok(()) };
        }
        let _ = mk_data_feed_end(true);
        match mk_data_remove(&name) {
            0 | ENOENT => Ok(()),
            _ => Err(Fault),
        }
    }

    fn head(&mut self, name: &[u8], want: usize) -> Result<Option<Vec<u8>>, Fault> {
        let mut buf = alloc::vec![0u8; want];
        match mk_data_read(name, 0, &mut buf) {
            ENOENT => Ok(None),
            n if n >= 0 => {
                buf.truncate(n as usize);
                Ok(Some(buf))
            }
            _ => Err(Fault),
        }
    }

    fn remove(&mut self, name: &[u8]) -> Result<(), Fault> {
        match mk_data_remove(name) {
            0 | ENOENT => Ok(()),
            _ => Err(Fault),
        }
    }
}
