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

//! `remove_not_started` and `removed`: the model fetcher start errno and `remove` exit
//! status mapped to the uninstall `Why`, with no volume counting as removed.

/*
 * Uninstalling a shipped tier: its program is the image and stays; its
 * model files are taken off the data volume by the model fetcher `remove`,
 * which holds the right the kernel asks for that. Each way it can stop is
 * the exit code of the uninstall (`Why`). Pure, so model_fetch_proofs holds it.
 */

use super::fetch_exit::{BUSY, DONE, LOCKED, NO_MEMORY, NO_VOLUME, USAGE, VOLUME_FAILED};
use super::why::Why;

/* The errnos of MkToolRun, negative. */
const NOT_BUILT: i64 = -2;
const RUNNING: i64 = -16;
const NETDOWN: i64 = -100;

/* Why the fetcher did not start to remove, from the errno of MkToolRun. */
pub fn remove_not_started(rc: i64) -> Why {
    match rc {
        /* Built without the fetcher: nothing on this system can remove a model. */
        NOT_BUILT => Why::MODEL_KEPT,
        /* One fetcher runs at a time; a download, or the removal of another tier. */
        RUNNING => Why::MODEL_BUSY,
        /*
         * The fetcher holds the network, so a boot that runs none never
         * starts it: nothing was tried, and nothing on this boot will be.
         */
        NETDOWN => Why::BOOT_OFFLINE,
        _ => Why::REMOVE_PARTIAL,
    }
}

/* The exit status of the fetcher for `remove <tier>` as the reason of the uninstall. */
pub fn removed(status: i64) -> Result<(), Why> {
    let Ok(status) = i32::try_from(status) else { return Err(Why::REMOVE_PARTIAL) };
    match status {
        DONE => Ok(()),
        /* No disk carries NONOS, so no volume, so no model on one to take away. */
        NO_VOLUME => Ok(()),
        /* A stream is still being fed to a file: a download under way. */
        BUSY => Err(Why::MODEL_DOWNLOADING),
        LOCKED => Err(Why::VOLUME_LOCKED),
        VOLUME_FAILED => Err(Why::VOLUME_FAILED),
        NO_MEMORY => Err(Why::NO_MEMORY),
        USAGE => Err(Why::MODEL_UNKNOWN),
        _ => Err(Why::REMOVE_PARTIAL),
    }
}
