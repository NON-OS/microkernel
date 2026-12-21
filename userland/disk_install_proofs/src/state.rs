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

//! The installer state the confirm screen reads and writes, with the same
//! field names and types where the handler uses them. A disk is its word;
//! the word rule itself is held in blk_client_proofs.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Disks,
    Confirm,
    Writing,
    Done,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Update,
    Erase,
    Remove,
}

pub struct Disk(pub &'static str);

impl Disk {
    pub fn confirm_word(&self) -> String {
        self.0.into()
    }
}

pub struct State {
    pub screen: Screen,
    pub disks: Vec<Disk>,
    pub selected: usize,
    pub typed: Vec<u8>,
    pub prepared: Option<Result<(), String>>,
    pub keep: Option<()>,
    pub choice: Choice,
    pub removal: Option<Result<(), String>>,
    pub notice: Option<String>,
    /// The disk holds a NONOS an update could keep.
    pub update_offered: bool,
    pub starts: u32,
    pub replans: u32,
    pub start_refusal: Option<String>,
}

impl State {
    /// On the confirm screen of `words[selected]`, its plan made.
    pub fn confirming(words: &[&'static str], selected: usize) -> State {
        State {
            screen: Screen::Confirm,
            disks: words.iter().map(|w| Disk(w)).collect(),
            selected,
            typed: Vec::new(),
            prepared: Some(Ok(())),
            keep: None,
            choice: Choice::Erase,
            removal: None,
            notice: None,
            update_offered: false,
            starts: 0,
            replans: 0,
            start_refusal: None,
        }
    }

    /// On the confirm screen for removing NØNOS from `words[selected]`,
    /// its table read and allowing it.
    pub fn removing_from(words: &[&'static str], selected: usize) -> State {
        let mut s = State::confirming(words, selected);
        (s.prepared, s.choice, s.removal) = (None, Choice::Remove, Some(Ok(())));
        s
    }

    pub fn offers_update(&self) -> bool {
        self.update_offered && !self.removing()
    }

    pub fn removing(&self) -> bool {
        self.choice == Choice::Remove
    }

    /// As the installer has it (state/choice.rs): a removal the table
    /// allows, or a plan made.
    pub fn ready(&self) -> bool {
        if self.removing() {
            matches!(self.removal, Some(Ok(())))
        } else {
            matches!(self.prepared, Some(Ok(_)))
        }
    }

    pub fn selected_disk(&self) -> Option<&Disk> {
        self.disks.get(self.selected)
    }
}
