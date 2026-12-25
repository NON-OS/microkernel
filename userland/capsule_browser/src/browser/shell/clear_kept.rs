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

//! What Clear history and Clear all take of the window, apart from each
//! tab's way back and its open connections: the visits, the page loads
//! about:loads keeps, the addresses remembered for the hosts visited and
//! the reader's copy of a page no longer read, each wiped to zeros first;
//! and for Clear all, every site's cookies on every network, the
//! download list, and each save still waiting to be written, its bytes
//! wiped first. Bookmarks, settings and the files saved stay; none of the
//! rest was written to disk.

use crate::browser::cookie::store::{cookie_sites, forget_site};
use crate::browser::fetch::load_log;
use crate::browser::net::forget_addresses;

use crate::browser::reader::extract::{Article, Para};

use super::types::PendingSave;
use super::{wipe, Page, Shell};

/// History, as Clear history now takes it from the window.
pub fn forget_visits(shell: &mut Shell) {
    for v in shell.visits.iter_mut() {
        wipe::string(&mut v.url);
        wipe::string(&mut v.title);
        wipe::string(&mut v.host);
    }
    shell.visits.clear();
    forget_article(shell);
    load_log::clear();
    forget_addresses();
}

/// The reader's copy of a page, wiped, once the reader is closed; one
/// on screen is the page on screen, and stays.
pub fn forget_article(shell: &mut Shell) {
    if shell.page != Page::Reader {
        if let Some(a) = shell.article.as_mut() {
            wipe_article(a);
        }
        shell.article = None;
    }
}

/// Everything Clear all takes from the window.
pub fn clear_kept(shell: &mut Shell) {
    forget_visits(shell);
    let mut sites = cookie_sites();
    sites.sort();
    sites.dedup();
    for site in &sites {
        forget_site(site);
    }
    wipe_saves(&mut shell.saving);
    shell.saving.clear();
    shell.downloads.clear();
}

/// Sets every byte of each waiting save to zero, so what was downloaded
/// is not left in memory once its save is dropped.
pub fn wipe_saves(saving: &mut [PendingSave]) {
    for job in saving.iter_mut() {
        wipe::bytes(&mut job.body);
    }
}

/// Sets every byte of the reader's copy of a page to zero.
pub fn wipe_article(a: &mut Article) {
    wipe::string(&mut a.title);
    wipe::string(&mut a.site);
    for p in a.paras.iter_mut() {
        match p {
            Para::Heading(t) | Para::Text(t) | Para::Quote(t) => wipe::string(t),
        }
    }
}
