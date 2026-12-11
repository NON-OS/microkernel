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

//! What waits on another process or on a person: open-with paths, a
//! Terminal command, the consent and install prompts, the live-session
//! offer, the confirmation of a desktop Delete and the trust prompt.

pub struct Pending {
    /// Open-with broker: path handed to the service name of a target app by
    /// `OP_OPEN_WITH`, pulled once via `OP_TAKE_OPEN_ARG` after the app wakes.
    pub pending_open: alloc::collections::BTreeMap<alloc::string::String, alloc::string::String>,
    /// A command line a Launchpad tool tile left for the Terminal, answered
    /// only to a Terminal window and only while still wanted
    /// (state::open_arg). Kept apart from `pending_open`, which any process
    /// can fill through `OP_OPEN_WITH`.
    pub pending_command: Option<crate::state::open_arg::PendingCommand>,
    /// Name of the runtime-installed app whose launch is awaiting the consent
    /// modal, or None when no dialog is up.
    pub pending_consent: Option<alloc::vec::Vec<u8>>,
    /// The /pkgs package whose install awaits the consent modal, carrying the
    /// summary pkg_query returned, or None when no dialog is up.
    pub pending_pkg_install: Option<crate::state::PkgInstallPrompt>,
    /// The uptime the request of a Terminal raised the consent prompt at, None
    /// when the tap of the person did (consent_guard.rs).
    pub consent_raised: Option<i64>,
    /// The offer to install NONOS, shown once at the start of a live session.
    pub live_prompt: crate::state::live_prompt::LivePrompt,
    /// The Terminal owed at login when there is no dock.
    #[cfg(not(feature = "desktop-dock"))]
    pub login_terminal: crate::state::login_terminal::LoginTerminal,
    /// A desktop Delete waiting on its confirmation.
    pub pending_delete: crate::state::delete_prompt::DeletePrompt,
    /// The developer key the Marketplace asked the person to trust, or None
    /// when no trust prompt is up.
    pub trust_ask: Option<crate::state::trust_ask::TrustAsk>,
    /// The review the Marketplace asked the person to post, or None when no
    /// review prompt is up.
    pub review_ask: Option<crate::state::review_ask::ReviewAsk>,
}

impl Default for Pending {
    fn default() -> Self {
        Self::new()
    }
}

impl Pending {
    pub fn new() -> Self {
        Pending {
            pending_open: alloc::collections::BTreeMap::new(),
            pending_command: None,
            pending_consent: None,
            pending_pkg_install: None,
            consent_raised: None,
            live_prompt: crate::state::live_prompt::LivePrompt::new(),
            #[cfg(not(feature = "desktop-dock"))]
            login_terminal: crate::state::login_terminal::LoginTerminal::new(),
            pending_delete: crate::state::delete_prompt::DeletePrompt::new(),
            trust_ask: None,
            review_ask: None,
        }
    }

    /// Whether a prompt the Marketplace raised is up: a trust or a review.
    pub fn asked(&self) -> bool {
        self.trust_ask.is_some() || self.review_ask.is_some()
    }
}
