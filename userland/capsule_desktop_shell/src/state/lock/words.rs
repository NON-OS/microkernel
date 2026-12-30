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

//! The lock's words, kept together so the copy check reads them in one
//! place.

pub const LOCKED: &str = "Locked";
pub const FIELD_HINT: &str = "Type the passphrase and press Enter";
pub const CHECKING: &str = "Checking the passphrase";
pub const WRONG_ONE: &str = "Wrong passphrase";
pub const WRONG_MANY: &str = "wrong entries in a row";
pub const WAIT_BEFORE: &str = "Next try in";
pub const SECONDS: &str = "s";
pub const NO_ANSWER: &str =
    "The keyring did not answer. Type the passphrase again and press Enter.";
/// Under the field while it is not known whether a passphrase is set.
pub const NOT_READY: &str = "The lock is not ready yet. The screen stays locked until it is.";
/// Past the deadline for the record, over Try again and Power off.
pub const UNREADABLE: &str = "The lock record cannot be read. The screen stays locked.";
pub const TRY_AGAIN: &str = "Try again";
/// Under the field while Caps Lock is on and nothing else is said there.
pub const CAPS_ON: &str = "Caps Lock is on";
pub const POWER_OFF: &str = "Power off";

pub const CHOOSE_FIRST: &str = "Choose a lock screen passphrase";
pub const CHOOSE_CHANGE: &str = "Change the lock screen passphrase";
pub const ASK_CURRENT: &str = "Current passphrase";
pub const ASK_NEW: &str = "New passphrase, at least 8 characters";
pub const ASK_AGAIN: &str = "The new passphrase again";
pub const SAVING: &str = "Saving";
pub const CANNOT_RECOVER: &str =
    "There is no way to recover a forgotten passphrase. The lock screen asks for it after the \
time set in Settings, on Super+L, and when the lid closes.";
pub const TOO_SHORT: &str = "At least 8 characters, and not only spaces.";
pub const TOO_LONG: &str = "At most 256 bytes.";
pub const NOT_TEXT: &str = "Use letters, digits, spaces and punctuation.";
pub const MISMATCH: &str = "The two entries differ. Type the new passphrase again.";
pub const NOT_CURRENT: &str = "That is not the current passphrase.";
pub const WAIT_THEN: &str = "Too many wrong entries. Wait, then try again.";
pub const NOT_SAVED: &str = "The passphrase was not saved. Try again.";
/// The kept chats' key does not open: the change waits for the person.
pub const STUCK: &str = "Your kept chats cannot be opened. Nothing was changed.";
pub const ASK_GIVE_UP: &str = "Change the passphrase and give up the kept chats?";
pub const GIVE_UP: &str = "Give them up";
pub const SAVE: &str = "Save";
pub const NEXT: &str = "Next";
pub const NOT_NOW: &str = "Not now";
pub const CANCEL: &str = "Cancel";
/// The prompt's field, empty: "Press Enter for Next, Esc for Not now".
pub const ENTER_FOR: &str = "Press Enter for";
pub const ESC_FOR: &str = "Esc for";

/// Toasts, each short enough that a toast shows it whole (server/lock).
pub const SET_FIRST: &[u8] = b"To lock the screen, set a passphrase in Settings";
pub const CHANGED: &[u8] = b"Lock screen passphrase saved";
pub const KEPT_THIS_BOOT: &[u8] = b"Passphrase kept for this boot only, not on disk";

/// On serial when the lock screen covers the outputs, and when the right
/// passphrase lets it go, so a boot check sees the lock come and go. None of
/// these lines says anything of what was typed.
pub const UP_LINE: &[u8] = b"[SHELL] lock screen up\n";
/// Said after UP_LINE once the shell has drawn the lock screen and asked for
/// the keys: a boot that goes silent between the two stopped in that work.
pub const DRAWN_LINE: &[u8] = b"[SHELL] lock screen drawn, the keys asked for\n";
/// Said just before UP_LINE: what brought the lock screen up.
pub const BY_CHORD_LINE: &[u8] = b"[SHELL] lock: Super+L\n";
pub const BY_LID_LINE: &[u8] = b"[SHELL] lock: the lid closed\n";
pub const BY_IDLE_LINE: &[u8] = b"[SHELL] lock: no input for the auto-lock time\n";
pub const BY_START_LINE: &[u8] = b"[SHELL] lock: the shell started with a lock to keep\n";
pub const UNLOCKED_LINE: &[u8] = b"[SHELL] lock screen: unlocked\n";
/// A wrong passphrase on the lock screen, said once the keyring answered.
pub const REFUSED_LINE: &[u8] = b"[SHELL] lock screen: refused\n";
/// The prompt that chooses a passphrase coming up, and the passphrase it
/// chose kept on the disk or for this boot alone, as the toast says.
pub const ASKED_LINE: &[u8] = b"[SHELL] lock passphrase: asked\n";
pub const KEPT_LINE: &[u8] = b"[SHELL] lock passphrase: kept on disk\n";
pub const BOOT_ONLY_LINE: &[u8] = b"[SHELL] lock passphrase: kept for this boot only\n";
