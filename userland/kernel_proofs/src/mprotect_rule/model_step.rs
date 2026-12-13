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

//! One step of one thread of the model of model.rs.

use super::model::{Leaf, State, Step};

/// The state after thread `t` makes its next step, or None when it is done
/// or waits for the lock. A refused call makes only its unlock.
pub(super) fn next(threads: &[&[Step]], s: &State, t: usize) -> Option<State> {
    let step = *threads[t].get(s.at[t])?;
    let mut n = s.clone();
    n.at[t] += 1;
    if s.refused[t] && step != Step::Unlock {
        return Some(n);
    }
    match step {
        Step::Lock if s.lock.is_some() => return None,
        Step::Lock => n.lock = Some(t),
        Step::Unlock => n.lock = None,
        Step::Check { exec, write } => {
            let ok = s.leaf.is_some_and(|l| (!exec || l.exec) && !(write && l.exec));
            n.refused[t] = !ok;
            n.judged[t] = s.leaf.map(|l| l.frame);
        }
        Step::Apply { exec, write } => n.leaf = s.leaf.map(|l| Leaf { exec, write, ..l }),
        Step::Judged { exec, write } => match s.leaf {
            Some(l) if Some(l.frame) == s.judged[t] => n.leaf = Some(Leaf { exec, write, ..l }),
            _ => n.refused[t] = true,
        },
        Step::Round => n.stale = None,
        Step::Unmap | Step::Rollback => (n.leaf, n.stale) = (None, None),
        Step::MapRw | Step::MapRx if s.leaf.is_some() => {}
        Step::MapRw | Step::MapRx => {
            let (exec, write) = (step == Step::MapRx, step == Step::MapRw);
            n.leaf = Some(Leaf { exec, write, frame: s.next_frame });
            n.next_frame += 1;
        }
        Step::Write => {
            let Some(l) = s.leaf.filter(|l| l.write) else { return Some(n) };
            n.written[l.frame] = true;
            n.ran_written = s.stale.is_some_and(|st| st.exec && st.frame == l.frame);
        }
    }
    Some(n)
}
