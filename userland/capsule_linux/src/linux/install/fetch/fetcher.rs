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

//! `fetch` and `remove`: run the model fetcher tool with `get [--direct] <tier>` or
//! `remove <tier>`, returning its exit status; its output is drained, not logged.

/*
 * Handing a tier to the model fetcher, `tool.model-fetch`, as `qwen get
 * TIER` does from the Terminal. The kernel starts it through the verified
 * path, parented to this installer, which holds the network and the files
 * as the Terminal does. The fetcher downloads over the system chosen
 * network and feeds the kernel, which keeps a file only if its SHA-256 is
 * the pin. Nothing here touches the network or the bytes.
 *
 * What the fetcher says is drained and dropped, never logged: tier names,
 * mirror hosts and progress do not reach the serial log through it, and a
 * line nobody drains would hold it for seconds. Its exit status is the
 * reason (`fetch_exit`).
 */

use super::run::run;

const VERB: &[u8] = b"get";

/*
 * The fetcher exit status for `get <tier>`, or the errno of MkToolRun. With
 * `direct`, `get --direct <tier>`: the person chose a direct download in
 * the store for this install.
 */
pub fn fetch(tier: &str, direct: bool) -> Result<i64, i64> {
    match direct {
        true => run(b"get\0--direct", tier),
        false => run(VERB, tier),
    }
}

/*
 * The exit status of the fetcher for `remove <tier>`, which takes the tier
 * model files off the data volume, or the errno of MkToolRun. The fetcher holds
 * StreamImport, the right the kernel asks for that; this installer does not.
 */
pub fn remove(tier: &str) -> Result<i64, i64> {
    run(b"remove", tier)
}
