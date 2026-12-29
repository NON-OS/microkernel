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

//! Starting the desktop on answers an earlier boot kept, whether setup
//! found them before it asked or once a late store loaded.

use nonos_libc::mk_exit;
use nonos_policy_proto::apps::exit_status;

use crate::consent::mark::Why;
use crate::server::say::say;
use crate::state::Context;

/// Leave setup for the desktop, or the installer on an install boot, on the
/// kept answers. Consent is restored here because this boot shows no setup
/// to restore it in; a consent that no longer holds, or a question asked for
/// in Settings, is asked again, on `shown` when setup is already on screen.
pub fn start_kept(apps_off: u8, shown: Option<Context>) -> ! {
    let restore = crate::consent::restore();
    let refused = matches!(restore, crate::consent::Restore::Refused);
    let allowed = matches!(restore, crate::consent::Restore::Known(true));
    let marked = crate::consent::mark::marked();
    super::wait_for_policy();
    /* On an install boot the installer carries those kept answers. */
    if crate::setup::machine::install_boot() {
        say(b"[SETUP] kept from an earlier boot; opening the installer\n");
        mk_exit(exit_status(crate::render::screens::mode::EXIT_INSTALLER, apps_off));
    }
    let why = crate::consent::mark::why(refused, allowed, marked);
    if marked && why.is_none() && !crate::consent::mark::clear() {
        say(b"[SETUP] the question asked for in Settings was not cleared on disk\n");
    }
    if let Some(why) = why {
        say(match why {
            Why::Refused => {
                b"[SETUP] kept from an earlier boot; the consent kept no longer holds, asking\n"
            }
            Why::Marked => b"[SETUP] kept from an earlier boot; asked in Settings, asking\n",
        });
        let ctx = match shown {
            Some(ctx) => Some(ctx),
            None => crate::setup::run().ok(),
        };
        if let Some(ctx) = ctx {
            crate::server::runner::run(crate::server::ask::asking(ctx, apps_off, why));
        }
    }
    say(b"[SETUP] kept from an earlier boot; starting the desktop\n");
    mk_exit(exit_status(0, apps_off))
}
