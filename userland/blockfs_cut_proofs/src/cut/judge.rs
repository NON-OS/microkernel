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

//! One cut judged. The volume must mount, and its tree must be one the
//! workload passed through between the last call whose requests were all
//! flushed and the call that was sending when the power went. Then it must
//! take a new file and still read every file it held, so a volume that
//! mounts but would write over live blocks fails too.

use super::plan::State;
use super::run::Run;
use super::tree::read_tree;
use super::volume::{forget_reclaim, reclaim, restart, KEY, SECTORS};
use crate::disk::{after_cut, Cut, Disk, Event};
use crate::fs::blockfs::{self, BlockFsError, BlockFsMount, MODE_FILE};

/// The states a cut at `at` may leave: from the last call wholly before the
/// last flush ahead of the cut, to the call in flight.
pub fn allowed(run: &Run, at: usize) -> (usize, usize) {
    let sent = &run.events[..at];
    let durable = sent.iter().rposition(|e| matches!(e, Event::Flush)).map_or(0, |f| f + 1);
    let lo = run.spans.iter().take_while(|s| s.1 <= durable).count();
    let hi = run.spans.iter().take_while(|s| s.0 < at).count();
    (lo, hi.max(lo))
}

pub fn judge(run: &Run, cut: Cut) -> Result<(), String> {
    let image = after_cut(&run.base, &run.events, cut);
    restart(Disk { sectors: SECTORS, image, events: Vec::new(), ..Disk::default() });
    let mut mount = blockfs::mount(&KEY).map_err(|e| format!("{cut:?}: mount: {e:?}"))?;
    forget_reclaim(&mount);
    let got = read_tree(&mount).map_err(|e| format!("{cut:?}: read: {e:?}"))?;
    let (lo, hi) = allowed(run, cut.at);
    let Some(i) = (lo..=hi).find(|&i| run.states[i] == got) else {
        return Err(format!("{cut:?}: a tree no call left, allowed states {lo}..={hi}"));
    };
    go_on(&mut mount, &run.states[i]).map_err(|e| format!("{cut:?}: after the cut: {e}"))
}

/// A call, and once more after a reclaim when it finds no room, as the
/// kernel volume runs every write.
fn with_room<T>(
    mount: &mut BlockFsMount,
    mut call: impl FnMut(&mut BlockFsMount) -> Result<T, BlockFsError>,
) -> Result<T, BlockFsError> {
    match call(mount) {
        Err(BlockFsError::OutOfSpace) if reclaim(mount)? > 0 => call(mount),
        other => other,
    }
}

pub fn go_on(mount: &mut BlockFsMount, state: &State) -> Result<(), String> {
    let path = b"/after-the-cut".to_vec();
    let bytes: Vec<u8> = (0..5000u32).map(|i| (i * 7) as u8).collect();
    with_room(mount, |m| blockfs::create_path(&KEY, m, &path, MODE_FILE))
        .map_err(|e| format!("create {e:?}"))?;
    with_room(mount, |m| blockfs::write_path(&KEY, m, &path, &bytes))
        .map_err(|e| format!("write {e:?}"))?;
    let mut want = state.clone();
    want.insert(path, Some(bytes));
    match read_tree(mount) {
        Ok(t) if t == want => Ok(()),
        Ok(_) => Err("a new file changed what was there".into()),
        Err(e) => Err(format!("read {e:?}")),
    }
}
